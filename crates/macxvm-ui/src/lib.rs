// MacXVM - GTK4 windows (Apache-2.0)
// https://github.com/shadow-x78/macxvm

pub mod app_windows;
pub mod audio_gui;
pub mod desktop;
pub mod input;
pub mod manager;
pub mod settings_gui;
mod texture;

pub use app_windows::{run_app_windows, AppWindowsConfig};
pub use audio_gui::run_audio_settings;
pub use desktop::{run_desktop, DesktopConfig};
pub use manager::run_manager;
pub use settings_gui::run_settings_gui;
