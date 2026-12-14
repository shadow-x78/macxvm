// MacXVM - launcher window (Apache-2.0)
// https://github.com/shadow-x78/macxvm

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;

use gtk4::prelude::*;
use gtk4::{
    gdk, glib, Align, Application, ApplicationWindow, Box as UiBox, Button, Entry, Grid, HeaderBar,
    Image, Label, Orientation, Revealer, RevealerTransitionType, Separator,
};
use macxvm_backend::{Paths, ReimsCtl, SettingsStore, VmPaths};
use macxvm_daemon::protocol::ControlClient;

const LAUNCHER_CSS: &str = include_str!("launcher.css");
const UI_ICONS: &[(&str, &str)] = &[
    (
        "macxvm-launcher-symbolic",
        include_str!("../assets/ui/macxvm-launcher-symbolic.svg"),
    ),
    (
        "macxvm-library-symbolic",
        include_str!("../assets/ui/macxvm-library-symbolic.svg"),
    ),
    (
        "macxvm-desktop-symbolic",
        include_str!("../assets/ui/macxvm-desktop-symbolic.svg"),
    ),
    (
        "macxvm-settings-symbolic",
        include_str!("../assets/ui/macxvm-settings-symbolic.svg"),
    ),
    (
        "macxvm-grid-symbolic",
        include_str!("../assets/ui/macxvm-grid-symbolic.svg"),
    ),
    (
        "macxvm-clipboard-light",
        include_str!("../assets/ui/macxvm-clipboard-light.svg"),
    ),
    (
        "macxvm-clipboard-dark",
        include_str!("../assets/ui/macxvm-clipboard-dark.svg"),
    ),
    (
        "macxvm-folder-light",
        include_str!("../assets/ui/macxvm-folder-light.svg"),
    ),
    (
        "macxvm-folder-dark",
        include_str!("../assets/ui/macxvm-folder-dark.svg"),
    ),
    (
        "macxvm-audio-light",
        include_str!("../assets/ui/macxvm-audio-light.svg"),
    ),
    (
        "macxvm-audio-dark",
        include_str!("../assets/ui/macxvm-audio-dark.svg"),
    ),
    (
        "macxvm-camera-light",
        include_str!("../assets/ui/macxvm-camera-light.svg"),
    ),
    (
        "macxvm-camera-dark",
        include_str!("../assets/ui/macxvm-camera-dark.svg"),
    ),
    (
        "macxvm-search-light",
        include_str!("../assets/ui/macxvm-search-light.svg"),
    ),
    (
        "macxvm-search-dark",
        include_str!("../assets/ui/macxvm-search-dark.svg"),
    ),
    (
        "macxvm-refresh-light",
        include_str!("../assets/ui/macxvm-refresh-light.svg"),
    ),
    (
        "macxvm-refresh-dark",
        include_str!("../assets/ui/macxvm-refresh-dark.svg"),
    ),
    (
        "macxvm-window-minimize-light",
        include_str!("../assets/ui/macxvm-window-minimize-light.svg"),
    ),
    (
        "macxvm-window-minimize-dark",
        include_str!("../assets/ui/macxvm-window-minimize-dark.svg"),
    ),
    (
        "macxvm-window-maximize-light",
        include_str!("../assets/ui/macxvm-window-maximize-light.svg"),
    ),
    (
        "macxvm-window-maximize-dark",
        include_str!("../assets/ui/macxvm-window-maximize-dark.svg"),
    ),
    (
        "macxvm-window-close-light",
        include_str!("../assets/ui/macxvm-window-close-light.svg"),
    ),
    (
        "macxvm-window-close-dark",
        include_str!("../assets/ui/macxvm-window-close-dark.svg"),
    ),
];
const SAFARI_ICON: &[u8] = include_bytes!("../assets/apps/safari.png");
const XCODE_ICON: &[u8] = include_bytes!("../assets/apps/xcode.png");
const FINDER_ICON: &[u8] = include_bytes!("../assets/apps/finder.png");
const TERMINAL_ICON: &[u8] = include_bytes!("../assets/apps/terminal.png");
const NOTES_ICON: &[u8] = include_bytes!("../assets/apps/notes.png");
const PHOTOS_ICON: &[u8] = include_bytes!("../assets/apps/photos.png");
const MESSAGES_ICON: &[u8] = include_bytes!("../assets/apps/messages.png");
const SETTINGS_ICON: &[u8] = include_bytes!("../assets/apps/system-preferences.png");
const MAIL_ICON: &[u8] = include_bytes!("../assets/apps/mail.png");
const CALENDAR_ICON: &[u8] = include_bytes!("../assets/apps/calendar.png");
const MUSIC_ICON: &[u8] = include_bytes!("../assets/apps/music.png");
const APP_STORE_ICON: &[u8] = include_bytes!("../assets/apps/app-store.png");
const MARK_LIGHT: &[u8] = include_bytes!("../assets/mark-light.png");
const MARK_DARK: &[u8] = include_bytes!("../assets/mark-dark.png");

#[derive(Clone)]
struct App {
    name: String,
    bundle_id: String,
    version: String,
    built_in: bool,
    path: String,
}

#[derive(Clone, Default)]
struct Snapshot {
    vm: String,
    running: bool,
    connected: bool,
    uptime: Option<u64>,
    cpus: Option<String>,
    memory: Option<String>,
    resolution: Option<String>,
    apps: Vec<App>,
    icons_dir: PathBuf,
    shared_dir: PathBuf,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Launcher,
    Library,
}

type ScanAction = Rc<RefCell<Option<Rc<dyn Fn()>>>>;

#[derive(Clone)]
pub(crate) struct ThemedIcon {
    image: Image,
    base: &'static str,
    size: i32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FilterKind {
    All,
    BuiltIn,
    User,
}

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
        gtk4::Window::set_default_icon_name("macxvm");
        build_window(app, &vm_for_activate);
    });
    app.run_with_args(&["macxvm-manager"]);
    Ok(())
}

