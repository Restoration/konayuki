use gtk::glib;

mod imp {
    use std::cell::Cell;

    use gtk::glib::{self, prelude::*, subclass::prelude::*, Properties};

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
    impl ObjectImpl for PlayerState {}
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
}

impl Default for PlayerState {
    fn default() -> Self {
        Self::new()
    }
}
