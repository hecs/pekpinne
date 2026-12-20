//! The help and settings panels that open beside the toolbox.

use gpui::{Bounds, Context, Div, Pixels, div, prelude::*, px, rgb};

use super::{Overlay, State};
use crate::config::PALETTE_SIZE;
use crate::shape::Pt;
use crate::theme::Theme;

pub(super) const HELP_SIZE: Pt = Pt { x: 360.0, y: 504.0 };
pub(super) const SETTINGS_SIZE: Pt = Pt { x: 520.0, y: 320.0 };

const LINE_WIDTHS: [f32; 5] = [2.0, 4.0, 6.0, 8.0, 12.0];
const TEXT_SIZES: [f32; 5] = [16.0, 24.0, 32.0, 48.0, 64.0];
const FADE_SECONDS: [f32; 4] = [3.0, 5.0, 10.0, 20.0];

/// Colours offered for the palette slots: light to dark by row, greys last.
#[rustfmt::skip]
const PICKER: [u32; 40] = [
    0xfca5a5, 0xfdba74, 0xfde047, 0x86efac, 0x5eead4, 0x93c5fd, 0xd8b4fe, 0xf9a8d4,
    0xef4444, 0xf97316, 0xeab308, 0x22c55e, 0x14b8a6, 0x3b82f6, 0xa855f7, 0xec4899,
    0xdc2626, 0xea580c, 0xca8a04, 0x16a34a, 0x0d9488, 0x2563eb, 0x9333ea, 0xdb2777,
    0x991b1b, 0x9a3412, 0x854d0e, 0x166534, 0x115e59, 0x1e40af, 0x6b21a8, 0x9d174d,
    0xffffff, 0xe5e5e5, 0xa3a3a3, 0x737373, 0x525252, 0x404040, 0x262626, 0x000000,
];

const HELP: &[(&str, &str)] = &[
    ("V", "Select, move and reshape"),
    ("P", "Pen"),
    ("H", "Highlighter"),
    ("A", "Arrow"),
    ("E", "Ellipse"),
    ("R", "Rectangle"),
    ("T", "Text (Enter to finish)"),
    ("Double-click", "Edit text"),
    ("1 – 6", "Colour"),
    ("F", "Fading ink on or off"),
    ("Delete", "Delete selected figure"),
    ("C", "Clear everything"),
    ("Ctrl+Z", "Undo"),
    ("Ctrl+Shift+Z", "Redo"),
    ("Esc", "Deselect, then let the mouse through"),
    ("?", "Show or hide this help"),
    ("Ctrl+Q", "Quit"),
];

/// The shared look of the toolbox and the panels: a floating column.
pub(super) fn panel_surface(theme: Theme) -> Div {
    div()
        .absolute()
        .flex()
        .flex_col()
        .rounded_xl()
        .bg(theme.surface)
        .border_1()
        .border_color(theme.border)
        .shadow_lg()
        .occlude()
}

fn panel_at(bounds: Bounds<Pixels>, theme: Theme) -> Div {
    panel_surface(theme)
        .left(bounds.origin.x)
        .top(bounds.origin.y)
        .w(bounds.size.width)
        .h(bounds.size.height)
        .p_3()
        .text_size(px(13.))
        .text_color(theme.text)
}

fn panel_title(title: &'static str, theme: Theme) -> Div {
    div()
        .pb_1()
        .text_size(px(14.))
        .text_color(theme.text)
        .child(title)
}

impl Overlay {
    pub(super) fn help_panel(&self, bounds: Bounds<Pixels>, theme: Theme) -> Div {
        panel_at(bounds, theme)
            .gap_1()
            .child(panel_title("Keyboard shortcuts", theme))
            .children(HELP.iter().map(|(key, action)| {
                div()
                    .flex()
                    .gap_2()
                    .child(
                        div()
                            .w(px(100.))
                            .flex_none()
                            .text_color(theme.key)
                            .child(*key),
                    )
                    .child(*action)
            }))
            .child(
                div()
                    .pt_1()
                    .text_size(px(12.))
                    .text_color(theme.muted)
                    .child("Click on the screen once so the keys reach pekpinne."),
            )
    }

