//! Playback engine.
//!
//! [`Player`] owns the GStreamer [`gst_play::Play`] object (playbin3-based)
//! and forwards its bus messages to an observable [`PlayerState`]. Nothing in
//! this module depends on GTK widgets; the UI consumes `PlayerState` only.

// TODO: remove once the Phase 1 UI task wires the player into the window.
#![allow(dead_code)]

mod state;

pub use state::PlayerState;

use gtk::glib::{self, clone};

/// Thin wrapper around GStreamer's high-level playback API.
pub struct Player {
    play: gst_play::Play,
    state: PlayerState,
    // Keeps the message-bus watch alive for the lifetime of the player.
    _bus_watch: gst::bus::BusWatchGuard,
}

impl Player {
    /// Create the player. Initializes GStreamer on first use.
    ///
    /// Must be called from the main thread with a running main loop, since
    /// bus messages are dispatched through the default main context.
    pub fn new() -> Self {
        gst::init().expect("failed to initialize GStreamer");

        let play = gst_play::Play::new(None::<gst_play::PlayVideoRenderer>);
        let state = PlayerState::new();

        let bus_watch = play
            .message_bus()
            .add_watch_local(clone!(
                #[weak]
                state,
                #[upgrade_or]
                glib::ControlFlow::Break,
                move |_, message| {
                    if let Ok(play_message) = gst_play::PlayMessage::parse(message) {
                        Self::on_message(&state, play_message);
                    }
                    glib::ControlFlow::Continue
                }
            ))
            .expect("failed to watch the player message bus");

        Self {
            play,
            state,
            _bus_watch: bus_watch,
        }
    }

    /// The observable state UI consumers bind to.
    pub fn state(&self) -> &PlayerState {
        &self.state
    }

    /// Load a new URI. Playback does not start until [`Player::play`].
    pub fn set_uri(&self, uri: &str) {
        self.play.set_uri(Some(uri));
    }

    /// Start or resume playback of the current URI.
    pub fn play(&self) {
        self.play.play();
    }

    /// Pause playback, keeping the current position.
    pub fn pause(&self) {
        self.play.pause();
    }

    /// Stop playback and release the current stream.
    pub fn stop(&self) {
        self.play.stop();
    }

    /// Seek to `position`, in nanoseconds from the start of the stream.
    pub fn seek(&self, position: u64) {
        self.play.seek(gst::ClockTime::from_nseconds(position));
    }

    /// Forward a parsed bus message into the observable state.
    // End-of-stream and error messages are handled by follow-up tasks.
    fn on_message(state: &PlayerState, message: gst_play::PlayMessage) {
        use gst_play::PlayMessage;

        match message {
            PlayMessage::StateChanged(changed) => {
                state.set_playing(changed.state() == gst_play::PlayState::Playing);
            }
            PlayMessage::PositionUpdated(updated) => {
                state.set_position(updated.position().map_or(0, gst::ClockTime::nseconds));
            }
            PlayMessage::DurationChanged(changed) => {
                state.set_duration(changed.duration().map_or(0, gst::ClockTime::nseconds));
            }
            PlayMessage::EndOfStream(_) => {
                state.emit_end_of_stream();
            }
            PlayMessage::Error(error) => {
                // GstPlay already stops playback; a StateChanged(Stopped)
                // message follows and resets `playing`.
                let error = error.error();
                glib::g_warning!("konayuki", "playback error: {error}");
                state.emit_error(&error.to_string());
            }
            PlayMessage::Warning(warning) => {
                let warning = warning.error();
                glib::g_warning!("konayuki", "playback warning: {warning}");
            }
            _ => {}
        }
    }
}

impl Default for Player {
    fn default() -> Self {
        Self::new()
    }
}
