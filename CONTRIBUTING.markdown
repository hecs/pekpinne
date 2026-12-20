# Contributing to Pekpinne

Thanks for helping. Small, focused pull requests are easiest to review.

## Before you start

- For anything larger than a bug fix, open an issue first so we can agree on
  the approach.
- Check [REQUIREMENTS.markdown](REQUIREMENTS.markdown): it lists what is
  planned, what is undecided, and a few things that were deliberately left
  out.

## Ground rules

- Rust only. No other languages in the project.
- Wayland only. X11 patches will not be merged.
- Prefer an existing pure-Rust crate to new hand-written code.
- Logic that can be tested without a window belongs outside `src/overlay/`
  and gets unit tests.

## Checks

Run these before opening a pull request; CI runs the same:

    cargo fmt --check
    cargo clippy --all-targets -- -D warnings
    cargo test

Then start the app with `cargo run` and try your change by hand. Say in
the pull request which desktop you tested on.

## Reporting bugs

Include your distribution, desktop and version (for example "Fedora 45,
COSMIC 1.12"), the number of monitors and their scaling, and what you did.

## Releases

Versions follow [semantic versioning](https://semver.org). To release: set
the version in `Cargo.toml`, commit, tag it `vX.Y.Z` and push the tag. GitHub
Actions builds the binaries and publishes a release whose notes are generated
from the commit and pull request titles, so write those for users to read.

## License

By contributing you agree that your work is licensed under the GNU General
Public License, version 3 or later (GPL-3.0-or-later).
