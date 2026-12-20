//! The floating toolbox: two columns of buttons and the colour swatches.

use gpui::{
    Bounds, Context, Div, MouseButton, MouseDownEvent, Pixels, Stateful, Window, div, prelude::*,
    px, rgb, size, svg,
};

use super::paint::{at, pt};
use super::panels::panel_surface;
use super::{Overlay, Panel, State, Tool};
use crate::config::PALETTE_SIZE;
use crate::shape::Pt;
use crate::theme::Theme;

// The size is computed from these constants, because the toolbox bounds are
// also the pointer input region in pass-through mode.
const BUTTON: f32 = 32.0;
const SWATCH: f32 = 24.0;
const GRIP: f32 = 14.0;
const SEPARATOR: f32 = 1.0;
const GAP: f32 = 4.0;
const PADDING: f32 = 6.0;
/// The toolbox border, which takes space inside its bounds.
const BORDER: f32 = 1.0;
const COLUMNS: usize = 2;

/// Buttons per group, top to bottom: mode, tools, actions.
const MODE_BUTTONS: usize = 2;
const TOOL_BUTTONS: usize = 7;
const ACTION_BUTTONS: usize = 6;

fn group_height(items: usize, item_height: f32) -> f32 {
    let rows = items.div_ceil(COLUMNS) as f32;
    rows * item_height + (rows - 1.0) * GAP
}

pub(super) fn toolbox_size() -> Pt {
    let separators = 3.0;
    // Grip, four groups and the separators between them.
    let items = 1.0 + 4.0 + separators;
    Pt::new(
        COLUMNS as f32 * BUTTON + (COLUMNS as f32 - 1.0) * GAP + 2.0 * (PADDING + BORDER),
        GRIP + group_height(MODE_BUTTONS, BUTTON)
            + group_height(TOOL_BUTTONS, BUTTON)
            + group_height(PALETTE_SIZE, SWATCH)
            + group_height(ACTION_BUTTONS, BUTTON)
            + separators * SEPARATOR
            + (items - 1.0) * GAP
            + 2.0 * (PADDING + BORDER),
    )
}

pub(super) fn toolbox_bounds(position: Pt) -> Bounds<Pixels> {
    let toolbox = toolbox_size();
    Bounds::new(at(position), size(px(toolbox.x), px(toolbox.y)))
}

/// Lays items out in rows of [`COLUMNS`]. The rows are explicit, not wrapped,
/// so a pixel of rounding can never push the second column down.
fn grid(items: Vec<Stateful<Div>>) -> Div {
    let mut rows = Vec::new();
    let mut items = items.into_iter().peekable();
    while items.peek().is_some() {
        rows.push(
            div()
                .flex()
                .flex_none()
                .gap(px(GAP))
                .children(items.by_ref().take(COLUMNS)),
        );
    }
    div()
        .flex()
        .flex_col()
        .flex_none()
        .gap(px(GAP))
        .children(rows)
}

/// A button's name, with its shortcut in the same colour as in the help panel.
struct Tooltip {
    label: &'static str,
    key: Option<&'static str>,
}

impl Render for Tooltip {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::for_appearance(window.appearance());
        div()
            .px_2()
            .py_1()
            .flex()
            .gap_2()
            .rounded_md()
            .bg(theme.surface)
            .border_1()
            .border_color(theme.border)
            .shadow_md()
            .text_size(px(12.))
            .text_color(theme.text)
            .child(self.label)
            .when_some(self.key, |tooltip, key| {
                tooltip.child(div().text_color(theme.key).child(key))
            })
    }
}

/// What a toolbox button shows.
struct Button {
    icon: &'static str,
    label: &'static str,
    key: Option<&'static str>,
    active: bool,
}

impl Button {
    fn new(icon: &'static str, label: &'static str) -> Self {
        Self {
            icon,
            label,
            key: None,
            active: false,
        }
    }

    fn key(mut self, key: &'static str) -> Self {
        self.key = Some(key);
        self
    }

    fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }
}

impl Overlay {
    fn icon_button(
        &self,
        button: Button,
        theme: Theme,
        cx: &mut Context<Self>,
        on_click: impl Fn(&mut Self, &mut Context<Self>) + 'static,
    ) -> Stateful<Div> {
        let Button {
            icon,
            label,
            key,
            active,
        } = button;
        div()
            .id(icon)
            .size(px(BUTTON))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .rounded_md()
            .map(|button| {
                if active {
                    button.bg(theme.accent)
                } else {
                    button
                        .hover(|style| style.bg(theme.hover))
                        .active(|style| style.bg(theme.pressed))
                }
            })
            .child(svg().path(icon).size(px(18.)).text_color(if active {
                theme.on_accent
            } else {
                theme.icon
            }))
            .tooltip(move |_, cx| cx.new(|_| Tooltip { label, key }).into())
            .on_click(cx.listener(move |this, _, _, cx| {
                on_click(this, cx);
                cx.notify();
            }))
    }

    fn tool_button(
        &self,
        tool: Tool,
        button: Button,
        state: &State,
        theme: Theme,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let active = state.drawing && state.tool == tool;
        self.icon_button(button.active(active), theme, cx, move |this, cx| {
            this.set_tool(tool, cx)
        })
    }

