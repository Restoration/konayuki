# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Playback of local audio files via GStreamer (MP3, FLAC, Ogg/Vorbis, Opus,
  AAC, WAV — anything the good/bad plugin sets decode)
- Queue-based playing: open files or a folder (scanned recursively), click a
  row to play, automatic advance at end of stream
- Open dialogs, drag & drop onto the window, and file-manager/CLI handoff as
  ways to enqueue
- Player bar with cover art, title/artist, previous/play-pause/next, and a
  seek bar
- Keyboard shortcuts: Space, Ctrl+Left/Right, Ctrl+O, Ctrl+Shift+O
- MPRIS (org.mpris.MediaPlayer2) integration for media keys and desktop
  playback controls
- Playback errors shown as toasts instead of crashing playback
- Persistence via GSettings: window state, volume, and queue contents
- App icon (snowflake) in scalable and symbolic variants
- Nix flake packaging with a development shell

[Unreleased]: https://github.com/Restoration/konayuki/commits
