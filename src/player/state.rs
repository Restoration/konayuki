use gtk::glib::{self, prelude::*};

mod imp {
    use std::cell::Cell;
    use std::sync::OnceLock;

    use gtk::glib::{self, prelude::*, subclass::prelude::*, subclass::Signal, Properties};

    #[derive(Default, Properties)]
    #[properties(wrapper_type = super::PlayerState)]
    pub struct PlayerState {
        /// Whether playback is currently running.
        #[property(get, set)]
        pub playing: Cell<bool>,
        /// Playback position in nanoseconds.
        #[property(get, set)]
        pub position: Cell<u64>,
        /// Duration of the current stream in nanoseconds (0 while unknown).
        #[property(get, set)]
        pub duration: Cell<u64>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for PlayerState {
        const NAME: &'static str = "KonayukiPlayerState";
        type Type = super::PlayerState;
    }

    #[glib::derived_properties]
    impl ObjectImpl for PlayerState {
        fn signals() -> &'static [Signal] {
            static SIGNALS: OnceLock<Vec<Signal>> = OnceLock::new();
            SIGNALS.get_or_init(|| {
                vec![
                    // The current track finished playing; consumers advance
                    // the queue in response.
                    Signal::builder("end-of-stream").build(),
                    // Playback failed (broken file, unsupported format, ...).
                    // Carries a human-readable message for the UI to show.
                    Signal::builder("error")
                        .param_types([str::static_type()])
                        .build(),
                ]
            })
        }
    }
}

glib::wrapper! {
    /// Observable playback state.
    ///
    /// The mediator between the GStreamer side and everything else: `Player`
    /// writes to these properties from bus messages, and UI widgets (later
    /// also MPRIS) bind to them or connect to `notify::*` signals. Neither
    /// side ever holds a reference to the other.
    pub struct PlayerState(ObjectSubclass<imp::PlayerState>);
}

impl PlayerState {
    pub fn new() -> Self {
        glib::Object::new()
    }

    /// Emit `end-of-stream`. Called by the player side only.
    pub(crate) fn emit_end_of_stream(&self) {
        self.emit_by_name::<()>("end-of-stream", &[]);
    }

    /// Run `handler` when the current track finishes playing.
    pub fn connect_end_of_stream<F: Fn(&Self) + 'static>(
        &self,
        handler: F,
    ) -> glib::SignalHandlerId {
        self.connect_local("end-of-stream", false, move |values| {
            let state = values[0]
                .get::<PlayerState>()
                .expect("end-of-stream emitted with a non-PlayerState source");
            handler(&state);
            None
        })
    }

    /// Emit `error` with a human-readable message. Called by the player side.
    pub(crate) fn emit_error(&self, message: &str) {
        self.emit_by_name::<()>("error", &[&message]);
    }

    /// Run `handler` when playback fails; the argument is a displayable
    /// error message.
    pub fn connect_error<F: Fn(&Self, &str) + 'static>(&self, handler: F) -> glib::SignalHandlerId {
        self.connect_local("error", false, move |values| {
            let state = values[0]
                .get::<PlayerState>()
                .expect("error emitted with a non-PlayerState source");
            let message = values[1]
                .get::<&str>()
                .expect("error emitted without a message argument");
            handler(&state, message);
            None
        })
    }
}

impl Default for PlayerState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use super::*;

    #[test]
    fn end_of_stream_signal_reaches_handler() {
        let state = PlayerState::new();
        let received = Rc::new(Cell::new(0));

        let counter = received.clone();
        state.connect_end_of_stream(move |_| counter.set(counter.get() + 1));

        state.emit_end_of_stream();
        assert_eq!(received.get(), 1);
    }

    #[test]
    fn error_signal_carries_the_message() {
        let state = PlayerState::new();
        let received = Rc::new(std::cell::RefCell::new(String::new()));

        let sink = received.clone();
        state.connect_error(move |_, message| sink.borrow_mut().push_str(message));

        state.emit_error("could not decode stream");
        assert_eq!(received.borrow().as_str(), "could not decode stream");
    }
}
