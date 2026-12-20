//! Icons compiled into the binary.

use std::borrow::Cow;

use gpui::{AssetSource, SharedString};

macro_rules! icons {
    ($($name:literal),* $(,)?) => {
        const ICONS: &[(&str, &[u8])] = &[
            $((
                concat!("icons/", $name, ".svg"),
                include_bytes!(concat!("../assets/icons/", $name, ".svg")),
            ),)*
        ];
    };
}

icons!(
    "select",
    "pen",
    "ellipse",
    "arrow",
    "rect",
    "highlighter",
    "undo",
    "redo",
    "fade",
    "text",
    "clear",
    "draw-mode",
    "passthrough",
    "settings",
    "help",
    "quit"
);

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> anyhow::Result<Option<Cow<'static, [u8]>>> {
        Ok(ICONS
            .iter()
            .find(|(name, _)| *name == path)
            .map(|(_, bytes)| Cow::Borrowed(*bytes)))
    }

    fn list(&self, path: &str) -> anyhow::Result<Vec<SharedString>> {
        Ok(ICONS
            .iter()
            .filter(|(name, _)| name.starts_with(path))
            .map(|(name, _)| SharedString::from(*name))
            .collect())
    }
}

#[cfg(test)]
mod tests {
    /// GitHub Pages serves only `docs/`, so the home page has its own copy.
    #[test]
    fn the_home_page_icon_is_the_app_icon() {
        assert_eq!(
            include_bytes!("../docs/pekpinne.svg")[..],
            include_bytes!("../resources/pekpinne.svg")[..]
        );
    }
}
