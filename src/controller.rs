//! Playback orchestration.
//!
//! [`PlayerController`] sits between the queue and the player: it decides
//! *what* plays (current index, advancing on end-of-stream) while the player
//! decides *how*. UI widgets call controller methods and observe
//! [`PlayerState`] / the song-changed callback; they never touch GStreamer.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::player::{Player, PlayerState};
use crate::queue::{Queue, Song};

type SongChangedHandler = Box<dyn Fn(Option<&Song>)>;

pub struct PlayerController {
    player: Player,
    queue: Rc<Queue>,
    current: Cell<Option<u32>>,
    song_changed: RefCell<Vec<SongChangedHandler>>,
}

impl PlayerController {
    pub fn new(queue: Rc<Queue>) -> Rc<Self> {
        let controller = Rc::new(Self {
            player: Player::new(),
            queue,
            current: Cell::new(None),
            song_changed: RefCell::new(Vec::new()),
        });

        // Advance the queue when the current track ends.
        let weak = Rc::downgrade(&controller);
        controller.player.state().connect_end_of_stream(move |_| {
            if let Some(controller) = weak.upgrade() {
                controller.next();
            }
        });

        controller
    }

    /// Observable playback state (playing / position / duration).
    pub fn state(&self) -> &PlayerState {
        self.player.state()
    }

    /// Run `handler` whenever the current song changes; `None` means playback
    /// stopped past the end of the queue.
    pub fn connect_song_changed(&self, handler: impl Fn(Option<&Song>) + 'static) {
        self.song_changed.borrow_mut().push(Box::new(handler));
    }

    fn notify_song_changed(&self, song: Option<&Song>) {
        for handler in self.song_changed.borrow().iter() {
            handler(song);
        }
    }

    /// Start playing the queue entry at `index`; out-of-range is a no-op.
    pub fn play_index(&self, index: u32) {
        let Some(song) = self.queue.song_at(index) else {
            return;
        };
        self.current.set(Some(index));
        self.player.set_uri(&song.uri());
        self.player.play();
        self.notify_song_changed(Some(&song));
    }

    /// Pause when playing; resume when paused; start the queue from the top
    /// when nothing was played yet.
    pub fn toggle_play_pause(&self) {
        if self.state().playing() {
            self.player.pause();
        } else if self.current.get().is_some() {
            self.player.play();
        } else {
            self.play_index(0);
        }
    }

    /// Skip to the next queue entry; stops at the end of the queue.
    pub fn next(&self) {
        let Some(index) = self.current.get() else {
            return;
        };
        if index + 1 < self.queue.len() {
            self.play_index(index + 1);
        } else {
            self.player.stop();
            self.current.set(None);
            self.notify_song_changed(None);
        }
    }

    /// Skip to the previous queue entry; restarts the first one.
    pub fn previous(&self) {
        let Some(index) = self.current.get() else {
            return;
        };
        if index > 0 {
            self.play_index(index - 1);
        } else {
            self.play_index(0);
        }
    }

    /// Seek within the current track, in nanoseconds.
    pub fn seek(&self, position: u64) {
        self.player.seek(position);
    }
}
