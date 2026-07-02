use std::rc::Rc;

use gtk::glib::{self, clone};
use gtk::prelude::*;

use crate::controller::PlayerController;

/// Bottom bar: cover art, current-song labels, transport buttons, and the
/// seek scale.
pub fn player_bar(controller: &Rc<PlayerController>) -> gtk::Box {
    let cover = gtk::Image::builder()
        .icon_name("audio-x-generic-symbolic")
        .pixel_size(48)
        .build();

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
        #[weak]
        cover,
        move |song| match song {
            Some(song) => {
                title.set_text(&song.title());
                artist.set_text(&song.artist());
                set_cover_art(&cover, song);
            }
            None => {
                title.set_text("Not playing");
                artist.set_text("");
                cover.set_icon_name(Some("audio-x-generic-symbolic"));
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

    // Seek scale in nanoseconds, following PlayerState except while the user
    // drags the slider.
    let seek = gtk::Scale::with_range(gtk::Orientation::Horizontal, 0.0, 1.0, 1.0);
    seek.set_hexpand(true);

    let dragging = Rc::new(std::cell::Cell::new(false));
    // Observe drags without claiming them, so the scale keeps working.
    let drag_watch = gtk::GestureDrag::new();
    drag_watch.set_propagation_phase(gtk::PropagationPhase::Capture);
    drag_watch.connect_drag_begin(clone!(
        #[strong]
        dragging,
        move |_, _, _| dragging.set(true)
    ));
    drag_watch.connect_drag_end(clone!(
        #[strong]
        dragging,
        move |_, _, _| dragging.set(false)
    ));
    seek.add_controller(drag_watch);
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
        #[strong]
        dragging,
        move |state| {
            if !dragging.get() {
                seek.set_value(state.position() as f64);
            }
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
        .valign(gtk::Align::Center)
        .build();
    labels.append(&title);
    labels.append(&artist);

    let now_playing = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(12)
        .build();
    now_playing.append(&cover);
    now_playing.append(&labels);

    let bar = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(6)
        .margin_top(6)
        .margin_bottom(6)
        .margin_start(12)
        .margin_end(12)
        .build();
    bar.append(&now_playing);
    bar.append(&seek);
    bar.append(&buttons);

    bar
}

/// Show the song's embedded cover art, falling back to the generic icon when
/// it is missing or does not decode.
fn set_cover_art(image: &gtk::Image, song: &crate::queue::Song) {
    let texture = song
        .cover_art()
        .and_then(|bytes| match gtk::gdk::Texture::from_bytes(&bytes) {
            Ok(texture) => Some(texture),
            Err(error) => {
                glib::g_warning!(
                    "konayuki",
                    "cover art for {} not usable: {error}",
                    song.title()
                );
                None
            }
        });

    match texture {
        Some(texture) => image.set_paintable(Some(&texture)),
        None => image.set_icon_name(Some("audio-x-generic-symbolic")),
    }
}
