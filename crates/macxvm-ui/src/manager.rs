// MacXVM - manager window (Apache-2.0)
// https://github.com/shadow-x78/macxvm

use std::path::PathBuf;
use std::process::Command;

use gtk4::prelude::*;
use gtk4::{Application, ApplicationWindow, Box, Button, Label, Orientation, Separator};
use macxvm_backend::{Paths, ReimsCtl, SettingsStore, VmPaths};

pub fn run_manager() -> Result<(), String> {
    let settings = Paths::discover()
        .ok()
        .map(|paths| SettingsStore::for_paths(&paths).load())
        .unwrap_or_default();
    let vm = settings.vm;
    let app = Application::builder()
        .application_id("org.macxvm.Manager")
        .flags(gtk4::gio::ApplicationFlags::NON_UNIQUE)
        .build();
    let vm_for_activate = vm.clone();
    app.connect_activate(move |app| {
        let vm = vm_for_activate.clone();
        let window = ApplicationWindow::builder()
            .application(app)
            .title("MacXVM")
            .default_width(560)
            .default_height(360)
            .build();
        let root = Box::new(Orientation::Vertical, 10);
        root.set_margin_top(18);
        root.set_margin_bottom(18);
        root.set_margin_start(18);
        root.set_margin_end(18);

        let status = Label::new(Some(&status_text(&vm)));
        status.set_wrap(true);
        status.set_xalign(0.0);
        status.set_selectable(true);
        root.append(&status);
        root.append(&Separator::new(Orientation::Horizontal));

        let row = Box::new(Orientation::Horizontal, 8);
        let start = command_button("Start", &vm, &["start"]);
        let desktop = command_button("Desktop", &vm, &["desktop"]);
        let apps = command_button_args("Apps", &["apps", "--name", &vm, "open"]);
        let settings = command_button_args("Settings", &["settings", "gui"]);
        let stop = command_button("Stop", &vm, &["stop"]);
        row.append(&start);
        row.append(&desktop);
        row.append(&apps);
        row.append(&settings);
        row.append(&stop);
        root.append(&row);

        let refresh = Button::with_label("Refresh");
        {
            let status = status.clone();
            let vm = vm.clone();
            refresh.connect_clicked(move |_| status.set_text(&status_text(&vm)));
        }
        root.append(&refresh);

        let close = Button::with_label("Close");
        {
            let window = window.clone();
            close.connect_clicked(move |_| window.close());
        }
        root.append(&close);

        window.set_child(Some(&root));
        window.present();
    });
    gtk4::Window::set_default_icon_name("macxvm");
    app.run_with_args(&["macxvm-manager"]);
    Ok(())
}

fn cli_path() -> PathBuf {
    macxvm_backend::find_binary(macxvm_backend::CLI_BINARY)
        .unwrap_or_else(|| PathBuf::from("macxvm"))
}

fn command_button(label: &str, vm: &str, args: &[&str]) -> Button {
    let mut all = args.to_vec();
    all.push(vm);
    command_button_args(label, &all)
}

fn command_button_args(label: &str, args: &[&str]) -> Button {
    let button = Button::with_label(label);
    let args: Vec<String> = args.iter().map(|arg| (*arg).to_string()).collect();
    button.connect_clicked(move |_| {
        let _ = Command::new(cli_path()).args(&args).spawn();
    });
    button
}

fn status_text(vm: &str) -> String {
    let mut out = String::new();
    match Paths::discover() {
        Ok(paths) => match ReimsCtl::discover(&paths) {
            Ok(ctl) => match ctl.list() {
                Ok(list) => out.push_str(&list),
                Err(error) => out.push_str(&format!("reims-ctl: {error}\n")),
            },
            Err(error) => out.push_str(&format!("reims-ctl: {error}\n")),
        },
        Err(error) => out.push_str(&format!("state: {error}\n")),
    }
    match VmPaths::discover(vm) {
        Ok(paths) => out.push_str(&format!(
            "vm {}: {} (pid {:?})\n",
            paths.name,
            if paths.is_running() {
                "running"
            } else {
                "stopped"
            },
            paths.pid()
        )),
        Err(error) => out.push_str(&format!("vm {vm}: {error}\n")),
    }
    out
}
