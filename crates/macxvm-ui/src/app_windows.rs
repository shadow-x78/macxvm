// MacXVM - rootless application windows (Apache-2.0)
// https://github.com/shadow-x78/macxvm

use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::mpsc::{channel, sync_channel, Sender};
use std::time::Duration;

use gtk4::prelude::*;
use gtk4::{glib, Application, ApplicationWindow, Picture};
use macxvm_daemon::protocol::{ControlClient, Frame};
use macxvm_window::{crop_rgba, Rect, Size, WindowDescriptor};

use crate::desktop::{start_control_input, start_frames};
use crate::input::install_input;

pub struct AppWindowsConfig {
    pub title: String,
    pub control_socket: PathBuf,
    pub frames_socket: PathBuf,
    pub super_is_command: bool,
}

const MIN_WINDOW_WIDTH: u32 = 200;
const MIN_WINDOW_HEIGHT: u32 = 120;
const MAX_WINDOW_WIDTH: u32 = 7680;
const MAX_WINDOW_HEIGHT: u32 = 4320;

struct HostWindow {
    window: ApplicationWindow,
    picture: Picture,
    bounds: Rect,
    origin: Rc<Cell<(i32, i32)>>,
    size: Rc<Cell<(u32, u32)>>,
}

struct WindowBook {
    app: Application,
    input: Sender<Vec<serde_json::Value>>,
    title_prefix: String,
    super_is_command: bool,
    hosts: HashMap<u64, HostWindow>,
    dismissed: HashSet<u64>,
}

pub fn run_app_windows(config: AppWindowsConfig) -> Result<(), String> {
    let (frame_tx, frame_rx) = sync_channel::<Frame>(2);
    start_frames(&config.frames_socket, frame_tx)?;
    let input = start_control_input(&config.control_socket)?;
    let (list_tx, list_rx) = channel::<Vec<WindowDescriptor>>();
    start_poll(config.control_socket.clone(), list_tx);
    let frame_rx = Rc::new(std::cell::RefCell::new(Some(frame_rx)));
    let list_rx = Rc::new(std::cell::RefCell::new(Some(list_rx)));

    let app = Application::builder()
        .application_id("org.macxvm.Apps")
        .flags(gtk4::gio::ApplicationFlags::NON_UNIQUE)
        .build();
    let title = Rc::new(config.title);
    let super_is_command = config.super_is_command;
    app.connect_activate(move |app| {
        gtk4::Window::set_default_icon_name("macxvm");
        let hold = app.hold();
        let frame_rx = frame_rx.borrow_mut().take();
        let list_rx = list_rx.borrow_mut().take();
        let (Some(frame_rx), Some(list_rx)) = (frame_rx, list_rx) else {
            return;
        };
        let book = Rc::new(std::cell::RefCell::new(WindowBook::new(
            app.clone(),
            input.clone(),
            (*title).clone(),
            super_is_command,
        )));
        let timer_book = book.clone();
        glib::timeout_add_local(Duration::from_millis(16), move || {
            let _ = &hold;
            let app = timer_book.borrow().app.clone();
            let mut disconnected = false;
            loop {
                match frame_rx.try_recv() {
                    Ok(frame) => WindowBook::render(&timer_book, &frame),
                    Err(std::sync::mpsc::TryRecvError::Empty) => break,
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        disconnected = true;
                        break;
                    }
                }
            }
            while let Ok(windows) = list_rx.try_recv() {
                WindowBook::update(&timer_book, windows);
            }
            if disconnected {
                app.quit();
                glib::ControlFlow::Break
            } else {
                glib::ControlFlow::Continue
            }
        });
    });
    app.run_with_args(&["macxvm-apps"]);
    Ok(())
}

impl WindowBook {
    fn new(
        app: Application,
        input: Sender<Vec<serde_json::Value>>,
        title_prefix: String,
        super_is_command: bool,
    ) -> Self {
        Self {
            app,
            input,
            title_prefix,
            super_is_command,
            hosts: HashMap::new(),
            dismissed: HashSet::new(),
        }
    }

