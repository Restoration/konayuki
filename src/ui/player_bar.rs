use std::rc::Rc;

use gtk::glib::{self, clone};
use gtk::prelude::*;

use crate::controller::PlayerController;

/// Bottom bar: current-song labels, transport buttons, and the seek scale.
pub fn player_bar(controller: &Rc<PlayerController>) -> gtk::Box {
    let title = gtk::Label::builder()
        .label("Not playing")
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .css_classes(["heading"])
        .build();
    let artist = gtk::Label::builder()
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .css_classes(["dim-label", "caption"])
        .build();

    controller.connect_song_changed(clone!(
        #[weak]
        title,
        #[weak]
        artist,
        move |song| match song {
            Some(song) => {
                title.set_text(&song.title());
                artist.set_text(&song.artist());
            }
            None => {
                title.set_text("Not playing");
                artist.set_text("");
            }
        }
    ));

    let previous = gtk::Button::from_icon_name("media-skip-backward-symbolic");
    previous.set_tooltip_text(Some("Previous"));
    previous.connect_clicked(clone!(
        #[strong(rename_to = controller)]
        controller,
        move |_| controller.previous()
    ));

    let play = gtk::Button::from_icon_name("media-playback-start-symbolic");
    play.set_tooltip_text(Some("Play/Pause"));
    play.connect_clicked(clone!(
        #[strong(rename_to = controller)]
        controller,
        move |_| controller.toggle_play_pause()
    ));
    controller.state().connect_playing_notify(clone!(
        #[weak]
        play,
        move |state| {
            let icon = if state.playing() {
                "media-playback-pause-symbolic"
            } else {
                "media-playback-start-symbolic"
            };
            play.set_icon_name(icon);
        }
    ));

    let next = gtk::Button::from_icon_name("media-skip-forward-symbolic");
    next.set_tooltip_text(Some("Next"));
    next.connect_clicked(clone!(
        #[strong(rename_to = controller)]
        controller,
        move |_| controller.next()
    ));

    // Seek scale in nanoseconds, following PlayerState. Position updates
    // land ~4x/second, so a seek is briefly overwritten and then corrected;
    // good enough until the Phase 2 polish pass.
    let seek = gtk::Scale::with_range(gtk::Orientation::Horizontal, 0.0, 1.0, 1.0);
    seek.set_hexpand(true);
    controller.state().connect_duration_notify(clone!(
        #[weak]
        seek,
        move |state| {
            let duration = state.duration().max(1) as f64;
            seek.set_range(0.0, duration);
        }
    ));
    controller.state().connect_position_notify(clone!(
        #[weak]
        seek,
        move |state| {
            seek.set_value(state.position() as f64);
        }
    ));
    seek.connect_change_value(clone!(
        #[strong(rename_to = controller)]
        controller,
        move |_, _, value| {
            controller.seek(value.max(0.0) as u64);
            gtk::glib::Propagation::Proceed
        }
    ));

    let buttons = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(6)
        .halign(gtk::Align::Center)
        .build();
    buttons.append(&previous);
    buttons.append(&play);
    buttons.append(&next);

    let labels = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .build();
    labels.append(&title);
    labels.append(&artist);

    let bar = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(6)
        .margin_top(6)
        .margin_bottom(6)
        .margin_start(12)
        .margin_end(12)
        .build();
    bar.append(&labels);
    bar.append(&seek);
    bar.append(&buttons);

    bar
}