fn build_window(app: &Application, vm: &str) {
    let dark = prefer_dark();
    let provider = install_css(dark);
    let marks: Rc<RefCell<Vec<(Image, i32)>>> = Rc::new(RefCell::new(Vec::new()));
    let themed_icons: Rc<RefCell<Vec<ThemedIcon>>> = Rc::new(RefCell::new(Vec::new()));

    let snapshot = Rc::new(RefCell::new(load_snapshot(vm)));
    let shared_state = snapshot.clone();
    let mode = Rc::new(Cell::new(Mode::Launcher));
    let filter = Rc::new(Cell::new(FilterKind::All));
    let query = Rc::new(RefCell::new(String::new()));
    let scan_action: ScanAction = Rc::new(RefCell::new(None));

    let window = ApplicationWindow::builder()
        .application(app)
        .title("MacXVM")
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
    let machine_dot = dot("dot-success");
    sidebar_inner.append(&machine.0);
    machine.1.append(&machine_dot);

    sidebar_inner.append(&label("Workspace", "sidebar-section"));
    let nav_launcher = nav_button("macxvm-launcher-symbolic", "Launcher");
    let nav_library = nav_button("macxvm-library-symbolic", "App library");
    let nav_desktop = nav_button("macxvm-desktop-symbolic", "Desktop");
    let nav_settings = nav_button("macxvm-settings-symbolic", "Settings");
    sidebar_inner.append(&nav_launcher);
    sidebar_inner.append(&nav_library);
    sidebar_inner.append(&nav_desktop);
    sidebar_inner.append(&nav_settings);

    let spacer = UiBox::new(Orientation::Vertical, 0);
    spacer.set_vexpand(true);
    sidebar_inner.append(&spacer);
    sidebar_inner.append(&Separator::new(Orientation::Horizontal));

    let daemon_card = UiBox::new(Orientation::Vertical, 4);
    daemon_card.add_css_class("daemon-card");
    daemon_card.append(&label("Daemon", "tertiary"));
    let daemon_row = UiBox::new(Orientation::Horizontal, 6);
    let daemon_dot = dot("dot-success");
    let daemon_label = label("Connected", "body-strong");
    daemon_row.append(&daemon_dot);
    daemon_row.append(&daemon_label);
    daemon_card.append(&daemon_row);
    daemon_card.append(&label("QMP · VNC · SSH", "mono"));
    sidebar_inner.append(&daemon_card);
    sidebar.append(&sidebar_inner);

    let main = UiBox::new(Orientation::Vertical, 0);
    main.set_hexpand(true);
    let content = UiBox::new(Orientation::Vertical, 8);
    content.add_css_class("content");
    content.set_vexpand(true);

    let title = label("Launcher", "page-title");
    let subtitle = label("", "caption");
    let titles = UiBox::new(Orientation::Vertical, 2);
    titles.set_hexpand(true);
    titles.append(&title);
    titles.append(&subtitle);

    let stop = Button::with_label("Stop");
    stop.add_css_class("danger-text");
    let pause = Button::with_label("Pause");
    pause.add_css_class("outline");
    let primary = Button::with_label("Open desktop");
    primary.add_css_class("primary");
    let rescan = Button::with_label("Rescan library");
    rescan.add_css_class("outline");
    rescan.set_visible(false);
    let actions = UiBox::new(Orientation::Horizontal, 8);
    actions.set_valign(Align::Center);
    actions.append(&stop);
    actions.append(&pause);
    actions.append(&primary);
    actions.append(&rescan);

    let page_header = UiBox::new(Orientation::Horizontal, 12);
    page_header.append(&titles);
    page_header.append(&actions);

    let hero = UiBox::new(Orientation::Horizontal, 16);
    hero.add_css_class("card");
    hero.add_css_class("hero");
    hero.set_height_request(168);
    let hero_left = UiBox::new(Orientation::Vertical, 6);
    hero_left.set_hexpand(true);
    let state_row = UiBox::new(Orientation::Horizontal, 8);
    let state_dot = dot("dot-success");
    let state_title = label("", "state-title");
    state_row.append(&state_dot);
    state_row.append(&state_title);
    let state_detail = label("", "caption");
    hero_left.append(&state_row);
    hero_left.append(&state_detail);
    let state_spacer = UiBox::new(Orientation::Vertical, 0);
    state_spacer.set_size_request(-1, 40);
    hero_left.append(&state_spacer);
    let gpu_row = UiBox::new(Orientation::Horizontal, 8);
    gpu_row.append(&dot("dot-success"));
    gpu_row.append(&label("NVIDIA · Vulkan 1.3", "meta-label"));
    let meta_chips = UiBox::new(Orientation::Horizontal, 6);
    gpu_row.append(&meta_chips);
    hero_left.append(&gpu_row);
    hero.append(&hero_left);

    let preview = UiBox::new(Orientation::Vertical, 4);
    preview.add_css_class("preview");
    preview.set_size_request(156, 108);
    preview.set_valign(Align::Center);
    preview.set_halign(Align::End);
    preview.set_vexpand(false);
    preview.append(&mark(76, dark, &marks));
    let preview_label = label("Desktop", "preview-label");
    preview_label.set_halign(Align::Center);
    preview.append(&preview_label);
    hero.append(&preview);

    let app_head = UiBox::new(Orientation::Horizontal, 8);
    let app_title = label("App library", "section-title");
    let count = label("", "caption");
    let app_spacer = UiBox::new(Orientation::Horizontal, 0);
    app_spacer.set_hexpand(true);
    let search = UiBox::new(Orientation::Horizontal, 8);
    search.set_width_request(248);
    search.add_css_class("search");
    let search_icon = themed_icon("search", 14, dark, &themed_icons);
    search_icon.add_css_class("search-icon");
    search.append(&search_icon);
    let search_entry = Entry::new();
    search_entry.set_placeholder_text(Some("Search apps"));
    search_entry.set_hexpand(true);
    search_entry.add_css_class("search-entry");
    search.append(&search_entry);
    let segmented = UiBox::new(Orientation::Horizontal, 0);
    segmented.add_css_class("segmented");
    let all_filter = seg_button("All");
    let built_filter = seg_button("Built-in");
    let user_filter = seg_button("User");
    segmented.append(&all_filter);
    segmented.append(&built_filter);
    segmented.append(&user_filter);
    let refresh = Button::new();
    refresh.add_css_class("window-control");
    refresh.set_tooltip_text(Some("Rescan the app library"));
    refresh.set_child(Some(&themed_icon("refresh", 16, dark, &themed_icons)));
    app_head.append(&app_title);
    app_head.append(&count);
    app_head.append(&app_spacer);
    app_head.append(&search);
    app_head.append(&segmented);
    app_head.append(&refresh);

    let grid = Grid::new();
    grid.set_column_spacing(12);
    grid.set_row_spacing(12);
    grid.set_column_homogeneous(true);
    grid.set_hexpand(true);

    let quick_title = label("Quick actions", "section-title");
    let quick_row = UiBox::new(Orientation::Horizontal, 12);
    let clipboard = quick_button(
        "clipboard",
        "Clipboard",
        "Two-way sync on",
        dark,
        &themed_icons,
    );
    let shared = quick_button("folder", "Shared folder", "~/MacXVM", dark, &themed_icons);
    let audio = quick_button("audio", "Audio", "PipeWire", dark, &themed_icons);
    let camera = quick_button("camera", "Camera", "USB · V4L2", dark, &themed_icons);
    quick_row.append(&clipboard);
    quick_row.append(&shared);
    quick_row.append(&audio);
    quick_row.append(&camera);

    let quick_section = UiBox::new(Orientation::Vertical, 8);
    quick_section.append(&quick_title);
    quick_section.append(&quick_row);

    let hero_revealer = Revealer::new();
    hero_revealer.set_transition_type(RevealerTransitionType::SlideDown);
    hero_revealer.set_transition_duration(220);
    hero_revealer.set_child(Some(&hero));
    let quick_revealer = Revealer::new();
    quick_revealer.set_transition_type(RevealerTransitionType::SlideDown);
    quick_revealer.set_transition_duration(220);
    quick_revealer.set_child(Some(&quick_section));

    let library_footer = UiBox::new(Orientation::Vertical, 0);
    library_footer.set_vexpand(true);
    library_footer.set_valign(Align::End);
    let library_note = label(
        "Icons and versions are read from the guest. Rescan after installing apps.",
        "caption",
    );
    library_note.set_valign(Align::End);
    library_footer.append(&library_note);
    let footer_revealer = Revealer::new();
    footer_revealer.set_transition_type(RevealerTransitionType::Crossfade);
    footer_revealer.set_transition_duration(180);
    footer_revealer.set_vexpand(true);
    footer_revealer.set_valign(Align::Fill);
    footer_revealer.set_child(Some(&library_footer));

    content.append(&page_header);
    content.append(&hero_revealer);
    content.append(&app_head);
    content.append(&grid);
    content.append(&quick_revealer);
    content.append(&footer_revealer);

    let statusbar = UiBox::new(Orientation::Horizontal, 0);
    statusbar.add_css_class("statusbar");
    let status_spacer = UiBox::new(Orientation::Horizontal, 0);
    status_spacer.set_hexpand(true);
    let status = label(
        &format!("reims-vgpu · QEMU · v{}", env!("CARGO_PKG_VERSION")),
        "mono",
    );
    status.set_halign(Align::End);
    statusbar.append(&status_spacer);
    statusbar.append(&status);
    main.append(&content);
    main.append(&statusbar);

    let body = UiBox::new(Orientation::Horizontal, 0);
    body.append(&sidebar);
    body.append(&main);

    let filters: Rc<Vec<(Button, FilterKind)>> = Rc::new(vec![
        (all_filter.clone(), FilterKind::All),
        (built_filter.clone(), FilterKind::BuiltIn),
        (user_filter.clone(), FilterKind::User),
    ]);
    let navs: Rc<Vec<(Button, Option<Mode>)>> = Rc::new(vec![
        (nav_launcher.clone(), Some(Mode::Launcher)),
        (nav_library.clone(), Some(Mode::Library)),
        (nav_desktop.clone(), None),
        (nav_settings.clone(), None),
    ]);

    let render: Rc<dyn Fn()> = Rc::new({
        let snapshot = snapshot.clone();
        let mode = mode.clone();
        let filter = filter.clone();
        let query = query.clone();
        let filters = filters.clone();
        let navs = navs.clone();
        let title = title.clone();
        let subtitle = subtitle.clone();
        let hero_revealer = hero_revealer.clone();
        let quick_revealer = quick_revealer.clone();
        let footer_revealer = footer_revealer.clone();
        let state_dot = state_dot.clone();
        let state_title = state_title.clone();
        let state_detail = state_detail.clone();
        let meta_chips = meta_chips.clone();
        let scan_action = scan_action.clone();
        let stop = stop.clone();
        let pause = pause.clone();
        let primary = primary.clone();
        let daemon_dot = daemon_dot.clone();
        let daemon_label = daemon_label.clone();
        let count = count.clone();
        let grid = grid.clone();
        let machine_dot = machine_dot.clone();
        let app_title = app_title.clone();
        let app_spacer = app_spacer.clone();
        let refresh = refresh.clone();
        let rescan = rescan.clone();
        let vm = vm.to_string();
        move || {
            let snap = snapshot.borrow();
            let current = mode.get();
            title.set_text(match current {
                Mode::Launcher => "Launcher",
                Mode::Library => "App library",
            });
            subtitle.set_text(&subtitle_text(&snap, current));
            let library = current == Mode::Library;
            hero_revealer.set_reveal_child(!library);
            quick_revealer.set_reveal_child(!library);
            footer_revealer.set_reveal_child(library);
            app_title.set_visible(!library);
            count.set_visible(!library);
            app_spacer.set_visible(!library);
            refresh.set_visible(!library);
            rescan.set_visible(library);
            stop.set_visible(!library);
            pause.set_visible(!library);
            primary.set_visible(!library);

            set_dot(&state_dot, snap.running);
            set_dot(&machine_dot, snap.running);
            let all_empty = snap.apps.is_empty();
            if snap.running && all_empty {
                state_title.set_text("Library is empty");
                state_detail.set_text("Scan the guest to add installed apps.");
            } else if snap.running {
                state_title.set_text(&format!("{} is running", snap.vm));
                state_detail.set_text(&format!(
                    "Booted {} ago",
                    relative_time(snap.uptime.unwrap_or(0))
                ));
            } else {
                state_title.set_text(&format!("{} is stopped", snap.vm));
                state_detail.set_text("Start the VM to open the application library.");
            }
            while let Some(child) = meta_chips.first_child() {
                meta_chips.remove(&child);
            }
            for text in resource_chips(&snap) {
                meta_chips.append(&chip(&text));
            }
            set_dot(&daemon_dot, snap.connected);
            daemon_label.set_text(if snap.connected {
                "Connected"
            } else {
                "Disconnected"
            });
            stop.set_sensitive(snap.running);
            pause.set_sensitive(snap.running);
            primary.set_label(if snap.running {
                "Open desktop"
            } else {
                "Start"
            });

            let apps = filtered_apps(&snap.apps, filter.get(), &query.borrow());
            let limit = if current == Mode::Launcher {
                8
            } else {
                usize::MAX
            };
            let shown = apps.len().min(limit);
            let total = apps.len();
            count.set_text(&if total == 0 {
                "0 apps".to_string()
            } else {
                format!("{shown} of {total}")
            });
            fill_grid(
                &grid,
                &apps[..shown],
                &snap.icons_dir,
                &vm,
                snap.running,
                snap.apps.is_empty(),
                scan_action.clone(),
            );

            for (button, kind) in filters.iter() {
                if *kind == filter.get() {
                    button.add_css_class("seg-selected");
                } else {
                    button.remove_css_class("seg-selected");
                }
            }
            for (button, target) in navs.iter() {
                if *target == Some(current) {
                    button.add_css_class("nav-selected");
                } else {
                    button.remove_css_class("nav-selected");
                }
            }
        }
    });
    render();

    let refresh_data: Rc<dyn Fn()> = Rc::new({
        let snapshot = snapshot.clone();
        let render = render.clone();
        let vm = vm.to_string();
        move || {
            *snapshot.borrow_mut() = load_snapshot(&vm);
            render();
        }
    });
    let reload: Rc<dyn Fn()> = Rc::new({
        let refresh_data = refresh_data.clone();
        move || {
            let refresh_data = refresh_data.clone();
            glib::timeout_add_seconds_local(2, move || {
                refresh_data();
                glib::ControlFlow::Break
            });
        }
    });
    {
        let vm = vm.to_string();
        let reload = reload.clone();
        let refresh = refresh.clone();
        let rescan = rescan.clone();
        let scanning = Rc::new(Cell::new(false));
        let action: Rc<dyn Fn()> = Rc::new(move || {
            if scanning.replace(true) {
                return;
            }
            refresh.add_css_class("scanning");
            rescan.add_css_class("scanning");
            refresh.set_sensitive(false);
            rescan.set_sensitive(false);
            spawn_cli(vec![
                "apps".into(),
                "--name".into(),
                vm.clone(),
                "--refresh".into(),
                "list".into(),
            ]);
            reload();
            let refresh = refresh.clone();
            let rescan = rescan.clone();
            let scanning = scanning.clone();
            glib::timeout_add_seconds_local(3, move || {
                refresh.remove_css_class("scanning");
                rescan.remove_css_class("scanning");
                refresh.set_sensitive(true);
                rescan.set_sensitive(true);
                scanning.set(false);
                glib::ControlFlow::Break
            });
        });
        *scan_action.borrow_mut() = Some(action);
    }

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
        let vm = vm.to_string();
        let reload = reload.clone();
        stop.connect_clicked(move |_| {
            spawn_cli(vec!["stop".into(), vm.clone()]);
            reload();
        });
    }
    {
        let vm = vm.to_string();
        let reload = reload.clone();
        pause.connect_clicked(move |_| {
            spawn_cli(vec!["pause".into(), vm.clone()]);
            reload();
        });
    }
    {
        let vm = vm.to_string();
        let snapshot = snapshot.clone();
        let reload = reload.clone();
        primary.connect_clicked(move |_| {
            let running = snapshot.borrow().running;
            if running {
                spawn_cli(vec!["desktop".into(), vm.clone()]);
            } else {
                spawn_cli(vec!["start".into(), vm.clone()]);
            }
            reload();
        });
    }
    {
        let action = scan_action.clone();
        refresh.connect_clicked(move |_| {
            let action = action.borrow().clone();
            if let Some(action) = action {
                action();
            }
        });
    }
    {
        let action = scan_action.clone();
        rescan.connect_clicked(move |_| {
            let action = action.borrow().clone();
            if let Some(action) = action {
                action();
            }
        });
    }
    {
        let render = render.clone();
        let query = query.clone();
        search_entry.connect_changed(move |entry| {
            *query.borrow_mut() = entry.text().to_string();
            render();
        });
    }
    for (button, kind) in filters.iter() {
        let kind = *kind;
        let filter = filter.clone();
        let render = render.clone();
        button.connect_clicked(move |_| {
            filter.set(kind);
            render();
        });
    }
    {
        let mode = mode.clone();
        let render = render.clone();
        nav_launcher.connect_clicked(move |_| {
            mode.set(Mode::Launcher);
            render();
        });
    }
    {
        let mode = mode.clone();
        let render = render.clone();
        nav_library.connect_clicked(move |_| {
            mode.set(Mode::Library);
            render();
        });
    }
    {
        let vm = vm.to_string();
        nav_desktop.connect_clicked(move |_| spawn_cli(vec!["desktop".into(), vm.clone()]));
    }
    nav_settings.connect_clicked(move |_| {
        spawn_cli(vec!["settings".into(), "gui".into()]);
    });
    {
        let vm = vm.to_string();
        preview.add_controller({
            let gesture = gtk4::GestureClick::new();
            gesture.connect_released(move |_, _, _, _| {
                if snapshot.borrow().running {
                    spawn_cli(vec!["desktop".into(), vm.clone()]);
                }
            });
            gesture
        });
    }
    {
        let vm = vm.to_string();
        clipboard.connect_clicked(move |_| {
            spawn_cli(vec![
                "clipboard".into(),
                "--name".into(),
                vm.clone(),
                "sync".into(),
            ]);
        });
    }
    {
        let state = shared_state;
        shared.connect_clicked(move |_| {
            let dir = state.borrow().shared_dir.clone();
            let _ = std::fs::create_dir_all(&dir);
            spawn_program("xdg-open", vec![dir.display().to_string()]);
        });
    }
    {
        let vm = vm.to_string();
        audio.connect_clicked(move |_| {
            spawn_cli(vec![
                "audio".into(),
                "--name".into(),
                vm.clone(),
                "gui".into(),
            ]);
        });
    }
    {
        let window = window.clone();
        camera.connect_clicked(move |_| {
            let output = Command::new(cli_path()).args(["camera", "list"]).output();
            let text = match output {
                Ok(output) => String::from_utf8_lossy(&output.stdout).trim().to_string(),
                Err(error) => error.to_string(),
            };
            let dialog = gtk4::MessageDialog::builder()
                .modal(true)
                .text("Camera devices")
                .secondary_text(if text.is_empty() {
                    "No devices reported."
                } else {
                    &text
                })
                .build();
            dialog.set_transient_for(Some(&window));
            dialog.present();
        });
    }

    watch_theme(
        provider.clone(),
        marks.clone(),
        themed_icons.clone(),
        Rc::new(Cell::new(dark)),
    );

    window.set_titlebar(Some(&header));
    window.set_child(Some(&body));
    window.present();
}

