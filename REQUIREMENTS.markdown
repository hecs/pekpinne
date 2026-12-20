# Pekpinne requirements

The status of the project: what is built, what is planned and what is
undecided. The rules for working here are in [AGENTS.md](AGENTS.md) and are
not repeated.

## Background

People often need to point at something while sharing the screen in
Signal, Google Meet, Slack huddles, Microsoft Teams or Discord. Some of these
have drawing tools and some do not. Pekpinne draws on the desktop itself, so
it works the same in all of them.

## Done

Built, and tried briefly on COSMIC. Not every feature is tested after every
change, so user-facing text must not promise that things are tested. Items
marked *(unconfirmed)* have not been seen working at all.

- **Overlay.** Transparent full-screen overlay on every monitor. Pass-through
  mode lets the mouse reach the applications underneath while the drawings
  stay. A thin frame shows when the overlay is catching the mouse.
- **Toolbox.** One toolbox for all monitors, dragged by its grip, also to
  another monitor. Two columns of SVG icons with tooltips that show the
  shortcut key.
- **Monitor hot-plug.** A new monitor gets an overlay, and the toolbox moves
  off a monitor that disappears. *(unconfirmed)*
- **Tools.** Arrow, ellipse, pen and text. Rectangle and highlighter
  *(unconfirmed)*. Select tool to move any figure and reshape arrows,
  ellipses and rectangles; a new arrow or shape is selected at once.
- **Editing.** Delete removes the selected figure, Clear removes everything
  on all monitors. Undo and redo per monitor *(unconfirmed)*.
- **Fading ink.** New figures disappear after a few seconds when switched on.
  *(unconfirmed)*
- **Text.** Click to place, type, Enter to finish; Swedish characters work.
  Double-click to edit again, caret keys, Ctrl+A and Ctrl+C/X/V
  *(unconfirmed)*. Single line, no partial selection: this limit is
  intentional.
- **Panels.** Help panel with the shortcuts (`?`). Settings panel with line
  width, text size, fading time and six palette colours from a 40-colour
  grid. Light and dark theme following the desktop.
- **Config.** Saved in `~/.config/pekpinne/config.toml`, where any `#rrggbb`
  colour and a font can be set by hand. Numbers are limited to a usable
  range, and a file with an error is copied to `config.toml.broken` before
  the defaults replace it.
- **Keyboard.** One key per tool and colour. Keys reach the overlay only
  after it has been clicked once; this is a known limit (see Maybe).
- **Command line.** `pekpinne toggle`, `draw`, `pass`, `clear` and `quit`
  control the running instance; starting `pekpinne` again switches to
  drawing. Binding `pekpinne toggle` in the desktop's keyboard settings is
  how the global shortcut works today.
- **Project.** README, CONTRIBUTING (with the release procedure), bug report
  template, GPL-3.0 licence, desktop entry, app icon and logo. GitHub Actions
  for CI and for release tarballs (x86_64 and aarch64) on a `v*` tag.
- **Published.** The repository is `github.com/hecs/pekpinne`. The home
  page is served from the `main` branch, `/docs` folder, at
  `hecs.github.io/pekpinne`. `main` is protected against force pushes and
  deletion by a ruleset. `v0.1.0` is released, and the README installs from
  the release download.
- **Logo.** A neon design in a synthwave-90s-meets-corporate style.
- **Home page.** `docs/index.html`, with an animated mock-up of a shared
  screen in place of a demo recording.

## Planned

In rough priority order.

1. **Check the unconfirmed items above.**
2. **CI and release badges** in the README.
3. **`pekpinne install` command** (see Maybe), if wanted: it
   would shorten the install steps in the README to one line.
4. **Shortcut presets.** A choice between a few sets: one inspired by
   Photoshop/Illustrator, and one that conflicts as little as possible with
   KDE Plasma and COSMIC. A conflict with a rarely used desktop shortcut is
   acceptable. Today there is one fixed set.
5. **Register the global shortcut automatically on KDE** through the
   GlobalShortcuts desktop portal (`ashpd` crate). COSMIC has no such portal
   and keeps using the bound command.
6. **Import the system accent colour** into the palette. Same portal crate as
   item 5, so do them together. A full theme palette is only readable on
   COSMIC and was judged too complicated.
7. **Tray icon**, after which the Quit button can leave the toolbox.
8. **Demo recording** at the top of the README and on the home page. It
   has to be recorded by hand.
9. **AppStream metainfo file.** Needs the GitHub address for its ID.
10. **Test on KDE Plasma** and update the table in the README. Cinnamon 6.8
    is listed there as "should work" on third-party reports only.
11. **Convert the logo lettering to outlines** once a font is chosen, so it
    looks the same on every machine.

## Maybe

- **`pekpinne install` command**: copies the binary to `~/.local/bin` and
  writes the desktop entry and icon, so installing a download is one step.
  Plain `std`, no crate needed.
- **Publish to Flathub.** Depends on the metainfo file, and on whether the
  overlay and the `toggle` command work from inside the sandbox.
- **Fedora COPR and the AUR.** If users ask for it.
- **An arrow that follows the window it points at.** Only feasible on COSMIC,
  through its `zcosmic_toplevel_info_v1` protocol. It would follow the window
  frame, not scrolling content. Skip it if complicated.
- **More text editing** (partial selection, click to place the caret, several
  lines). Only if the simple version proves too limiting in real use.
- **Figures that span two monitors.** Each monitor has its own canvas today.
- **Keyboard focus as soon as drawing starts**, without a first click. Needs
  GPUI to change the overlay's keyboard mode at runtime, which 0.3.0 cannot.

## Not supported

- **GNOME.** It lacks the layer-shell protocol.
- **macOS and Windows.** The overlay and pass-through are Wayland-only in
  GPUI 0.3.0, so each would need its own window code, and a macOS download
  would need paid Apple signing. Judged too big a change.
