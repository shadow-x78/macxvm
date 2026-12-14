// MacXVM - settings window (Apache-2.0)
// https://github.com/shadow-x78/macxvm

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;

use gtk4::prelude::*;
use gtk4::{
    Align, Application, ApplicationWindow, Box as UiBox, Button, ComboBoxText, Entry,
    FileChooserAction, FileChooserNative, HeaderBar, Orientation, ResponseType, Separator, Switch,
};
use macxvm_backend::{SettingsStore, VmPaths};

use crate::manager::{
    display_path, dot, home_dir, install_css, label, machine_card, mark, nav_button, prefer_dark,
    spawn_cli, spawn_program, watch_theme, window_control, ThemedIcon,
};

pub fn run_settings_gui(path: PathBuf) -> Result<(), String> {
    let store = SettingsStore::new(path);
    let settings = store.load();
    let vm = settings.vm.clone();
    let app = Application::builder()
        .application_id("org.macxvm.Settings")
        .flags(gtk4::gio::ApplicationFlags::NON_UNIQUE)
        .build();
    let vm_for_activate = vm.clone();
    app.connect_activate(move |app| {
        gtk4::Window::set_default_icon_name("macxvm");
        build_window(app, &vm_for_activate, store.clone());
    });
    app.run_with_args(&["macxvm-settings"]);
    Ok(())
}

