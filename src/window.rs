use std::rc::Rc;

use adw::prelude::*;
use gtk::glib::{self, clone};
use gtk::{gio, FileDialog};

use crate::controller::PlayerController;
use crate::queue::Queue;
use crate::ui;
use crate::APP_ID;

pub fn build_window(app: &adw::Application, queue: &Rc<Queue>) -> adw::ApplicationWindow {
    let queue = queue.clone();
    let controller = PlayerController::new(queue.clone());

    let open_files = gtk::Button::from_icon_name("document-open-symbolic");
    open_files.set_tooltip_text(Some("Open Files…"));
    let open_folder = gtk::Button::from_icon_name("folder-open-symbolic");
    open_folder.set_tooltip_text(Some("Open Folder…"));

    let header = adw::HeaderBar::new();
    header.pack_start(&open_files);
    header.pack_start(&open_folder);

    // Empty state until something is queued, then the queue list.
    let open_from_empty = gtk::Button::builder()
        .label("Open Files…")
        .halign(gtk::Align::Center)
        .css_classes(["suggested-action", "pill"])
        .build();
    let status = adw::StatusPage::builder()
        .icon_name("audio-x-generic-symbolic")
        .title("Konayuki")
        .description("Open a file or folder to start playing")
        .child(&open_from_empty)
        .build();

    let stack = gtk::Stack::builder()
        .transition_type(gtk::StackTransitionType::Crossfade)
        .build();
    stack.add_named(&status, Some("empty"));
    stack.add_named(&ui::queue_list(&queue, &controller), Some("queue"));

    queue.model().connect_items_changed(clone!(
        #[weak]
        stack,
        move |model, _, _, _| {
            let page = if model.n_items() == 0 {
                "empty"
            } else {
                "queue"
            };
            stack.set_visible_child_name(page);
        }
    ));

    // Playback errors surface as toasts.
    let toast_overlay = adw::ToastOverlay::new();
    toast_overlay.set_child(Some(&stack));

    // Drop audio files (or folders) anywhere on the window to enqueue them.
    let drop_target = gtk::DropTarget::new(
        gtk::gdk::FileList::static_type(),
        gtk::gdk::DragAction::COPY,
    );
    drop_target.connect_drop(clone!(
        #[strong]
        queue,
        move |_, value, _, _| {
            let Ok(files) = value.get::<gtk::gdk::FileList>() else {
                return false;
            };
            for file in files.files() {
                let Some(path) = file.path() else { continue };
                if path.is_dir() {
                    queue.add_folder(&path);
                } else {
                    queue.add_file(&path);
                }
            }
            true
        }
    ));
    toast_overlay.add_controller(drop_target);
    controller.state().connect_error(clone!(
        #[weak]
        toast_overlay,
        move |_, message| {
            toast_overlay.add_toast(adw::Toast::new(message));
        }
    ));

    let toolbar_view = adw::ToolbarView::new();
    toolbar_view.add_top_bar(&header);
    toolbar_view.set_content(Some(&toast_overlay));
    toolbar_view.add_bottom_bar(&ui::player_bar(&controller));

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
    open_from_empty.connect_clicked(clone!(
        #[weak]
        window,
        #[strong]
        queue,
        move |_| open_files_dialog(&window, &queue)
    ));

    add_actions(app, &window, &queue, &controller);
    bind_window_state(&window);
    bind_gradient_background(&window, &controller);
    crate::player::mpris::setup(&controller);

    window
}

/// Window actions and their keyboard shortcuts (documented in the README).
fn add_actions(
    app: &adw::Application,
    window: &adw::ApplicationWindow,
    queue: &Rc<Queue>,
    controller: &Rc<PlayerController>,
) {
    let play_pause = gio::ActionEntry::builder("play-pause")
        .activate(clone!(
            #[strong(rename_to = controller)]
            controller,
            move |_: &adw::ApplicationWindow, _, _| controller.toggle_play_pause()
        ))
        .build();
    let next = gio::ActionEntry::builder("next")
        .activate(clone!(
            #[strong(rename_to = controller)]
            controller,
            move |_: &adw::ApplicationWindow, _, _| controller.next()
        ))
        .build();
    let previous = gio::ActionEntry::builder("previous")
        .activate(clone!(
            #[strong(rename_to = controller)]
            controller,
            move |_: &adw::ApplicationWindow, _, _| controller.previous()
        ))
        .build();
    let open_files = gio::ActionEntry::builder("open-files")
        .activate(clone!(
            #[strong(rename_to = queue)]
            queue,
            move |window: &adw::ApplicationWindow, _, _| open_files_dialog(window, &queue)
        ))
        .build();
    let open_folder = gio::ActionEntry::builder("open-folder")
        .activate(clone!(
            #[strong(rename_to = queue)]
            queue,
            move |window: &adw::ApplicationWindow, _, _| open_folder_dialog(window, &queue)
        ))
        .build();

    window.add_action_entries([play_pause, next, previous, open_files, open_folder]);

    app.set_accels_for_action("win.play-pause", &["space"]);
    app.set_accels_for_action("win.next", &["<primary>Right"]);
    app.set_accels_for_action("win.previous", &["<primary>Left"]);
    app.set_accels_for_action("win.open-files", &["<primary>o"]);
    app.set_accels_for_action("win.open-folder", &["<primary><shift>o"]);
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

/// Tint the window with a gradient from the current cover art, Amberol
/// style. Cleared when nothing plays or the song has no usable art.
fn bind_gradient_background(window: &adw::ApplicationWindow, controller: &Rc<PlayerController>) {
    window.set_widget_name("konayuki-window");

    let provider = gtk::CssProvider::new();
    let Some(display) = gtk::gdk::Display::default() else {
        return;
    };
    gtk::style_context_add_provider_for_display(
        &display,
        &provider,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );

    controller.connect_song_changed(move |song| {
        let css = song
            .and_then(|song| song.cover_art())
            .and_then(|bytes| gtk::gdk::Texture::from_bytes(&bytes).ok())
            .map(|texture| ui::background_css(&texture))
            .unwrap_or_default();
        provider.load_from_string(&css);
    });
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
