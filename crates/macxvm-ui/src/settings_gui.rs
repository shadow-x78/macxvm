// MacXVM - settings window (Apache-2.0)
// https://github.com/shadow-x78/macxvm

use std::path::PathBuf;

use gtk4::prelude::*;
use gtk4::{
    Application, ApplicationWindow, Box, Button, CheckButton, ComboBoxText, Entry, Label,
    Orientation,
};
use macxvm_backend::SettingsStore;

pub fn run_settings_gui(path: PathBuf) -> Result<(), String> {
    let store = SettingsStore::new(path);
    let settings = store.load();
    let app = Application::builder()
        .application_id("org.macxvm.Settings")
        .flags(gtk4::gio::ApplicationFlags::NON_UNIQUE)
        .build();
    app.connect_activate(move |app| {
        gtk4::Window::set_default_icon_name("macxvm");
        let window = ApplicationWindow::builder()
            .application(app)
            .title("MacXVM Settings")
            .default_width(520)
            .default_height(500)
            .build();
        let root = Box::new(Orientation::Vertical, 10);
        root.set_margin_top(18);
        root.set_margin_bottom(18);
        root.set_margin_start(18);
        root.set_margin_end(18);

        let status = Label::new(Some(
            "VM CPU, memory, GPU, audio and network values use `macxvm settings set`.",
        ));
        status.set_xalign(0.0);
        root.append(&status);

        let pause = switch_row(&root, "Pause when idle", settings.pause_idle);
        let start = switch_row(&root, "Start at login", settings.start_at_login);

        root.append(&Label::new(Some("Idle pause after (seconds)")));
        let idle_pause = Entry::new();
        idle_pause.set_text(&settings.idle_pause_after.to_string());
        root.append(&idle_pause);
        root.append(&Label::new(Some("Idle stop after (seconds)")));
        let idle_stop = Entry::new();
        idle_stop.set_text(&settings.idle_stop_after.to_string());
        root.append(&idle_stop);

        root.append(&Label::new(Some("Modifier policy")));
        let modifier = ComboBoxText::new();
        modifier.append_text("Super = Command (macOS-like)");
        modifier.append_text("Ctrl = Command (Windows-like)");
        modifier.set_active(Some(if settings.super_is_command { 0 } else { 1 }));
        root.append(&modifier);

        let apply = Button::with_label("Apply");
        {
            let status = status.clone();
            let path = store.path().to_path_buf();
            let pause = pause.clone();
            let start = start.clone();
            let idle_pause = idle_pause.clone();
            let idle_stop = idle_stop.clone();
            let modifier = modifier.clone();
            let vm = settings.vm.clone();
            let loaded = settings.clone();
            apply.connect_clicked(move |_| {
                let mut next = loaded.clone();
                next.vm = vm.clone();
                next.pause_idle = pause.is_active();
                next.start_at_login = start.is_active();
                next.super_is_command = modifier.active() == Some(0);
                let Ok(pause) = idle_pause.text().parse::<u64>() else {
                    status.set_text("idle pause must be a number");
                    return;
                };
                let Ok(stop) = idle_stop.text().parse::<u64>() else {
                    status.set_text("idle stop must be a number");
                    return;
                };
                if pause == 0 || stop < pause {
                    status.set_text("idle stop must be greater than pause");
                    return;
                }
                next.idle_pause_after = pause;
                next.idle_stop_after = stop;
                let store = SettingsStore::new(path.clone());
                match store.save(&next).and_then(|_| store.apply_autostart(&next)) {
                    Ok(()) => status.set_text("settings saved"),
                    Err(error) => status.set_text(&format!("save failed: {error}")),
                }
            });
        }
        root.append(&apply);

        let close = Button::with_label("Close");
        {
            let window = window.clone();
            close.connect_clicked(move |_| window.close());
        }
        root.append(&close);

        window.set_child(Some(&root));
        window.present();
    });
    app.run_with_args(&["macxvm-settings"]);
    Ok(())
}

fn switch_row(root: &Box, label: &str, active: bool) -> CheckButton {
    let button = CheckButton::with_label(label);
    button.set_active(active);
    root.append(&button);
    button
}
