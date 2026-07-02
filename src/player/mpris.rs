//! MPRIS (org.mpris.MediaPlayer2) integration: media keys and desktop
//! playback controls.

use std::rc::Rc;

use gtk::glib;
use mpris_server::{Metadata, PlaybackStatus};

use crate::controller::PlayerController;
use crate::queue::Song;
use crate::APP_ID;

/// Register the MPRIS player on the session bus and keep it in sync with the
/// controller. When the bus is unavailable this logs a warning and the app
/// carries on without MPRIS.
pub fn setup(controller: &Rc<PlayerController>) {
    let controller = controller.clone();
    glib::spawn_future_local(async move {
        let player = match mpris_server::Player::builder(APP_ID)
            .identity("Konayuki")
            .desktop_entry(APP_ID)
            .can_play(true)
            .can_pause(true)
            .can_go_next(true)
            .can_go_previous(true)
            .build()
            .await
        {
            Ok(player) => Rc::new(player),
            Err(error) => {
                glib::g_warning!("konayuki", "MPRIS unavailable: {error}");
                return;
            }
        };

        // Remote commands → controller.
        player.connect_play_pause({
            let controller = controller.clone();
            move |_| controller.toggle_play_pause()
        });
        player.connect_play({
            let controller = controller.clone();
            move |_| {
                if !controller.state().playing() {
                    controller.toggle_play_pause();
                }
            }
        });
        player.connect_pause({
            let controller = controller.clone();
            move |_| {
                if controller.state().playing() {
                    controller.toggle_play_pause();
                }
            }
        });
        player.connect_next({
            let controller = controller.clone();
            move |_| controller.next()
        });
        player.connect_previous({
            let controller = controller.clone();
            move |_| controller.previous()
        });

        // Controller state → MPRIS properties.
        controller.state().connect_playing_notify({
            let player = player.clone();
            move |state| {
                let status = if state.playing() {
                    PlaybackStatus::Playing
                } else {
                    PlaybackStatus::Paused
                };
                let player = player.clone();
                glib::spawn_future_local(async move {
                    if let Err(error) = player.set_playback_status(status).await {
                        glib::g_warning!("konayuki", "MPRIS status update failed: {error}");
                    }
                });
            }
        });
        controller.connect_song_changed({
            let player = player.clone();
            move |song| {
                let metadata = song.map_or_else(Metadata::new, song_metadata);
                let player = player.clone();
                glib::spawn_future_local(async move {
                    if let Err(error) = player.set_metadata(metadata).await {
                        glib::g_warning!("konayuki", "MPRIS metadata update failed: {error}");
                    }
                });
            }
        });

        // Serve requests until the app (and with it this task) goes away.
        player.run().await;
    });
}

fn song_metadata(song: &Song) -> Metadata {
    let mut builder = Metadata::builder().title(song.title()).url(song.uri());
    if !song.artist().is_empty() {
        builder = builder.artist([song.artist()]);
    }
    if !song.album().is_empty() {
        builder = builder.album(song.album());
    }
    builder.build()
}
