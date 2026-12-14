// MacXVM - host audio device selection (Apache-2.0)
// https://github.com/shadow-x78/macxvm

use std::process::Command;

use gtk4::prelude::*;
use gtk4::{Application, ApplicationWindow, Box, Button, ComboBoxText, Label, Orientation};

#[derive(Clone, Copy)]
enum DeviceKind {
    Sinks,
    Sources,
}

impl DeviceKind {
    fn pactl_flag(self) -> &'static str {
        match self {
            DeviceKind::Sinks => "sinks",
            DeviceKind::Sources => "sources",
        }
    }
}

fn parse_pactl(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|line| {
            let fields: Vec<&str> = line.split_whitespace().collect();
            fields.get(1).map(|name| (*name).to_string())
        })
        .collect()
}

fn list(kind: DeviceKind) -> Result<Vec<String>, String> {
    let output = Command::new("pactl")
        .args(["list", "short", kind.pactl_flag()])
        .output()
        .map_err(|e| format!("pactl: {e}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
    }
    Ok(parse_pactl(&String::from_utf8_lossy(&output.stdout)))
}

fn set_default(kind: DeviceKind, name: &str) -> Result<(), String> {
    let flag = match kind {
        DeviceKind::Sinks => "set-default-sink",
        DeviceKind::Sources => "set-default-source",
    };
    let output = Command::new("pactl")
        .arg(flag)
        .arg(name)
        .output()
        .map_err(|e| format!("pactl: {e}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
    }
    Ok(())
}

pub fn run_audio_settings() -> Result<(), String> {
    let app = Application::builder()
        .application_id("org.macxvm.Audio")
        .flags(gtk4::gio::ApplicationFlags::NON_UNIQUE)
        .build();
    app.connect_activate(|app| {
        gtk4::Window::set_default_icon_name("macxvm");
        let window = ApplicationWindow::builder()
            .application(app)
            .title("MacXVM Audio")
            .default_width(520)
            .default_height(280)
            .build();
        let root = Box::new(Orientation::Vertical, 12);
        root.set_margin_top(18);
        root.set_margin_bottom(18);
        root.set_margin_start(18);
        root.set_margin_end(18);

        let status = Label::new(Some("Select the host defaults used by the guest."));
        status.set_xalign(0.0);
        root.append(&status);

        let output = ComboBoxText::new();
        let input = ComboBoxText::new();
        let fill = |combo: &ComboBoxText, kind: DeviceKind| -> Result<(), String> {
            combo.remove_all();
            for name in list(kind)? {
                combo.append_text(&name);
            }
            if combo.active().is_none() {
                combo.set_active(Some(0));
            }
            Ok(())
        };
        if let Err(error) =
            fill(&output, DeviceKind::Sinks).and_then(|_| fill(&input, DeviceKind::Sources))
        {
            status.set_text(&format!("pactl: {error}"));
        }

        root.append(&Label::new(Some("Output device")));
        root.append(&output);
        let set_output = Button::with_label("Set default output");
        {
            let output = output.clone();
            let status = status.clone();
            set_output.connect_clicked(move |_| {
                if let Some(name) = output.active_text() {
                    match set_default(DeviceKind::Sinks, name.as_str()) {
                        Ok(()) => status.set_text(&format!("Default output: {name}")),
                        Err(error) => status.set_text(&format!("pactl: {error}")),
                    }
                }
            });
        }
        root.append(&set_output);

        root.append(&Label::new(Some("Input device")));
        root.append(&input);
        let set_input = Button::with_label("Set default input");
        {
            let input = input.clone();
            let status = status.clone();
            set_input.connect_clicked(move |_| {
                if let Some(name) = input.active_text() {
                    match set_default(DeviceKind::Sources, name.as_str()) {
                        Ok(()) => status.set_text(&format!("Default input: {name}")),
                        Err(error) => status.set_text(&format!("pactl: {error}")),
                    }
                }
            });
        }
        root.append(&set_input);

        window.set_child(Some(&root));
        window.present();
    });
    app.run_with_args(&["macxvm-audio"]);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pactl_short_lines_name_the_device_in_the_second_field() {
        let text = "0\talsa_output.pci-0000_00_1f.3.analog-stereo\tPipeWire\ts16le 2ch 48000Hz\tSUSPENDED\n1\talsa_output.usb-headset.analog-stereo\tPipeWire\ts16le 2ch 48000Hz\tRUNNING\n";
        let names = parse_pactl(text);
        assert_eq!(names.len(), 2);
        assert_eq!(names[1], "alsa_output.usb-headset.analog-stereo");
    }

    #[test]
    fn an_empty_list_is_empty() {
        assert!(parse_pactl("").is_empty());
    }
}
