# Konayuki ❄️

A small and simple music player for GNOME, inspired by [Amberol](https://apps.gnome.org/Amberol/).

Konayuki (粉雪, "powder snow") does one thing: it plays music.
No library management, no collection scanning — just drop your files in the queue and listen.

## Features (planned for v0.1)

- Open files or folders and play them in order
- Play / pause / skip / seek
- Metadata and cover art display
- Remembers window state and volume

Playback is handled by GStreamer: anything covered by the
`good`/`bad` plugin sets works out of the box (MP3, FLAC, Ogg/Opus, AAC, WAV, ...).

## Building

With Nix (recommended):

```console
$ nix build
$ ./result/bin/konayuki
```

Development shell:

```console
$ nix develop
$ cargo run
```

## Keyboard shortcuts

| Shortcut | Action |
|---|---|
| <kbd>Space</kbd> | Play / pause |
| <kbd>Ctrl</kbd>+<kbd>→</kbd> | Next song |
| <kbd>Ctrl</kbd>+<kbd>←</kbd> | Previous song |
| <kbd>Ctrl</kbd>+<kbd>O</kbd> | Open files |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>O</kbd> | Open folder |

## Status

Early development. Not ready for daily use yet.

## Acknowledgements

Konayuki is heavily inspired by [Amberol](https://apps.gnome.org/Amberol/),
Emmanuele Bassi's wonderful "plays music, and nothing else" app for GNOME —
from the queue-only design down to the cover-art-tinted background. If you
want a mature, polished player today, use Amberol.

## License

GPL-3.0-or-later