    fn update(book: &Rc<std::cell::RefCell<WindowBook>>, descriptors: Vec<WindowDescriptor>) {
        let mut create = Vec::new();
        {
            let mut this = book.borrow_mut();
            let ids: HashSet<u64> = descriptors.iter().map(|window| window.id).collect();
            let stale: Vec<u64> = this
                .hosts
                .keys()
                .filter(|id| !ids.contains(id))
                .copied()
                .collect();
            for id in stale {
                if let Some(host) = this.hosts.remove(&id) {
                    host.window.destroy();
                }
            }
            this.dismissed.retain(|id| ids.contains(id));
            for window in descriptors {
                if this.dismissed.contains(&window.id) {
                    continue;
                }
                if let Some(host) = this.hosts.get_mut(&window.id) {
                    if host.bounds != window.bounds {
                        host.bounds = window.bounds;
                        host.origin.set((window.bounds.x, window.bounds.y));
                        host.size.set((window.bounds.width, window.bounds.height));
                        host.window.set_default_size(
                            window
                                .bounds
                                .width
                                .clamp(MIN_WINDOW_WIDTH, MAX_WINDOW_WIDTH)
                                as i32,
                            window
                                .bounds
                                .height
                                .clamp(MIN_WINDOW_HEIGHT, MAX_WINDOW_HEIGHT)
                                as i32,
                        );
                    }
                } else {
                    create.push(window);
                }
            }
        }
        for window in create {
            WindowBook::create(book, window);
        }
    }

    fn create(book: &Rc<std::cell::RefCell<WindowBook>>, descriptor: WindowDescriptor) {
        let (app, input, prefix, super_is_command) = {
            let this = book.borrow();
            (
                this.app.clone(),
                this.input.clone(),
                this.title_prefix.clone(),
                this.super_is_command,
            )
        };
        let title = if prefix.is_empty() {
            descriptor.title.clone()
        } else {
            format!("{} - {}", prefix, descriptor.title)
        };
        let window = ApplicationWindow::builder()
            .application(&app)
            .title(&title)
            .default_width(
                descriptor
                    .bounds
                    .width
                    .clamp(MIN_WINDOW_WIDTH, MAX_WINDOW_WIDTH) as i32,
            )
            .default_height(
                descriptor
                    .bounds
                    .height
                    .clamp(MIN_WINDOW_HEIGHT, MAX_WINDOW_HEIGHT) as i32,
            )
            .build();
        let picture = Picture::new();
        picture.set_can_shrink(true);
        picture.set_content_fit(gtk4::ContentFit::Contain);
        picture.set_hexpand(true);
        picture.set_vexpand(true);
        picture.set_focusable(true);
        window.set_child(Some(&picture));

        let origin = Rc::new(Cell::new((descriptor.bounds.x, descriptor.bounds.y)));
        let size = Rc::new(Cell::new((
            descriptor.bounds.width,
            descriptor.bounds.height,
        )));
        install_input(
            &picture,
            input,
            size.clone(),
            origin.clone(),
            macxvm_input::ModifierPolicy { super_is_command },
        );

        let close_book = book.clone();
        let close_id = descriptor.id;
        window.connect_close_request(move |_| {
            let mut this = close_book.borrow_mut();
            if let Some(host) = this.hosts.get(&close_id) {
                host.window.set_visible(false);
            }
            this.dismissed.insert(close_id);
            glib::Propagation::Stop
        });

        let host = HostWindow {
            window,
            picture,
            bounds: descriptor.bounds,
            origin,
            size,
        };
        book.borrow_mut().hosts.insert(descriptor.id, host);
        if let Some(host) = book.borrow().hosts.get(&descriptor.id) {
            host.window.present();
            host.picture.grab_focus();
        }
    }

    fn render(book: &Rc<std::cell::RefCell<WindowBook>>, frame: &Frame) {
        let Ok(frame_size) = Size::new(frame.width, frame.height) else {
            return;
        };
        let mut this = book.borrow_mut();
        for host in this.hosts.values_mut() {
            let Some(crop) = host.bounds.clamp(frame_size) else {
                continue;
            };
            if crop.width != host.size.get().0 || crop.height != host.size.get().1 {
                host.size.set((crop.width, crop.height));
                host.origin.set((crop.x, crop.y));
            }
            let Ok(pixels) = crop_rgba(&frame.pixels, frame_size, crop) else {
                continue;
            };
            let texture = crate::texture::rgba_texture(&pixels, crop.width, crop.height);
            host.picture.set_paintable(Some(&texture));
        }
    }
}

fn start_poll(path: PathBuf, tx: Sender<Vec<WindowDescriptor>>) {
    std::thread::spawn(move || {
        let mut client = match ControlClient::connect(&path) {
            Ok(client) => client,
            Err(error) => {
                eprintln!("macxvm: windows control {}: {error}", path.display());
                return;
            }
        };
        let mut last_error = String::new();
        loop {
            match client.windows() {
                Ok(windows) => {
                    last_error.clear();
                    let _ = tx.send(windows);
                }
                Err(error) => {
                    let text = error.to_string();
                    if text != last_error {
                        eprintln!("macxvm: window reporter: {text}");
                        last_error = text;
                    }
                }
            }
            std::thread::sleep(Duration::from_millis(500));
        }
    });
}
