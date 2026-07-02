//! Play queue.
//!
//! [`Queue`] is a thin façade over a [`gio::ListStore`] of [`Song`]s, so the
//! same model can back the UI's `ListView` directly.

// TODO: remove once the Phase 1 UI task wires the queue into the window.
#![allow(dead_code)]

mod song;

pub use song::Song;

use std::path::Path;

use gtk::gio;
use gtk::glib;
use gtk::prelude::*;

/// File extensions considered audio when scanning folders. Matches the
/// formats covered by the GStreamer good/bad plugin sets we ship with.
const AUDIO_EXTENSIONS: &[&str] = &["aac", "flac", "m4a", "mp3", "oga", "ogg", "opus", "wav"];

/// FIFO queue of songs backing both playback order and the queue list UI.
pub struct Queue {
    store: gio::ListStore,
}

impl Queue {
    pub fn new() -> Self {
        Self {
            store: gio::ListStore::new::<Song>(),
        }
    }

    /// The underlying list model, for binding to a `ListView`.
    pub fn model(&self) -> &gio::ListStore {
        &self.store
    }

    pub fn append(&self, song: &Song) {
        self.store.append(song);
    }

    pub fn len(&self) -> u32 {
        self.store.n_items()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn song_at(&self, index: u32) -> Option<Song> {
        self.store.item(index).and_downcast::<Song>()
    }

    pub fn clear(&self) {
        self.store.remove_all();
    }

    /// Read one file's metadata and append it. Unreadable files are logged
    /// and skipped so one broken file never aborts a batch.
    pub fn add_file(&self, path: &Path) {
        match Song::from_file(path) {
            Ok(song) => self.append(&song),
            Err(error) => {
                glib::g_warning!("konayuki", "skipping {}: {error}", path.display());
            }
        }
    }

    /// Recursively append every audio file under `path`, in name order.
    pub fn add_folder(&self, path: &Path) {
        for file in collect_audio_files(path) {
            self.add_file(&file);
        }
    }

    /// Re-enqueue the songs saved in the settings' `queue` key. Files that
    /// disappeared since last run are logged and skipped by `add_file`.
    pub fn restore_from(&self, settings: &gio::Settings) {
        for uri in settings.strv("queue") {
            if let Some(path) = gio::File::for_uri(&uri).path() {
                self.add_file(&path);
            }
        }
    }

    /// Save the queue's URIs into the settings' `queue` key on every change.
    /// Call after [`Self::restore_from`] so restoring doesn't rewrite the key
    /// mid-flight.
    pub fn persist_to(&self, settings: &gio::Settings) {
        let settings = settings.clone();
        self.store.connect_items_changed(move |store, _, _, _| {
            let uris: Vec<String> = (0..store.n_items())
                .filter_map(|index| store.item(index).and_downcast::<Song>())
                .map(|song| song.uri())
                .collect();
            if let Err(error) = settings.set_strv("queue", uris) {
                glib::g_warning!("konayuki", "could not save the queue: {error}");
            }
        });
    }
}

/// Walk `path` recursively and return audio files sorted by path, so album
/// folders enqueue in a stable, expected order.
fn collect_audio_files(path: &Path) -> Vec<std::path::PathBuf> {
    let mut files = Vec::new();
    let entries = match std::fs::read_dir(path) {
        Ok(entries) => entries,
        Err(error) => {
            glib::g_warning!("konayuki", "cannot read {}: {error}", path.display());
            return files;
        }
    };

    for entry in entries.flatten() {
        let entry_path = entry.path();
        if entry_path.is_dir() {
            files.extend(collect_audio_files(&entry_path));
        } else if entry_path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| AUDIO_EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
        {
            files.push(entry_path);
        }
    }

    files.sort();
    files
}

impl Default for Queue {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use lofty::config::WriteOptions;
    use lofty::tag::{Accessor, Tag, TagExt, TagType};

    use super::*;