    pub(super) fn settings_panel(
        &self,
        bounds: Bounds<Pixels>,
        state: &State,
        theme: Theme,
        cx: &mut Context<Self>,
    ) -> Div {
        let label =
            |text: &'static str| div().text_size(px(12.)).text_color(theme.muted).child(text);
        // A selectable cell; the caller adds size, content and the click.
        let choice = |id: (&'static str, usize), selected: bool| {
            div()
                .id(id)
                .h(px(32.))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded_md()
                .map(|cell| {
                    if selected {
                        cell.bg(theme.accent).text_color(theme.on_accent)
                    } else {
                        cell.hover(|style| style.bg(theme.hover))
                    }
                })
        };

        let widths: Vec<_> = LINE_WIDTHS
            .iter()
            .enumerate()
            .map(|(index, &width)| {
                let selected = state.line_width == width;
                choice(("width", index), selected)
                    .w(px(32.))
                    .child(
                        div()
                            .w(px(20.))
                            .h(px(width))
                            .rounded_full()
                            .bg(if selected {
                                theme.on_accent
                            } else {
                                theme.icon
                            }),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.set_line_width(width, cx);
                        cx.notify();
                    }))
            })
            .collect();

        let text_sizes: Vec<_> = TEXT_SIZES
            .iter()
            .enumerate()
            .map(|(index, &text_size)| {
                choice(("text-size", index), state.text_size == text_size)
                    .w(px(36.))
                    .child(format!("{text_size}"))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.set_text_size(text_size, cx);
                        cx.notify();
                    }))
            })
            .collect();

        let fades: Vec<_> = FADE_SECONDS
            .iter()
            .enumerate()
            .map(|(index, &seconds)| {
                choice(("fade", index), state.fade_seconds == seconds)
                    .w(px(44.))
                    .child(format!("{seconds} s"))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.change_setting(cx, |state| state.fade_seconds = seconds);
                    }))
            })
            .collect();

        let slots: Vec<_> = (0..PALETTE_SIZE)
            .map(|slot| {
                let selected = state.edit_slot == slot;
                div()
                    .id(("slot", slot))
                    .size(px(28.))
                    .flex_none()
                    .rounded_full()
                    .bg(rgb(state.palette[slot]))
                    .border_2()
                    .border_color(if selected { theme.accent } else { theme.border })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.share(cx, |state| state.edit_slot = slot);
                    }))
            })
            .collect();

        let picker: Vec<_> = PICKER
            .iter()
            .enumerate()
            .map(|(index, &color)| {
                let current = state.palette[state.edit_slot] == color;
                div()
                    .id(("pick", index))
                    .size(px(24.))
                    .flex_none()
                    .rounded_sm()
                    .bg(rgb(color))
                    .border_1()
                    .border_color(theme.border)
                    .when(current, |cell| cell.border_2().border_color(theme.text))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.pick_color(color, cx);
                        cx.notify();
                    }))
            })
            .collect();

        let column = || div().w(px(232.)).flex_none().flex().flex_col().gap_2();

        panel_at(bounds, theme)
            .gap_2()
            .child(panel_title("Settings", theme))
            .child(
                div()
                    .flex()
                    .gap_6()
                    .child(
                        column()
                            .child(label("Line width"))
                            .child(div().flex().gap_1().children(widths))
                            .child(label("Text size"))
                            .child(div().flex().gap_1().children(text_sizes))
                            .child(label("Fading ink disappears after"))
                            .child(div().flex().gap_1().children(fades))
                            .child(
                                div()
                                    .id("reset")
                                    .mt_2()
                                    .h(px(28.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded_md()
                                    .border_1()
                                    .border_color(theme.border)
                                    .hover(|style| style.bg(theme.hover))
                                    .child("Reset to defaults")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.reset_settings(cx);
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(
                        column()
                            .child(label("Colours — pick a slot, then a colour"))
                            .child(div().flex().gap_2().children(slots))
                            .child(div().flex().flex_wrap().gap(px(4.)).children(picker))
                            .child(div().text_size(px(11.)).text_color(theme.muted).child(
                                "Saved in ~/.config/pekpinne/config.toml, where \
                                         any #rrggbb colour and a font can be set.",
                            )),
                    ),
            )
    }
}