pub(crate) fn install_css(dark: bool) -> Option<gtk4::CssProvider> {
    let display = gdk::Display::default()?;
    install_ui_icons(&display);
    let provider = gtk4::CssProvider::new();
    provider.load_from_data(&css(dark));
    gtk4::style_context_add_provider_for_display(
        &display,
        &provider,
        gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
    Some(provider)
}

fn install_ui_icons(display: &gdk::Display) {
    let Ok(paths) = Paths::discover() else {
        return;
    };
    let dir = paths.icons_dir().join("ui");
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    for (name, data) in UI_ICONS {
        let path = dir.join(format!("{name}.svg"));
        if std::fs::read_to_string(&path).ok().as_deref() != Some(*data) {
            let _ = std::fs::write(&path, data);
        }
    }
    gtk4::IconTheme::for_display(display).add_search_path(&dir);
}

fn ui_icon(name: &str, size: i32) -> Image {
    let image = Image::from_icon_name(name);
    image.set_pixel_size(size);
    image
}

fn themed_name(base: &str, dark: bool) -> String {
    format!("macxvm-{base}-{}", if dark { "dark" } else { "light" })
}

pub(crate) fn themed_icon(
    base: &'static str,
    size: i32,
    dark: bool,
    registry: &Rc<RefCell<Vec<ThemedIcon>>>,
) -> Image {
    let image = Image::from_icon_name(&themed_name(base, dark));
    image.set_pixel_size(size);
    registry.borrow_mut().push(ThemedIcon {
        image: image.clone(),
        base,
        size,
    });
    image
}

pub(crate) fn watch_theme(
    provider: Option<gtk4::CssProvider>,
    marks: Rc<RefCell<Vec<(Image, i32)>>>,
    themed: Rc<RefCell<Vec<ThemedIcon>>>,
    current: Rc<Cell<bool>>,
) {
    let update: Rc<dyn Fn()> = Rc::new(move || {
        let next = prefer_dark();
        if next == current.get() {
            return;
        }
        current.set(next);
        if let Some(provider) = &provider {
            provider.load_from_data(&css(next));
        }
        for (image, size) in marks.borrow().iter() {
            apply_mark(image, *size, next);
        }
        for icon in themed.borrow().iter() {
            let name = themed_name(icon.base, next);
            icon.image.set_icon_name(Some(&name));
            icon.image.set_pixel_size(icon.size);
        }
    });
    if let Some(settings) = gtk4::Settings::default() {
        let handler = update.clone();
        settings.connect_notify_local(Some("gtk-theme-name"), move |_, _| handler());
        let handler = update.clone();
        settings.connect_notify_local(Some("gtk-application-prefer-dark-theme"), move |_, _| {
            handler()
        });
    }
    if let Some(settings) = gnome_interface_settings() {
        let handler = update.clone();
        settings.connect_changed(Some("color-scheme"), move |_, _| handler());
    }
}

pub(crate) fn css(dark: bool) -> String {
    let (bg, surface, raised, hover, sidebar, selected, border, divider, text, text2, text3) =
        if dark {
            (
                "#0E0E10", "#1C1C1E", "#2C2C2E", "#323234", "#161618", "#0F2035", "#3A3A3C",
                "#2C2C2E", "#F5F5F7", "#A1A1A6", "#9A9A9F",
            )
        } else {
            (
                "#F5F5F5", "#FFFFFF", "#FFFFFF", "#ECECEE", "#FFFFFF", "#E8F1FF", "#D2D2D7",
                "#E5E5EA", "#1D1D1F", "#5F5F5F", "#6B6B70",
            )
        };
    let (accent, accent_fill, accent_fg, accent_hover, success, danger, chip, statusbar) = if dark {
        (
            "#0A84FF", "#0066CC", "#FFFFFF", "#0055B3", "#76B900", "#FF453A", "#2C2C2E", "#121214",
        )
    } else {
        (
            "#0066CC", "#0066CC", "#FFFFFF", "#0055B3", "#4D7A00", "#C4001A", "#F2F2F7", "#FAFAFC",
        )
    };
    LAUNCHER_CSS
        .replace("@BG@", bg)
        .replace("@SURFACE@", surface)
        .replace("@RAISED@", raised)
        .replace("@HOVER@", hover)
        .replace("@SIDEBAR@", sidebar)
        .replace("@SELECTED@", selected)
        .replace("@BORDER@", border)
        .replace("@DIVIDER@", divider)
        .replace("@TEXT3@", text3)
        .replace("@TEXT2@", text2)
        .replace("@TEXT@", text)
        .replace("@ACCENT@", accent)
        .replace("@ACCENTFILL@", accent_fill)
        .replace("@ACCENTFG@", accent_fg)
        .replace("@ACCENTHOVER@", accent_hover)
        .replace("@SUCCESS@", success)
        .replace("@DANGER@", danger)
        .replace("@CHIP@", chip)
        .replace("@STATUSBAR@", statusbar)
}

fn gnome_interface_settings() -> Option<gtk4::gio::Settings> {
    let source = gtk4::gio::SettingsSchemaSource::default()?;
    let schema = source.lookup("org.gnome.desktop.interface", true)?;
    Some(gtk4::gio::Settings::new_full(
        &schema,
        None::<&gtk4::gio::SettingsBackend>,
        None,
    ))
}

pub(crate) fn prefer_dark() -> bool {
    if std::env::var_os("GTK_THEME").is_some_and(|theme| {
        theme
            .to_string_lossy()
            .to_ascii_lowercase()
            .contains("dark")
    }) {
        return true;
    }
    if let Some(settings) = gnome_interface_settings() {
        match settings.string("color-scheme").as_str() {
            "prefer-dark" => return true,
            "prefer-light" => return false,
            _ => {}
        }
    }
    gtk4::Settings::default()
        .map(|settings| {
            settings.is_gtk_application_prefer_dark_theme()
                || settings
                    .gtk_theme_name()
                    .is_some_and(|name| name.to_ascii_lowercase().contains("dark"))
        })
        .unwrap_or(false)
}

fn load_snapshot(vm: &str) -> Snapshot {
    let paths = Paths::discover().ok();
    let vm_paths = VmPaths::discover(vm).ok();
    let running = vm_paths.as_ref().is_some_and(VmPaths::is_running);
    let connected = vm_paths
        .as_ref()
        .is_some_and(|vm| ControlClient::connect(&vm.daemon_control).is_ok());
    let uptime = if running {
        vm_paths
            .as_ref()
            .and_then(|vm| std::fs::metadata(&vm.pidfile).ok())
            .and_then(|meta| meta.modified().ok())
            .and_then(|time| time.elapsed().ok())
            .map(|elapsed| elapsed.as_secs())
    } else {
        None
    };
    let (cpus, memory, resolution) = reims_resources(vm);
    let apps = paths
        .as_ref()
        .map(|paths| load_apps(paths, vm))
        .unwrap_or_default();
    let icons_dir = paths.as_ref().map(Paths::icons_dir).unwrap_or_default();
    let shared_dir = settings_shared_dir(vm).unwrap_or_else(|| home_dir().join("MacXVM/shared"));
    Snapshot {
        vm: vm.to_string(),
        running,
        connected,
        uptime,
        cpus,
        memory,
        resolution,
        apps,
        icons_dir,
        shared_dir,
    }
}

fn load_apps(paths: &Paths, vm: &str) -> Vec<App> {
    let Ok(raw) = std::fs::read_to_string(paths.app_cache(vm)) else {
        return Vec::new();
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(&raw) else {
        return Vec::new();
    };
    value
        .get("apps")
        .and_then(serde_json::Value::as_array)
        .map(|apps| {
            apps.iter()
                .filter_map(|app| {
                    Some(App {
                        name: app.get("name")?.as_str()?.to_string(),
                        bundle_id: app.get("bundle_id")?.as_str()?.to_string(),
                        version: app
                            .get("version")
                            .and_then(serde_json::Value::as_str)
                            .unwrap_or("")
                            .to_string(),
                        built_in: app
                            .get("built_in")
                            .and_then(serde_json::Value::as_bool)
                            .unwrap_or(false),
                        path: app
                            .get("path")
                            .and_then(serde_json::Value::as_str)
                            .unwrap_or("")
                            .to_string(),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

fn reims_resources(vm: &str) -> (Option<String>, Option<String>, Option<String>) {
    let Ok(paths) = Paths::discover() else {
        return (None, None, None);
    };
    let Ok(ctl) = ReimsCtl::discover(&paths) else {
        return (None, None, None);
    };
    let Ok(show) = ctl.show(vm) else {
        return (None, None, None);
    };
    let mut cpus = None;
    let mut memory = None;
    let mut resolution = None;
    for line in show.lines() {
        let line = line.trim();
        if line.starts_with("cpus ") {
            cpus = line.split_whitespace().last().map(str::to_string);
        } else if line.starts_with("memory ") {
            memory = line.split_whitespace().last().map(|value| {
                value
                    .strip_suffix('G')
                    .map(|number| format!("{number} GB"))
                    .unwrap_or_else(|| value.to_string())
            });
        } else if let Some(index) = line.find("opening at ") {
            let rest = &line[index + "opening at ".len()..];
            resolution = rest
                .split_whitespace()
                .next()
                .map(|value| value.trim_end_matches(',').to_string());
        }
    }
    (cpus, memory, resolution)
}

fn subtitle_text(snapshot: &Snapshot, mode: Mode) -> String {
    match mode {
        Mode::Launcher => {
            let state = if snapshot.running {
                format!("running {}", short_time(snapshot.uptime.unwrap_or(0)))
            } else {
                "stopped".to_string()
            };
            format!("{} · macOS · {state}", snapshot.vm)
        }
        Mode::Library => format!("{} · macOS · {} apps", snapshot.vm, snapshot.apps.len()),
    }
}

fn resource_chips(snapshot: &Snapshot) -> Vec<String> {
    let mut chips = Vec::new();
    if let Some(cpus) = &snapshot.cpus {
        chips.push(format!("{cpus} vCPU"));
    }
    if let Some(memory) = &snapshot.memory {
        chips.push(memory.clone());
    }
    if let Some(resolution) = &snapshot.resolution {
        chips.push(resolution.clone());
    }
    chips.push(format!("{} shared", display_path(&snapshot.shared_dir)));
    chips
}

fn chip(text: &str) -> Label {
    let chip = Label::new(Some(text));
    chip.add_css_class("chip");
    chip
}

#[cfg(test)]
fn resource_line(snapshot: &Snapshot) -> String {
    let mut parts = Vec::new();
    if let Some(cpus) = &snapshot.cpus {
        parts.push(format!("{cpus} vCPU"));
    }
    if let Some(memory) = &snapshot.memory {
        parts.push(format!("{memory} RAM"));
    }
    if let Some(resolution) = &snapshot.resolution {
        parts.push(resolution.clone());
    }
    parts.push("~/MacXVM shared".into());
    parts.join(" · ")
}

fn relative_time(seconds: u64) -> String {
    if seconds < 60 {
        "less than a minute".into()
    } else if seconds < 3600 {
        format!("{} minutes", seconds / 60)
    } else {
        format!("{}h {:02}m", seconds / 3600, (seconds % 3600) / 60)
    }
}

fn short_time(seconds: u64) -> String {
    if seconds < 3600 {
        format!("{}m", (seconds / 60).max(1))
    } else {
        format!("{}h {:02}m", seconds / 3600, (seconds % 3600) / 60)
    }
}

fn filtered_apps(apps: &[App], filter: FilterKind, query: &str) -> Vec<App> {
    let query = query.trim().to_ascii_lowercase();
    apps.iter()
        .filter(|app| match filter {
            FilterKind::All => true,
            FilterKind::BuiltIn => app.built_in,
            FilterKind::User => !app.built_in,
        })
        .filter(|app| query.is_empty() || app.name.to_ascii_lowercase().contains(&query))
        .cloned()
        .collect()
}

fn fill_grid(
    grid: &Grid,
    apps: &[App],
    icons_dir: &Path,
    vm: &str,
    running: bool,
    all_empty: bool,
    scan_action: ScanAction,
) {
    while let Some(child) = grid.first_child() {
        grid.remove(&child);
    }
    if apps.is_empty() {
        let card = UiBox::new(Orientation::Vertical, 8);
        card.add_css_class("empty-card");
        card.set_height_request(164);
        card.set_hexpand(true);
        let icon = ui_icon("macxvm-grid-symbolic", 28);
        icon.set_halign(Align::Center);
        icon.add_css_class("empty-icon");
        card.append(&icon);
        let title = label("No apps found", "empty-title");
        title.set_halign(Align::Center);
        title.set_xalign(0.5);
        card.append(&title);
        let caption = label(
            if all_empty {
                "The guest library has no apps yet."
            } else {
                "No app matches this search."
            },
            "caption",
        );
        caption.set_halign(Align::Center);
        caption.set_xalign(0.5);
        card.append(&caption);
        if all_empty {
            let scan = Button::with_label("Scan library");
            scan.add_css_class("primary");
            scan.set_halign(Align::Center);
            let action = scan_action.clone();
            scan.connect_clicked(move |_| {
                let action = action.borrow().clone();
                if let Some(action) = action {
                    action();
                }
            });
            card.append(&scan);
        }
        grid.attach(&card, 0, 0, 4, 1);
        return;
    }
    for (index, app) in apps.iter().enumerate() {
        let tile = app_tile(app, icons_dir, vm, running);
        grid.attach(&tile, (index % 4) as i32, (index / 4) as i32, 1, 1);
    }
}

fn app_tile(app: &App, icons_dir: &Path, vm: &str, running: bool) -> Button {
    let button = Button::new();
    button.add_css_class("tile");
    button.set_height_request(104);
    button.set_hexpand(true);
    button.set_tooltip_text(Some(&app.path));
    button.set_sensitive(running);
    let body = UiBox::new(Orientation::Vertical, 4);
    body.append(&app_image(app, icons_dir));
    let name = label(&app.name, "tile-name");
    name.set_halign(Align::Start);
    name.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    body.append(&name);
    let version = label(&app.version, "tile-version");
    version.set_halign(Align::Start);
    body.append(&version);
    button.set_child(Some(&body));
    let vm = vm.to_string();
    let bundle = app.bundle_id.clone();
    button.connect_clicked(move |_| {
        spawn_cli(vec![
            "apps".into(),
            "--name".into(),
            vm.clone(),
            "launch".into(),
            bundle.clone(),
        ]);
    });
    button
}

fn app_image(app: &App, icons_dir: &Path) -> Image {
    if let Some(bytes) = bundled_icon(app) {
        if let Some(texture) = texture_from_bytes(bytes) {
            let image = Image::from_paintable(Some(&texture));
            image.set_pixel_size(44);
            image.set_halign(Align::Start);
            return image;
        }
    }
    if let Some(texture) = cached_icon(app, icons_dir) {
        let image = Image::from_paintable(Some(&texture));
        image.set_pixel_size(44);
        image.set_halign(Align::Start);
        return image;
    }
    let image = ui_icon("macxvm-grid-symbolic", 44);
    image.set_halign(Align::Start);
    image.add_css_class("tile-icon");
    image
}

fn bundled_icon(app: &App) -> Option<&'static [u8]> {
    let name = app.name.as_str();
    let bundle = app.bundle_id.as_str();
    if bundle == "com.apple.Safari" || name == "Safari" {
        Some(SAFARI_ICON)
    } else if bundle.starts_with("com.apple.dt.Xcode") || name == "Xcode" {
        Some(XCODE_ICON)
    } else if bundle == "com.apple.finder" || name == "Finder" {
        Some(FINDER_ICON)
    } else if bundle == "com.apple.Terminal" || name == "Terminal" {
        Some(TERMINAL_ICON)
    } else if bundle == "com.apple.Notes" || name == "Notes" {
        Some(NOTES_ICON)
    } else if bundle == "com.apple.Photos" || name == "Photos" {
        Some(PHOTOS_ICON)
    } else if bundle == "com.apple.MobileSMS" || name == "Messages" {
        Some(MESSAGES_ICON)
    } else if bundle == "com.apple.systempreferences"
        || name == "System Settings"
        || name == "System Preferences"
    {
        Some(SETTINGS_ICON)
    } else if bundle == "com.apple.mail" || name == "Mail" {
        Some(MAIL_ICON)
    } else if bundle == "com.apple.iCal" || name == "Calendar" {
        Some(CALENDAR_ICON)
    } else if bundle == "com.apple.Music" || name == "Music" {
        Some(MUSIC_ICON)
    } else if bundle == "com.apple.AppStore" || name == "App Store" {
        Some(APP_STORE_ICON)
    } else {
        None
    }
}

fn cached_icon(app: &App, icons_dir: &Path) -> Option<gdk::Texture> {
    let slug: String = app
        .bundle_id
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' || c == '-' {
                c
            } else {
                '-'
            }
        })
        .collect();
    if slug.is_empty() {
        return None;
    }
    gdk::Texture::from_filename(icons_dir.join(format!("{slug}.png"))).ok()
}

fn texture_from_bytes(bytes: &'static [u8]) -> Option<gdk::Texture> {
    gdk::Texture::from_bytes(&glib::Bytes::from_static(bytes)).ok()
}

pub(crate) fn machine_card(
    vm: &str,
    dark: bool,
    marks: &Rc<RefCell<Vec<(Image, i32)>>>,
) -> (UiBox, UiBox) {
    let card = UiBox::new(Orientation::Horizontal, 10);
    card.add_css_class("machine-card");
    card.append(&mark(24, dark, marks));
    let text = UiBox::new(Orientation::Vertical, 1);
    let name_row = UiBox::new(Orientation::Horizontal, 6);
    let name = label(vm, "machine-name");
    let dot_holder = UiBox::new(Orientation::Horizontal, 0);
    name_row.append(&name);
    name_row.append(&dot_holder);
    text.append(&name_row);
    text.append(&label("macOS", "machine-os"));
    card.append(&text);
    (card, dot_holder)
}

pub(crate) fn nav_button(icon: &str, text: &str) -> Button {
    let button = Button::new();
    button.add_css_class("nav-button");
    let row = UiBox::new(Orientation::Horizontal, 10);
    row.set_margin_start(4);
    let image = ui_icon(icon, 16);
    image.add_css_class("nav-icon");
    row.append(&image);
    row.append(&label(text, "nav-label"));
    button.set_child(Some(&row));
    button
}

fn seg_button(text: &str) -> Button {
    let button = Button::with_label(text);
    button.add_css_class("seg");
    button
}

fn quick_button(
    icon: &'static str,
    title: &str,
    subtitle: &str,
    dark: bool,
    themed: &Rc<RefCell<Vec<ThemedIcon>>>,
) -> Button {
    let button = Button::new();
    button.add_css_class("quick");
    button.set_hexpand(true);
    button.set_height_request(84);
    let row = UiBox::new(Orientation::Horizontal, 12);
    let image = themed_icon(icon, 20, dark, themed);
    image.add_css_class("quick-icon");
    row.append(&image);
    let text = UiBox::new(Orientation::Vertical, 2);
    text.append(&label(title, "quick-title"));
    text.append(&label(subtitle, "quick-sub"));
    row.append(&text);
    button.set_child(Some(&row));
    button
}

pub(crate) fn window_control(
    icon: &'static str,
    dark: bool,
    themed: &Rc<RefCell<Vec<ThemedIcon>>>,
) -> Button {
    let button = Button::new();
    button.add_css_class("window-control");
    button.set_size_request(24, 24);
    button.set_child(Some(&themed_icon(icon, 16, dark, themed)));
    button
}

pub(crate) fn label(text: &str, class: &str) -> Label {
    let label = Label::new(Some(text));
    label.add_css_class(class);
    label.set_xalign(0.0);
    label
}

pub(crate) fn dot(class: &str) -> UiBox {
    let dot = UiBox::new(Orientation::Vertical, 0);
    dot.add_css_class("dot");
    dot.add_css_class(class);
    dot.set_size_request(6, 6);
    dot.set_valign(Align::Center);
    dot
}

pub(crate) fn set_dot(dot: &UiBox, ok: bool) {
    if ok {
        dot.add_css_class("dot-success");
        dot.remove_css_class("dot-muted");
    } else {
        dot.add_css_class("dot-muted");
        dot.remove_css_class("dot-success");
    }
}

fn cli_path() -> PathBuf {
    macxvm_backend::find_binary(macxvm_backend::CLI_BINARY)
        .unwrap_or_else(|| PathBuf::from(macxvm_backend::CLI_BINARY))
}

pub(crate) fn spawn_cli(args: Vec<String>) {
    let _ = Command::new(cli_path()).args(args).spawn();
}

pub(crate) fn spawn_program(program: &str, args: Vec<String>) {
    let _ = Command::new(program).args(args).spawn();
}

pub(crate) fn settings_shared_dir(vm: &str) -> Option<PathBuf> {
    let paths = Paths::discover().ok()?;
    let settings = SettingsStore::for_paths(&paths).load();
    let _ = vm;
    settings.shared_folder.map(PathBuf::from)
}

pub(crate) fn display_path(path: &Path) -> String {
    let home = home_dir();
    match path.strip_prefix(&home) {
        Ok(relative) => format!("~/{}", relative.display()),
        Err(_) => path.display().to_string(),
    }
}

pub(crate) fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default()
}

pub(crate) fn mark(size: i32, dark: bool, marks: &Rc<RefCell<Vec<(Image, i32)>>>) -> Image {
    let image = Image::new();
    apply_mark(&image, size, dark);
    marks.borrow_mut().push((image.clone(), size));
    image
}

pub(crate) fn apply_mark(image: &Image, size: i32, dark: bool) {
    let bytes = if dark { MARK_DARK } else { MARK_LIGHT };
    if let Some(texture) = texture_from_bytes(bytes) {
        image.set_paintable(Some(&texture));
        image.set_pixel_size(size);
    } else {
        image.set_icon_name(Some("application-x-executable"));
        image.set_pixel_size(size);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(name: &str, bundle_id: &str, built_in: bool) -> App {
        App {
            name: name.into(),
            bundle_id: bundle_id.into(),
            version: "1.0".into(),
            built_in,
            path: format!("/Applications/{name}.app"),
        }
    }

    #[test]
    fn filters_follow_the_segment_and_the_query() {
        let apps = vec![
            app("Safari", "com.apple.Safari", true),
            app("Xcode", "com.apple.dt.Xcode", false),
        ];
        assert_eq!(filtered_apps(&apps, FilterKind::All, "xco").len(), 1);
        assert_eq!(
            filtered_apps(&apps, FilterKind::BuiltIn, "")
                .first()
                .unwrap()
                .name,
            "Safari"
        );
        assert_eq!(
            filtered_apps(&apps, FilterKind::User, "")
                .first()
                .unwrap()
                .name,
            "Xcode"
        );
    }

    #[test]
    fn the_resource_line_drops_missing_values() {
        let mut snapshot = Snapshot::default();
        assert_eq!(resource_line(&snapshot), "~/MacXVM shared");
        snapshot.cpus = Some("8".into());
        snapshot.memory = Some("12 GB".into());
        snapshot.resolution = Some("1920x1080".into());
        assert_eq!(
            resource_line(&snapshot),
            "8 vCPU · 12 GB RAM · 1920x1080 · ~/MacXVM shared"
        );
    }

    #[test]
    fn times_are_human_and_short() {
        assert_eq!(relative_time(30), "less than a minute");
        assert_eq!(relative_time(42 * 60), "42 minutes");
        assert_eq!(short_time(42 * 60), "42m");
        assert_eq!(short_time(3660), "1h 01m");
    }
}
