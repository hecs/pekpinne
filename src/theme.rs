//! Light and dark colours for the toolbox and panels, following the desktop.

use gpui::{Rgba, WindowAppearance, rgb, rgba};

#[derive(Clone, Copy)]
pub struct Theme {
    pub surface: Rgba,
    pub border: Rgba,
    pub text: Rgba,
    pub muted: Rgba,
    pub icon: Rgba,
    pub hover: Rgba,
    pub pressed: Rgba,
    /// Colour of keyboard shortcut hints.
    pub key: Rgba,
    pub accent: Rgba,
    pub on_accent: Rgba,
}

impl Theme {
    pub fn for_appearance(appearance: WindowAppearance) -> Self {
        match appearance {
            WindowAppearance::Light | WindowAppearance::VibrantLight => Self {
                surface: rgba(0xfafafaf5),
                border: rgba(0x00000024),
                text: rgb(0x18181b),
                muted: rgba(0x00000099),
                icon: rgba(0x000000cc),
                hover: rgba(0x0000001a),
                pressed: rgba(0x0000002e),
                key: rgb(0x1d4ed8),
                accent: rgb(0x2563eb),
                on_accent: rgb(0xffffff),
            },
            _ => Self {
                surface: rgba(0x18181bf2),
                border: rgba(0xffffff1f),
                text: rgba(0xffffffe6),
                muted: rgba(0xffffff99),
                icon: rgba(0xffffffd9),
                hover: rgba(0xffffff1f),
                pressed: rgba(0xffffff33),
                key: rgb(0x93c5fd),
                accent: rgb(0x3b82f6),
                on_accent: rgb(0xffffff),
            },
        }
    }
}
