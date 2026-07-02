mod controller;
mod player;
mod queue;
mod ui;
mod window;

use std::rc::Rc;

use adw::prelude::*;
use gtk::gio;
use gtk::glib::{self, clone};

use crate::queue::Queue;
use crate::window::build_window;

pub const APP_ID: &str = "io.github.Restoration.Konayuki";

fn main() -> glib::ExitCode {
    let app = adw::Application::builder()
        .application_id(APP_ID)
        .flags(gio::ApplicationFlags::HANDLES_OPEN)
        .build();

    // One queue for the lifetime of the app, shared by the window UI and the
    // file-manager open path. Contents persist across restarts.
    let queue = Rc::new(Queue::new());
    app.connect_startup(clone!(
        #[strong]
        queue,
        move |_| {
            // Settings need the schema, which is only guaranteed once the
            // app is running (not at process start in tests).
            let settings = gio::Settings::new(APP_ID);
            queue.restore_from(&settings);
            queue.persist_to(&settings);
        }
    ));

    app.connect_activate(clone!(
        #[strong]
        queue,
        move |app| {
            present_window(app, &queue);
        }
    ));

    // Invoked when launched with file arguments, e.g. `konayuki file.mp3`,
    // or when a file manager opens audio files with us.
    app.connect_open(clone!(
        #[strong]
        queue,
        move |app, files, _hint| {
            present_window(app, &queue);
            for file in files {
                let Some(path) = file.path() else { continue };
                if path.is_dir() {
                    queue.add_folder(&path);
                } else {
                    queue.add_file(&path);
                }
            }
        }
    ));

    app.run()
}

/// Present the existing window, building it on first use — `open` must not
/// spawn a second window when one is already up.
fn present_window(app: &adw::Application, queue: &Rc<Queue>) {
    match app.active_window() {
        Some(window) => window.present(),
        None => build_window(app, queue).present(),
    }
}