fn build_window(app: &Application, vm: &str, store: SettingsStore) {
    let settings = store.load();
    let dark = prefer_dark();
    let provider = install_css(dark);
    let marks: Rc<RefCell<Vec<(gtk4::Image, i32)>>> = Rc::new(RefCell::new(Vec::new()));
    let themed_icons: Rc<RefCell<Vec<ThemedIcon>>> = Rc::new(RefCell::new(Vec::new()));

    let window = ApplicationWindow::builder()
        .application(app)
        .title("MacXVM Settings")
        .default_width(1120)
        .default_height(720)
        .build();
    window.add_css_class("launcher-window");

    let header = HeaderBar::new();
    header.add_css_class("launcher-header");
    header.set_show_title_buttons(false);
    let brand = UiBox::new(Orientation::Horizontal, 8);
    brand.append(&mark(18, dark, &marks));
    brand.append(&label("MacXVM", "title-small"));
    header.pack_start(&brand);
    let pill = UiBox::new(Orientation::Horizontal, 6);
    pill.add_css_class("pill");
    pill.append(&dot("dot-success"));
    pill.append(&label(vm, "pill-label"));
    header.set_title_widget(Some(&pill));
    let controls = UiBox::new(Orientation::Horizontal, 2);
    let minimize = window_control("window-minimize", dark, &themed_icons);
    let maximize = window_control("window-maximize", dark, &themed_icons);
    let close = window_control("window-close", dark, &themed_icons);
    controls.append(&minimize);
    controls.append(&maximize);
    controls.append(&close);
    header.pack_end(&controls);

    let vm_paths = VmPaths::discover(vm).ok();
    let running = vm_paths.as_ref().is_some_and(VmPaths::is_running);
    let connected = vm_paths.as_ref().is_some_and(|paths| {
        macxvm_daemon::protocol::ControlClient::connect(&paths.daemon_control).is_ok()
    });

    let sidebar = UiBox::new(Orientation::Vertical, 0);
    sidebar.add_css_class("sidebar");
    sidebar.set_width_request(224);
    sidebar.set_vexpand(true);
    let sidebar_inner = UiBox::new(Orientation::Vertical, 16);
    sidebar_inner.set_margin_top(16);
    sidebar_inner.set_margin_bottom(52);
    sidebar_inner.set_margin_start(16);
    sidebar_inner.set_margin_end(16);
    sidebar_inner.set_vexpand(true);
    sidebar_inner.append(&label("Machine", "sidebar-section"));
    let machine = machine_card(vm, dark, &marks);
    let machine_dot = dot(if running { "dot-success" } else { "dot-muted" });
    machine.1.append(&machine_dot);
    sidebar_inner.append(&machine.0);
    sidebar_inner.append(&label("Workspace", "sidebar-section"));
    let launcher = nav_button("macxvm-launcher-symbolic", "Launcher");
    let library = nav_button("macxvm-library-symbolic", "App library");
    let desktop = nav_button("macxvm-desktop-symbolic", "Desktop");
    let settings_nav = nav_button("macxvm-settings-symbolic", "Settings");
    settings_nav.add_css_class("nav-selected");
    sidebar_inner.append(&launcher);
    sidebar_inner.append(&library);
    sidebar_inner.append(&desktop);
    sidebar_inner.append(&settings_nav);
    let spacer = UiBox::new(Orientation::Vertical, 0);
    spacer.set_vexpand(true);
    sidebar_inner.append(&spacer);
    sidebar_inner.append(&Separator::new(Orientation::Horizontal));
    let daemon = UiBox::new(Orientation::Vertical, 4);
    daemon.add_css_class("daemon-card");
    daemon.append(&label("Daemon", "tertiary"));
    let daemon_row = UiBox::new(Orientation::Horizontal, 6);
    let daemon_dot = dot(if connected {
        "dot-success"
    } else {
        "dot-muted"
    });
    daemon_row.append(&daemon_dot);
    daemon_row.append(&label(
        if connected {
            "Connected"
        } else {
            "Disconnected"
        },
        "body-strong",
    ));
    daemon.append(&daemon_row);
    daemon.append(&label("QMP · VNC · SSH", "mono"));
    sidebar_inner.append(&daemon);
    sidebar.append(&sidebar_inner);

    let main = UiBox::new(Orientation::Vertical, 0);
    main.set_hexpand(true);
    let content = UiBox::new(Orientation::Vertical, 12);
    content.add_css_class("content");
    content.set_vexpand(true);
    content.append(&label("Settings", "page-title"));
    content.append(&label(
        "Behavior, timing, input and storage for the mac machine.",
        "caption",
    ));

    content.append(&label("General", "settings-section"));
    let pause = Switch::new();
    pause.set_active(settings.pause_idle);
    pause.set_valign(Align::Center);
    content.append(&setting_row(
        "Pause when idle",
        "Pause guest apps when no window is focused",
        &pause,
    ));
    let login = Switch::new();
    login.set_active(settings.start_at_login);
    login.set_valign(Align::Center);
    content.append(&setting_row(
        "Start at login",
        "Register an autostart entry for the daemon",
        &login,
    ));
    content.append(&Separator::new(Orientation::Horizontal));

    content.append(&label("Timing", "settings-section"));
    let idle_pause = field(&settings.idle_pause_after.to_string());
    let idle_stop = field(&settings.idle_stop_after.to_string());
    let timing = UiBox::new(Orientation::Horizontal, 12);
    timing.set_margin_top(4);
    timing.set_margin_bottom(4);
    timing.append(&label("Pause after", "body-strong"));
    timing.append(&idle_pause);
    let timing_spacer = UiBox::new(Orientation::Horizontal, 0);
    timing_spacer.set_hexpand(true);
    timing.append(&timing_spacer);
    timing.append(&label("Stop after", "body-strong"));
    timing.append(&idle_stop);
    content.append(&timing);
    content.append(&Separator::new(Orientation::Horizontal));

    content.append(&label("Input", "settings-section"));
    let modifier = ComboBoxText::new();
    modifier.add_css_class("combo");
    modifier.append_text("Super = Command (macOS-like)");
    modifier.append_text("Ctrl = Command (Windows-like)");
    modifier.set_active(Some(if settings.super_is_command { 0 } else { 1 }));
    modifier.set_hexpand(false);
    content.append(&setting_row("Modifier policy", "", &modifier));
    content.append(&Separator::new(Orientation::Horizontal));

    content.append(&label("Storage", "settings-section"));
    let shared_path = Rc::new(RefCell::new(
        settings
            .shared_folder
            .clone()
            .map(PathBuf::from)
            .unwrap_or_else(|| home_dir().join("MacXVM/shared")),
    ));
    let shared_label = label(&display_path(&shared_path.borrow()), "storage-path");
    let change = Button::with_label("Change");
    change.add_css_class("outline");
    let shared_row = UiBox::new(Orientation::Horizontal, 12);
    let shared_text = UiBox::new(Orientation::Vertical, 2);
    shared_text.set_hexpand(true);
    shared_text.append(&label("Shared folder", "body-strong"));
    shared_text.append(&shared_label);
    shared_row.append(&shared_text);
    shared_row.append(&change);
    content.append(&shared_row);

    let disk = VmPaths::discover(vm)
        .map(|paths| paths.dir.join("disk.qcow2"))
        .unwrap_or_else(|_| home_dir().join(format!("MacXVM/{vm}.qcow2")));
    let disk_label = label(&display_path(&disk), "storage-path");
    let reveal = Button::with_label("Reveal");
    reveal.add_css_class("outline");
    let disk_row = UiBox::new(Orientation::Horizontal, 12);
    let disk_text = UiBox::new(Orientation::Vertical, 2);
    disk_text.set_hexpand(true);
    disk_text.append(&label("Disk image", "body-strong"));
    disk_text.append(&disk_label);
    disk_row.append(&disk_text);
    disk_row.append(&reveal);
    content.append(&disk_row);

    content.append(&label(
        "CPU, memory, disk size, GPU and display controls live in Manager.",
        "caption",
    ));

    let filler = UiBox::new(Orientation::Vertical, 0);
    filler.set_vexpand(true);
    content.append(&filler);
    let footer = UiBox::new(Orientation::Horizontal, 8);
    footer.add_css_class("settings-footer");
    let status = label("All changes saved", "tertiary");
    status.set_hexpand(true);
    let cancel = Button::with_label("Cancel");
    cancel.add_css_class("outline");
    let apply = Button::with_label("Apply");
    apply.add_css_class("primary");
    footer.append(&status);
    footer.append(&cancel);
    footer.append(&apply);
    content.append(&footer);

    let statusbar = UiBox::new(Orientation::Horizontal, 0);
    statusbar.add_css_class("statusbar");
    let status_spacer = UiBox::new(Orientation::Horizontal, 0);
    status_spacer.set_hexpand(true);
    let version = label(
        &format!("reims-vgpu · QEMU · v{}", env!("CARGO_PKG_VERSION")),
        "mono",
    );
    version.set_halign(Align::End);
    statusbar.append(&status_spacer);
    statusbar.append(&version);
    main.append(&content);
    main.append(&statusbar);
    let body = UiBox::new(Orientation::Horizontal, 0);
    body.append(&sidebar);
    body.append(&main);

    {
        let window = window.clone();
        minimize.connect_clicked(move |_| window.minimize());
    }
    {
        let window = window.clone();
        maximize.connect_clicked(move |_| {
            if window.is_maximized() {
                window.unmaximize();
            } else {
                window.maximize();
            }
        });
    }
    {
        let window = window.clone();
        close.connect_clicked(move |_| window.close());
    }
    {
        let window = window.clone();
        cancel.connect_clicked(move |_| window.close());
    }
    {
        let settings = settings.clone();
        let status = status.clone();
        let pause = pause.clone();
        let login = login.clone();
        let idle_pause = idle_pause.clone();
        let idle_stop = idle_stop.clone();
        let modifier = modifier.clone();
        let shared_path = shared_path.clone();
        let store = store.clone();
        apply.connect_clicked(move |_| {
            let mut next = settings.clone();
            next.pause_idle = pause.is_active();
            next.start_at_login = login.is_active();
            next.super_is_command = modifier.active() == Some(0);
            let Ok(pause_after) = idle_pause.text().parse::<u64>() else {
                status.set_text("Idle pause must be a number");
                return;
            };
            let Ok(stop_after) = idle_stop.text().parse::<u64>() else {
                status.set_text("Idle stop must be a number");
                return;
            };
            if pause_after == 0 || stop_after < pause_after {
                status.set_text("Idle stop must be greater than pause");
                return;
            }
            next.idle_pause_after = pause_after;
            next.idle_stop_after = stop_after;
            next.shared_folder = Some(shared_path.borrow().display().to_string());
            match store.save(&next).and_then(|_| store.apply_autostart(&next)) {
                Ok(()) => status.set_text("All changes saved"),
                Err(error) => status.set_text(&format!("Save failed: {error}")),
            }
        });
    }
    {
        let window = window.clone();
        let shared_path = shared_path.clone();
        let shared_label = shared_label.clone();
        change.connect_clicked(move |_| {
            let dialog = FileChooserNative::builder()
                .title("Shared folder")
                .action(FileChooserAction::SelectFolder)
                .modal(true)
                .build();
            dialog.set_transient_for(Some(&window));
            let shared_path = shared_path.clone();
            let shared_label = shared_label.clone();
            dialog.connect_response(move |dialog, response| {
                if response == ResponseType::Accept {
                    if let Some(path) = dialog.file().and_then(|file| file.path()) {
                        *shared_path.borrow_mut() = path.clone();
                        shared_label.set_text(&display_path(&path));
                    }
                }
                dialog.destroy();
            });
            dialog.show();
        });
    }
    {
        let parent = disk.parent().map(|path| path.to_path_buf());
        reveal.connect_clicked(move |_| {
            if let Some(parent) = &parent {
                spawn_program("xdg-open", vec![parent.display().to_string()]);
            }
        });
    }
    launcher.connect_clicked(move |_| spawn_program("macxvm-ui", Vec::new()));
    library.connect_clicked(move |_| spawn_program("macxvm-ui", Vec::new()));
    {
        let vm = vm.to_string();
        desktop.connect_clicked(move |_| spawn_cli(vec!["desktop".into(), vm.clone()]));
    }

    watch_theme(provider, marks, themed_icons, Rc::new(Cell::new(dark)));

    window.set_titlebar(Some(&header));
    window.set_child(Some(&body));
    window.present();
}

fn setting_row(title: &str, subtitle: &str, control: &impl IsA<gtk4::Widget>) -> UiBox {
    let row = UiBox::new(Orientation::Horizontal, 12);
    row.set_margin_top(8);
    row.set_margin_bottom(8);
    let text = UiBox::new(Orientation::Vertical, 2);
    text.set_hexpand(true);
    text.append(&label(title, "body-strong"));
    if !subtitle.is_empty() {
        text.append(&label(subtitle, "caption"));
    }
    row.append(&text);
    row.append(control);
    row
}

fn field(value: &str) -> Entry {
    let entry = Entry::new();
    entry.add_css_class("field");
    entry.set_width_request(120);
    entry.set_text(value);
    entry
}
