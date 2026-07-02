use adw::prelude::*;
use gtk::gio;

use crate::APP_ID;

pub fn build_window(app: &adw::Application) -> adw::ApplicationWindow {
    let header = adw::HeaderBar::new();

    // Placeholder; replaced by the queue ListView in Phase 1
    let status = adw::StatusPage::builder()
        .icon_name("audio-x-generic-symbolic")
        .title("Konayuki")
        .description("Open a file or folder to start playing")
        .build();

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

    bind_window_state(&window);

    window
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
