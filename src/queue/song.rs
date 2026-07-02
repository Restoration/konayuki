use std::path::Path;

use gtk::glib::{self, subclass::prelude::*};
use gtk::prelude::FileExt;
use lofty::file::TaggedFileExt;
use lofty::tag::Accessor;

mod imp {
    use std::cell::RefCell;

    use gtk::glib::{self, prelude::*, subclass::prelude::*, Properties};

    #[derive(Default, Properties)]
    #[properties(wrapper_type = super::Song)]
    pub struct Song {
        /// Track title; falls back to the file stem for untagged files.
        #[property(get, set)]
        pub title: RefCell<String>,
        /// Artist name; empty when unknown.
        #[property(get, set)]
        pub artist: RefCell<String>,
        /// Album name; empty when unknown.
        #[property(get, set)]
        pub album: RefCell<String>,
        /// Playback URI, ready to hand to the player.
        #[property(get, set)]
        pub uri: RefCell<String>,
        // Raw embedded picture data; the UI decodes it into a texture.
        // Not a GObject property: glib::Bytes is cheap to clone but has no
        // natural property representation we need yet.
        pub cover_art: RefCell<Option<glib::Bytes>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Song {
        const NAME: &'static str = "KonayukiSong";
        type Type = super::Song;
    }

    #[glib::derived_properties]
    impl ObjectImpl for Song {}
}

glib::wrapper! {
    /// One queued track and its display metadata.
    pub struct Song(ObjectSubclass<imp::Song>);
}

impl Song {
    /// Read metadata from an audio file on disk.
    ///
    /// Returns an error for unreadable or unrecognized files. Missing tags
    /// are not an error: the title falls back to the file name and the other
    /// fields stay empty.
    pub fn from_file(path: &Path) -> Result<Self, lofty::error::LoftyError> {
        let tagged = lofty::read_from_path(path)?;
        let tag = tagged.primary_tag().or_else(|| tagged.first_tag());

        let title = tag
            .and_then(|t| t.title())
            .map(|t| t.into_owned())
            .unwrap_or_else(|| {
                path.file_stem()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_default()
            });
        let artist = tag
            .and_then(|t| t.artist())
            .map(|a| a.into_owned())
            .unwrap_or_default();
        let album = tag
            .and_then(|t| t.album())
            .map(|a| a.into_owned())
            .unwrap_or_default();
        let cover_art = tag
            .and_then(|t| t.pictures().first())
            .map(|p| glib::Bytes::from(p.data()));
        let uri = gtk::gio::File::for_path(path).uri().to_string();

        let song: Self = glib::Object::builder()
            .property("title", title)
            .property("artist", artist)
            .property("album", album)
            .property("uri", uri)
            .build();
        song.imp().cover_art.replace(cover_art);

        Ok(song)
    }

    /// Raw embedded cover art, if the file has one.
    pub fn cover_art(&self) -> Option<glib::Bytes> {
        self.imp().cover_art.borrow().clone()
    }
}
