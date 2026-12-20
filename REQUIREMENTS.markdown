# Pekpinne requirements

The status of the project: what is unconfirmed, what is planned and what
is undecided. The rules for working here are in [AGENTS.md](AGENTS.md) and are
not repeated.

## Background

People often need to point at something while sharing the screen in
Signal, Google Meet, Slack huddles, Microsoft Teams or Discord. Some of these
have drawing tools and some do not. Pekpinne draws on the desktop itself, so
it works the same in all of them.

## Unconfirmed

What is built is in the code, the README and the home page, and is not
listed here. These have been built but never seen working. Remove an item
when the maintainer confirms it. User-facing text must not promise that
things are tested.

- Monitor hot-plug: a new monitor gets an overlay, and the toolbox moves off
  a monitor that disappears.
- Rectangle and highlighter tools.
- Undo and redo.
- Fading ink.
- Text tool: caret keys, Ctrl+A and Ctrl+C/X/V.
- `C` for Clear and Ctrl+Q for Quit.
- Home page: the scroll effects and the pinned tour, in a real browser.

## Planned

In rough priority order.

1. **CI and release badges** in the README.
2. **Shortcut presets.** A choice between a few sets: one inspired by
   Photoshop/Illustrator, and one that conflicts as little as possible with
   KDE Plasma and COSMIC. Today there is one fixed set.
3. **Import the system accent colour** into the palette, through the desktop
   portal (`ashpd` crate).
4. **Tray icon**, after which the Quit button can leave the toolbox.
5. **Demo recording** at the top of the README. It has to be recorded by
   hand. The home page has screenshots.
6. **AppStream metainfo file.**
7. **Test on KDE Plasma** and update the table in the README. Cinnamon 6.8
   is listed there as "should work" on third-party reports only.
8. **Convert the logo lettering to outlines** once a font is chosen.

## Maybe

- **Publish to Flathub.** Depends on the metainfo file, and on whether the
  overlay and the `toggle` command work from inside the sandbox.
- **Fedora COPR and the AUR.** If users ask for it.
- **More text editing.** Only if the simple version proves too limiting.
- **Figures that span two monitors.** Each monitor has its own canvas today.
- **Keyboard focus as soon as drawing starts**, without a first click. Needs
  GPUI to change the overlay's keyboard mode at runtime, which 0.3.0 cannot.

## Not supported

- **GNOME.** It lacks the layer-shell protocol.
- **macOS and Windows.** The overlay and pass-through are Wayland-only in
  GPUI 0.3.0, so each would need its own window code, and a macOS download
  would need paid Apple signing. Judged too big a change.
