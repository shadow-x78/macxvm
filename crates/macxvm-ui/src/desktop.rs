// MacXVM - full-desktop GTK4 window (Apache-2.0)
// https://github.com/shadow-x78/macxvm

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::mpsc::{channel, sync_channel, Receiver, Sender, SyncSender};
use std::time::Duration;

use gtk4::prelude::*;
use gtk4::{glib, Application, ApplicationWindow, Picture};
use macxvm_daemon::protocol::{ControlClient, Frame, FrameClient};

use crate::input::install_input;

pub struct DesktopConfig {
    pub title: String,
    pub control_socket: PathBuf,
    pub frames_socket: PathBuf,
    pub super_is_command: bool,
}

pub fn run_desktop(config: DesktopConfig) -> Result<(), String> {
    let (frame_tx, frame_rx) = sync_channel::<Frame>(2);
    start_frames(&config.frames_socket, frame_tx)?;
    let input = start_control_input(&config.control_socket)?;
    let frame_rx = Rc::new(RefCell::new(Some(frame_rx)));
    let title = config.title;
    let super_is_command = config.super_is_command;
    let app = Application::builder()
        .application_id("org.macxvm.Desktop")
        .flags(gtk4::gio::ApplicationFlags::NON_UNIQUE)
        .build();
    app.connect_activate(move |app| {
        gtk4::Window::set_default_icon_name("macxvm");
        let rx = frame_rx.borrow_mut().take();
        build_window(app, &title, rx, input.clone(), super_is_command);
    });
    app.run_with_args(&["macxvm-desktop"]);
    Ok(())
}

pub(crate) fn start_frames(path: &Path, tx: SyncSender<Frame>) -> Result<(), String> {
    let path = path.to_path_buf();
    std::thread::spawn(move || {
        let mut client = match FrameClient::connect(&path) {
            Ok(client) => client,
            Err(error) => {
                eprintln!("macxvm: frames {}: {error}", path.display());
                return;
            }
        };
        loop {
            match client.read_frame() {
                Ok(frame) => {
                    let _ = tx.try_send(frame);
                }
                Err(error) => {
                    eprintln!("macxvm: frames: {error}");
                    break;
                }
            }
        }
    });
    Ok(())
}

pub(crate) fn start_control_input(path: &Path) -> Result<Sender<Vec<serde_json::Value>>, String> {
    let (tx, rx) = channel::<Vec<serde_json::Value>>();
    let path = path.to_path_buf();
    std::thread::spawn(move || {
        let mut client = match ControlClient::connect(&path) {
            Ok(client) => client,
            Err(error) => {
                eprintln!("macxvm: control {}: {error}", path.display());
                return;
            }
        };
        while let Ok(events) = rx.recv() {
            if let Err(error) = client.input(events) {
                eprintln!("macxvm: input: {error}");
                break;
            }
        }
    });
    Ok(tx)
}

fn build_window(
    app: &Application,
    title: &str,
    frame_rx: Option<Receiver<Frame>>,
    input: Sender<Vec<serde_json::Value>>,
    super_is_command: bool,
) {
    let picture = Picture::new();
    picture.set_can_shrink(true);
    picture.set_content_fit(gtk4::ContentFit::Contain);
    picture.set_hexpand(true);
    picture.set_vexpand(true);
    picture.set_focusable(true);

    let window = ApplicationWindow::builder()
        .application(app)
        .title(title)
        .default_width(1280)
        .default_height(720)
        .build();
    window.set_child(Some(&picture));

    let current = Rc::new(Cell::new((16u32, 9u32)));

    if let Some(rx) = frame_rx {
        let picture_clone = picture.clone();
        let current_clone = current.clone();
        let window_close = window.clone();
        let app_close = app.clone();
        glib::timeout_add_local(Duration::from_millis(16), move || {
            loop {
                match rx.try_recv() {
                    Ok(frame) => {
                        let texture =
                            crate::texture::rgba_texture(&frame.pixels, frame.width, frame.height);
                        picture_clone.set_paintable(Some(&texture));
                        current_clone.set((frame.width, frame.height));
                    }
                    Err(std::sync::mpsc::TryRecvError::Empty) => break,
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        window_close.close();
                        app_close.quit();
                        return glib::ControlFlow::Break;
                    }
                }
            }
            glib::ControlFlow::Continue
        });
    }

    install_input(
        &picture,
        input,
        current,
        Rc::new(Cell::new((0, 0))),
        macxvm_input::ModifierPolicy { super_is_command },
    );

    window.present();
    picture.grab_focus();
}
