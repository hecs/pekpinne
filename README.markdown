<p align="center"><img src="resources/logo.svg" alt="Pekpinne" width="640"></p>

# Pekpinne

*Pekpinne* is Swedish for a pointing stick, the kind a teacher taps on the
blackboard.

**Point at anything on your screen, in any call, with one tool.**

You are sharing your screen and saying "no, the button to the left, a bit
further down, the other one". Pekpinne ends that. Press a button, draw an
arrow, and everyone sees exactly what you mean. It draws on the desktop itself,
so it works the same in Signal, Google Meet, Slack huddles, Microsoft Teams,
Discord and anything else that can share a screen.

Free and open source, written in Rust, drawn on the GPU.

Home page: <https://hecs.github.io/pekpinne/>

## When it is really good

- **The call app has no drawing tools**, or hides them three menus deep.
- **Walking someone through a UI.** Arrow on the button, circle the field,
  keep working. The marks stay while you click and type underneath.
- **Code review and pair programming.** Circle the line, point at the call
  site, move on.
- **Switching between call apps all day.** One set of tools instead of five.

## Features

- Arrow, rectangle, ellipse, pen, highlighter and text.
- Everything stays editable: move, reshape, retype. Undo and redo.
- Fading ink: marks disappear by themselves after a few seconds.
- Pass-through: the mouse reaches your apps while the drawings stay.
- One key from anywhere to start and stop drawing.
- Multi-monitor, with one toolbox you can drag between screens.
- Your colours and sizes, saved. Follows light and dark theme.
- One native binary. No account, no network access, no telemetry.

## Install

Download the file for your computer from the
[latest release](https://github.com/hecs/pekpinne/releases/latest), unpack it
and copy `pekpinne` to a folder on your path:

    tar xzf pekpinne-*-linux.tar.gz
    cp pekpinne-*/pekpinne ~/.local/bin/

To get a launcher entry, copy `resources/pekpinne.desktop` from the unpacked
folder to `~/.local/share/applications/` and `resources/pekpinne.svg` to
`~/.local/share/icons/hicolor/scalable/apps/`.

To build it yourself instead, you need stable [Rust](https://rustup.rs) and
the Wayland and xkbcommon development packages. Then run
`cargo install --path .` in a copy of this repository.

## Use

1. Start `pekpinne` and draw. Hover a button to see what it does.
2. Press `Esc` to let the mouse through to your apps. The drawings stay.
3. Share your **whole screen** in the call. A shared single window does not
   include the drawings.

Press `?` for all keyboard shortcuts. They work after you have clicked on the
overlay once.

**Start drawing from anywhere:** add a custom shortcut in your desktop's
keyboard settings that runs `pekpinne toggle`. See `pekpinne --help` for the
other commands.

## Supported systems

Pekpinne is young, and a hobby project. Most of the code is written by AI,
directed and tried out by a human. Expect rough edges, and please report
what you find.

Linux on Wayland, latest desktop releases:

| System                 | Status                                         |
|------------------------|------------------------------------------------|
| COSMIC                 | Developed here, so this is where it works best.|
| KDE Plasma 6           | Should work. Not tried yet.                    |
| Cinnamon 6.8 or later  | Should work in the Wayland session. Not tried. |
| Sway, Hyprland, niri   | Should work. Not tried yet.                    |

Not supported:

- GNOME, because it lacks the Wayland overlay protocol (layer-shell) that
  Pekpinne draws with.
- macOS and Windows, because the overlay is built on that same Wayland
  protocol.

X11 is currently not planned, but may change in the future.

## Contribute

Bug reports, ideas and pull requests are welcome. See
[CONTRIBUTING.markdown](CONTRIBUTING.markdown) for how, and
[REQUIREMENTS.markdown](REQUIREMENTS.markdown) for what is done and planned.

## License

Pekpinne is free software: you can redistribute it and modify it under the
terms of the GNU General Public License, version 3 or (at your option) any
later version. It comes with no warranty. See [LICENSE](LICENSE).
