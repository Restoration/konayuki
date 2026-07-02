mod player;
mod queue;
mod window;

use adw::prelude::*;
use gtk::{gio, glib};

use crate::window::build_window;

pub const APP_ID: &str = "io.github.Restoration.Konayuki";

fn main() -> glib::ExitCode {
    let app = adw::Application::builder()
        .application_id(APP_ID)
        .flags(gio::ApplicationFlags::HANDLES_OPEN)
        .build();

    app.connect_activate(|app| {
        let window = build_window(app);
        window.present();
    });

    // Invoked when launched with file arguments, e.g. `konayuki file.mp3`.
    // Will be replaced with queue insertion in Phase 1.
    app.connect_open(|app, _files, _hint| {
        app.activate();
    });

    app.run()
}
