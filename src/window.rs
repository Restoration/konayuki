use std::rc::Rc;

use adw::prelude::*;
use gtk::glib::{self, clone};
use gtk::{gio, FileDialog};

use crate::queue::Queue;
use crate::APP_ID;

pub fn build_window(app: &adw::Application, queue: &Rc<Queue>) -> adw::ApplicationWindow {
    let queue = queue.clone();

    let open_files = gtk::Button::from_icon_name("document-open-symbolic");
    open_files.set_tooltip_text(Some("Open Files…"));
    let open_folder = gtk::Button::from_icon_name("folder-open-symbolic");
    open_folder.set_tooltip_text(Some("Open Folder…"));

    let header = adw::HeaderBar::new();
    header.pack_start(&open_files);
    header.pack_start(&open_folder);

    // Placeholder; replaced by the queue ListView in Phase 1
    let status = adw::StatusPage::builder()
        .icon_name("audio-x-generic-symbolic")
        .title("Konayuki")
        .description("Open a file or folder to start playing")
        .build();

    // Make additions visible until the ListView lands.
    queue.model().connect_items_changed(clone!(
        #[weak]
        status,
        move |model, _, _, _| {
            status.set_description(Some(&format!("{} songs queued", model.n_items())));
        }
    ));

    let toolbar_view = adw::ToolbarView::new();
    toolbar_view.add_top_bar(&header);
    toolbar_view.set_content(Some(&status));

    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("Konayuki")
        .default_width(480)
        .default_height(640)
        .width_request(360)
        .height_request(480)
        .content(&toolbar_view)
        .build();

    open_files.connect_clicked(clone!(
        #[weak]
        window,
        #[strong]
        queue,
        move |_| open_files_dialog(&window, &queue)
    ));
    open_folder.connect_clicked(clone!(
        #[weak]
        window,
        #[strong]
        queue,
        move |_| open_folder_dialog(&window, &queue)
    ));

    bind_window_state(&window);

    window
}

/// Let the user pick audio files and enqueue them in selection order.
fn open_files_dialog(window: &adw::ApplicationWindow, queue: &Rc<Queue>) {
    let filter = gtk::FileFilter::new();
    filter.set_name(Some("Audio files"));
    filter.add_mime_type("audio/*");

    let filters = gio::ListStore::new::<gtk::FileFilter>();
    filters.append(&filter);

    let dialog = FileDialog::builder()
        .title("Open Files")
        .filters(&filters)
        .build();

    dialog.open_multiple(
        Some(window),
        gio::Cancellable::NONE,
        clone!(
            #[strong]
            queue,
            move |result| {
                // Err covers dismissal too; nothing to do either way.
                let Ok(files) = result else { return };
                for file in files.iter::<gio::File>().flatten() {
                    if let Some(path) = file.path() {
                        queue.add_file(&path);
                    }
                }
            }
        ),
    );
}

/// Let the user pick a folder and enqueue every audio file inside it.
fn open_folder_dialog(window: &adw::ApplicationWindow, queue: &Rc<Queue>) {
    let dialog = FileDialog::builder().title("Open Folder").build();

    dialog.select_folder(
        Some(window),
        gio::Cancellable::NONE,
        clone!(
            #[strong]
            queue,
            move |result| {
                let Ok(folder) = result else { return };
                if let Some(path) = folder.path() {
                    queue.add_folder(&path);
                }
            }
        ),
    );
}

/// Persist and restore window size and maximized state via GSettings.
/// Volume and queue restoration will be added to the same schema from Phase 1.
fn bind_window_state(window: &adw::ApplicationWindow) {
    let settings = gio::Settings::new(APP_ID);

    settings
        .bind("window-width", window, "default-width")
        .build();
    settings
        .bind("window-height", window, "default-height")
        .build();
    settings
        .bind("window-maximized", window, "maximized")
        .build();
}