    /// Smallest valid PCM WAV: 44-byte header plus 8 bytes of silence.
    fn minimal_wav() -> Vec<u8> {
        let mut v = Vec::new();
        v.extend_from_slice(b"RIFF");
        v.extend_from_slice(&44u32.to_le_bytes());
        v.extend_from_slice(b"WAVE");
        v.extend_from_slice(b"fmt ");
        v.extend_from_slice(&16u32.to_le_bytes());
        v.extend_from_slice(&1u16.to_le_bytes()); // PCM
        v.extend_from_slice(&1u16.to_le_bytes()); // mono
        v.extend_from_slice(&44100u32.to_le_bytes()); // sample rate
        v.extend_from_slice(&(44100u32 * 2).to_le_bytes()); // byte rate
        v.extend_from_slice(&2u16.to_le_bytes()); // block align
        v.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
        v.extend_from_slice(b"data");
        v.extend_from_slice(&8u32.to_le_bytes());
        v.extend_from_slice(&[0u8; 8]);
        v
    }

    fn scratch_file(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("konayuki-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir.join(name)
    }

    #[test]
    fn song_reads_tags_from_a_wav_file() {
        let path = scratch_file("tagged.wav");
        std::fs::write(&path, minimal_wav()).unwrap();

        let mut tag = Tag::new(TagType::Id3v2);
        tag.set_title("Powder Snow".to_string());
        tag.set_artist("Test Artist".to_string());
        tag.set_album("Test Album".to_string());
        tag.save_to_path(&path, WriteOptions::default()).unwrap();

        let song = Song::from_file(&path).unwrap();
        assert_eq!(song.title(), "Powder Snow");
        assert_eq!(song.artist(), "Test Artist");
        assert_eq!(song.album(), "Test Album");
        assert!(song.uri().starts_with("file://"));
        assert!(song.cover_art().is_none());

        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn song_title_falls_back_to_file_stem() {
        let path = scratch_file("untitled-track.wav");
        std::fs::write(&path, minimal_wav()).unwrap();

        let song = Song::from_file(&path).unwrap();
        assert_eq!(song.title(), "untitled-track");
        assert_eq!(song.artist(), "");

        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn queue_appends_and_reads_back_in_order() {
        let path = scratch_file("queued.wav");
        std::fs::write(&path, minimal_wav()).unwrap();

        let queue = Queue::new();
        assert!(queue.is_empty());

        queue.append(&Song::from_file(&path).unwrap());
        queue.append(&Song::from_file(&path).unwrap());
        assert_eq!(queue.len(), 2);
        assert_eq!(queue.song_at(0).unwrap().title(), "queued");
        assert!(queue.song_at(2).is_none());

        queue.clear();
        assert!(queue.is_empty());

        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn add_folder_enqueues_audio_files_recursively_in_order() {
        let root = scratch_file("folder-scan");
        let sub = root.join("album");
        std::fs::create_dir_all(&sub).unwrap();
        std::fs::write(root.join("b-side.wav"), minimal_wav()).unwrap();
        std::fs::write(sub.join("a-side.WAV"), minimal_wav()).unwrap();
        std::fs::write(root.join("cover.txt"), b"not audio").unwrap();

        let queue = Queue::new();
        queue.add_folder(&root);

        assert_eq!(queue.len(), 2);
        // album/a-side sorts before b-side (full-path order).
        assert_eq!(queue.song_at(0).unwrap().title(), "a-side");
        assert_eq!(queue.song_at(1).unwrap().title(), "b-side");

        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn queue_persists_and_restores_through_gsettings() {
        let path = scratch_file("persisted.wav");
        std::fs::write(&path, minimal_wav()).unwrap();

        // Needs GSETTINGS_SCHEMA_DIR from the devShell hook.
        let settings = gio::Settings::new(crate::APP_ID);

        let queue = Queue::new();
        queue.persist_to(&settings);
        queue.add_file(&path);
        let saved = settings.strv("queue");
        assert_eq!(saved.len(), 1);
        assert!(saved[0].starts_with("file://"));

        let restored = Queue::new();
        restored.restore_from(&settings);
        assert_eq!(restored.len(), 1);
        assert_eq!(restored.song_at(0).unwrap().title(), "persisted");

        settings.set_strv("queue", Vec::<String>::new()).unwrap();
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn add_file_skips_unreadable_input_without_panicking() {
        let path = scratch_file("not-audio.mp3");
        std::fs::write(&path, b"garbage").unwrap();

        let queue = Queue::new();
        queue.add_file(&path);
        assert!(queue.is_empty());

        std::fs::remove_file(&path).unwrap();
    }
}
