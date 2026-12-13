// MacXVM - GTK input to QMP (Apache-2.0)
// https://github.com/shadow-x78/macxvm

use std::cell::Cell;
use std::rc::Rc;
use std::sync::mpsc::Sender;

use gtk4::glib::translate::IntoGlib;
use gtk4::prelude::*;
use gtk4::{
    glib, EventControllerKey, EventControllerMotion, EventControllerScroll,
    EventControllerScrollFlags, GestureClick, Picture,
};
use macxvm_input::{keyval_to_evdev, qcode_for, ModifierPolicy, PointerButton};
use macxvm_qmp::input;

pub(crate) fn install_input(
    picture: &Picture,
    input: Sender<Vec<serde_json::Value>>,
    guest_size: Rc<Cell<(u32, u32)>>,
    origin: Rc<Cell<(i32, i32)>>,
    policy: ModifierPolicy,
) {
    let key = EventControllerKey::new();
    let press = input.clone();
    key.connect_key_pressed(move |_, keyval, _keycode, _state| {
        if let Some(code) = keyval_to_evdev(keyval.into_glib()) {
            if let Some(qcode) = qcode_for(code, policy) {
                let _ = press.send(vec![input::key(true, qcode)]);
                return glib::Propagation::Stop;
            }
        }
        glib::Propagation::Proceed
    });
    let release = input.clone();
    key.connect_key_released(move |_, keyval, _keycode, _state| {
        if let Some(code) = keyval_to_evdev(keyval.into_glib()) {
            if let Some(qcode) = qcode_for(code, policy) {
                let _ = release.send(vec![input::key(false, qcode)]);
            }
        }
    });
    picture.add_controller(key);

    let motion = EventControllerMotion::new();
    let move_input = input.clone();
    let motion_picture = picture.clone();
    let motion_size = guest_size.clone();
    let motion_origin = origin.clone();
    motion.connect_motion(move |_, x, y| {
        let (guest_w, guest_h) = motion_size.get();
        let widget_w = motion_picture.width() as f64;
        let widget_h = motion_picture.height() as f64;
        if let Some((gx, gy)) = map_pointer(x, y, widget_w, widget_h, guest_w, guest_h) {
            let (ox, oy) = motion_origin.get();
            let _ = move_input.send(vec![input::pointer_move(
                gx + i64::from(ox),
                gy + i64::from(oy),
            )]);
        }
    });
    picture.add_controller(motion);

    let click = GestureClick::new();
    click.set_button(0);
    let press_input = input.clone();
    let press_picture = picture.clone();
    let press_size = guest_size.clone();
    let press_origin = origin.clone();
    click.connect_pressed(move |gesture, _n, x, y| {
        let button = match gesture.current_button() {
            1 => PointerButton::Left,
            2 => PointerButton::Middle,
            3 => PointerButton::Right,
            _ => return,
        };
        let (guest_w, guest_h) = press_size.get();
        let widget_w = press_picture.width() as f64;
        let widget_h = press_picture.height() as f64;
        if let Some((gx, gy)) = map_pointer(x, y, widget_w, widget_h, guest_w, guest_h) {
            let (ox, oy) = press_origin.get();
            let _ = press_input.send(vec![
                input::pointer_move(gx + i64::from(ox), gy + i64::from(oy)),
                input::pointer_button(true, button.qcode()),
            ]);
        }
    });
    let release_input = input.clone();
    click.connect_released(move |gesture, _n, _x, _y| {
        let button = match gesture.current_button() {
            1 => PointerButton::Left,
            2 => PointerButton::Middle,
            3 => PointerButton::Right,
            _ => return,
        };
        let _ = release_input.send(vec![input::pointer_button(false, button.qcode())]);
    });
    picture.add_controller(click);

    let scroll = EventControllerScroll::new(EventControllerScrollFlags::BOTH_AXES);
    scroll.connect_scroll(move |_, dx, dy| {
        let mut events = Vec::new();
        if dy < -0.5 {
            events.push(input::pointer_button(true, PointerButton::WheelUp.qcode()));
            events.push(input::pointer_button(false, PointerButton::WheelUp.qcode()));
        } else if dy > 0.5 {
            events.push(input::pointer_button(
                true,
                PointerButton::WheelDown.qcode(),
            ));
            events.push(input::pointer_button(
                false,
                PointerButton::WheelDown.qcode(),
            ));
        }
        if dx < -0.5 {
            events.push(input::pointer_button(
                true,
                PointerButton::WheelLeft.qcode(),
            ));
            events.push(input::pointer_button(
                false,
                PointerButton::WheelLeft.qcode(),
            ));
        } else if dx > 0.5 {
            events.push(input::pointer_button(
                true,
                PointerButton::WheelRight.qcode(),
            ));
            events.push(input::pointer_button(
                false,
                PointerButton::WheelRight.qcode(),
            ));
        }
        if !events.is_empty() {
            let _ = input.send(events);
        }
        glib::Propagation::Stop
    });
    picture.add_controller(scroll);
}

fn map_pointer(
    x: f64,
    y: f64,
    widget_w: f64,
    widget_h: f64,
    guest_w: u32,
    guest_h: u32,
) -> Option<(i64, i64)> {
    if widget_w <= 0.0 || widget_h <= 0.0 || guest_w == 0 || guest_h == 0 {
        return None;
    }
    let guest_w = guest_w as f64;
    let guest_h = guest_h as f64;
    let scale = (widget_w / guest_w).min(widget_h / guest_h);
    if scale <= 0.0 {
        return None;
    }
    let content_w = guest_w * scale;
    let content_h = guest_h * scale;
    let offset_x = (widget_w - content_w) / 2.0;
    let offset_y = (widget_h - content_h) / 2.0;
    let gx = ((x - offset_x) / scale).clamp(0.0, guest_w - 1.0);
    let gy = ((y - offset_y) / scale).clamp(0.0, guest_h - 1.0);
    Some((gx as i64, gy as i64))
}

#[cfg(test)]
mod tests {
    use super::map_pointer;

    #[test]
    fn the_centre_of_a_same_aspect_widget_is_the_centre_of_the_guest() {
        assert_eq!(
            map_pointer(640.0, 360.0, 1280.0, 720.0, 1920, 1080),
            Some((960, 540))
        );
    }

    #[test]
    fn letterboxing_is_removed_before_scaling() {
        assert_eq!(
            map_pointer(500.0, 500.0, 1000.0, 1000.0, 1920, 1080),
            Some((960, 540))
        );
    }

    #[test]
    fn the_bars_clamp_to_the_guest_edge() {
        assert_eq!(
            map_pointer(0.0, 0.0, 1000.0, 1000.0, 1920, 1080),
            Some((0, 0))
        );
        let (x, y) = map_pointer(999.0, 999.0, 1000.0, 1000.0, 1920, 1080).unwrap();
        assert!((1918..=1919).contains(&x), "{x}");
        assert!((1078..=1079).contains(&y), "{y}");
    }

    #[test]
    fn a_zero_sized_widget_or_guest_is_refused() {
        assert_eq!(map_pointer(1.0, 1.0, 0.0, 10.0, 100, 100), None);
        assert_eq!(map_pointer(1.0, 1.0, 10.0, 10.0, 0, 100), None);
    }
}