    pub(super) fn toolbar(&self, state: &State, theme: Theme, cx: &mut Context<Self>) -> Div {
        let bounds = toolbox_bounds(state.toolbox);
        let separator = || div().w_full().h(px(SEPARATOR)).flex_none().bg(theme.border);

        let mode = if state.drawing {
            Button::new(
                "icons/draw-mode.svg",
                "Drawing is on. Click to let the mouse through to your apps",
            )
            .key("Esc")
            .active(true)
        } else {
            Button::new(
                "icons/passthrough.svg",
                "The mouse goes through to your apps. Click to draw",
            )
        };
        let fade = Button::new(
            "icons/fade.svg",
            if state.fade {
                "Fading ink is on: new figures disappear by themselves"
            } else {
                "Fading ink: make new figures disappear by themselves"
            },
        )
        .key("F")
        .active(state.fade);

        let grip = div()
            .id("grip")
            .w_full()
            .h(px(GRIP))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .cursor_move()
            .child(div().w(px(22.)).h(px(4.)).rounded_full().bg(theme.muted))
            .tooltip(|_, cx| {
                cx.new(|_| Tooltip {
                    label: "Drag to move the toolbox, also to another monitor",
                    key: None,
                })
                .into()
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    let p = pt(event.position);
                    let toolbox = this.state(cx).toolbox;
                    this.toolbox_grab = Some(Pt::new(p.x - toolbox.x, p.y - toolbox.y));
                    cx.notify();
                }),
            );

        let swatches: Vec<_> = (0..PALETTE_SIZE)
            .map(|slot| {
                let selected = state.slot == slot;
                div()
                    .id(("color", slot))
                    .w(px(BUTTON))
                    .h(px(SWATCH))
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .size(px(if selected { 20. } else { 16. }))
                            .rounded_full()
                            .bg(rgb(state.palette[slot]))
                            .border_2()
                            .border_color(if selected { theme.text } else { theme.border }),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.set_slot(slot, cx);
                        cx.notify();
                    }))
            })
            .collect();

        let tools = [
            (
                Tool::Select,
                Button::new("icons/select.svg", "Select, move and reshape").key("V"),
            ),
            (Tool::Pen, Button::new("icons/pen.svg", "Pen").key("P")),
            (
                Tool::Highlighter,
                Button::new("icons/highlighter.svg", "Highlighter").key("H"),
            ),
            (
                Tool::Arrow,
                Button::new("icons/arrow.svg", "Arrow").key("A"),
            ),
            (
                Tool::Ellipse,
                Button::new("icons/ellipse.svg", "Ellipse").key("E"),
            ),
            (
                Tool::Rect,
                Button::new("icons/rect.svg", "Rectangle").key("R"),
            ),
            (Tool::Text, Button::new("icons/text.svg", "Text").key("T")),
        ];
        debug_assert_eq!(tools.len(), TOOL_BUTTONS);
        let tools: Vec<_> = tools
            .into_iter()
            .map(|(tool, button)| self.tool_button(tool, button, state, theme, cx))
            .collect();

        panel_surface(theme)
            .left(bounds.origin.x)
            .top(bounds.origin.y)
            .w(bounds.size.width)
            .h(bounds.size.height)
            .p(px(PADDING))
            .gap(px(GAP))
            .child(grip)
            .child(grid(vec![
                self.icon_button(mode, theme, cx, |this, cx| {
                    let drawing = !this.state(cx).drawing;
                    this.set_drawing(drawing, cx);
                }),
                self.icon_button(fade, theme, cx, |this, cx| this.toggle_fade(cx)),
            ]))
            .child(separator())
            .child(grid(tools))
            .child(separator())
            .child(grid(swatches))
            .child(separator())
            .child(grid(vec![
                self.icon_button(
                    Button::new("icons/undo.svg", "Undo").key("Ctrl+Z"),
                    theme,
                    cx,
                    |this, _| this.undo(),
                ),
                self.icon_button(
                    Button::new("icons/redo.svg", "Redo").key("Ctrl+Shift+Z"),
                    theme,
                    cx,
                    |this, _| this.redo(),
                ),
                self.icon_button(
                    Button::new("icons/clear.svg", "Clear everything").key("C"),
                    theme,
                    cx,
                    |this, cx| this.share(cx, |state| state.clear_epoch += 1),
                ),
                self.icon_button(
                    Button::new("icons/settings.svg", "Settings")
                        .active(state.panel == Panel::Settings),
                    theme,
                    cx,
                    |this, cx| this.toggle_panel(Panel::Settings, cx),
                ),
                self.icon_button(
                    Button::new("icons/help.svg", "Keyboard shortcuts")
                        .key("?")
                        .active(state.panel == Panel::Help),
                    theme,
                    cx,
                    |this, cx| this.toggle_panel(Panel::Help, cx),
                ),
                self.icon_button(
                    Button::new("icons/quit.svg", "Quit").key("Ctrl+Q"),
                    theme,
                    cx,
                    |_, cx| cx.quit(),
                ),
            ]))
    }
}
