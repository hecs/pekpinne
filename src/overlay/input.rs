//! Mouse and keyboard handling for the overlay.

use gpui::{
    App, ClipboardItem, Context, KeyDownEvent, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    Pixels, Point, Window,
};

use super::paint::pt;
use super::{Drag, Overlay, Panel, Tool};
use crate::config::PALETTE_SIZE;
use crate::shape::{Kind, Pt, Shape, TEXT_LINE_HEIGHT};
use crate::text_edit::TextEdit;

/// How close to a figure a click has to be to select it.
const HIT_TOLERANCE: f32 = 6.0;
const HANDLE_GRAB: f32 = 10.0;

impl Overlay {
    /// Starts typing into the text figure at `index`, caret at the end.
    fn start_editing(&mut self, index: usize) {
        if let Some(Kind::Text { text, .. }) = self.shapes.get(index).map(|s| &s.kind) {
            self.text_edit = TextEdit::at_end(text);
            self.editing = Some(index);
            self.selected = None;
            self.drag = None;
        }
    }

    fn text_at(&self, p: Pt) -> Option<usize> {
        self.shapes
            .iter()
            .rposition(|s| matches!(s.kind, Kind::Text { .. }) && s.hit(p, 0.0))
    }

    /// Ends text entry, dropping the figure if nothing was typed.
    pub(super) fn commit_text(&mut self, cx: &App) {
        let Some(index) = self.editing.take() else {
            return;
        };
        if self.shapes.get(index).is_some_and(Shape::is_degenerate) {
            self.shapes.remove(index);
            self.selected = None;
        } else {
            self.start_fade(index, cx);
        }
    }

    pub(super) fn mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let state = self.state(cx);
        if !state.drawing {
            return;
        }
        window.focus(&self.focus, cx);
        let p = pt(event.position);
        self.commit_text(cx);
        cx.notify();

        // Handles of the selected figure win over everything else, so a figure
        // can be adjusted right after drawing it without switching tool.
        if let Some(shape) = self.selected.and_then(|i| self.shapes.get(i))
            && let Some(handle) = shape
                .handles()
                .iter()
                .position(|h| h.distance(p) <= HANDLE_GRAB)
        {
            self.checkpoint();
            self.drag = Some(Drag::Handle(handle));
            return;
        }

        // Double-clicking text edits it, whatever the tool.
        if event.click_count >= 2
            && let Some(index) = self.text_at(p)
        {
            self.checkpoint();
            self.start_editing(index);
            return;
        }

        let kind = match state.tool {
            Tool::Select => {
                self.selected = self.shapes.iter().rposition(|s| s.hit(p, HIT_TOLERANCE));
                if self.selected.is_some() {
                    self.checkpoint();
                    self.drag = Some(Drag::Move { last: p });
                }
                return;
            }
            Tool::Text => {
                // Clicking existing text edits it; anywhere else starts new text.
                self.checkpoint();
                let index = self.text_at(p).unwrap_or_else(|| {
                    let kind = Kind::Text {
                        at: Pt::new(p.x, p.y - state.text_size * TEXT_LINE_HEIGHT / 2.0),
                        text: String::new(),
                        size: state.text_size,
                        font: state.font.to_string(),
                        measured: 0.0,
                    };
                    self.shapes.push(Self::new_shape(kind, &state));
                    self.shapes.len() - 1
                });
                self.start_editing(index);
                return;
            }
            Tool::Pen | Tool::Highlighter => Kind::Stroke(vec![p]),
            Tool::Ellipse => Kind::Ellipse { a: p, b: p },
            Tool::Rect => Kind::Rect { a: p, b: p },
            Tool::Arrow => Kind::Arrow { from: p, to: p },
        };
        self.checkpoint();
        self.shapes.push(Self::new_shape(kind, &state));
        self.selected = None;
        self.drag = Some(Drag::Create);
    }

    pub(super) fn mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(drag) = &mut self.drag else {
            return;
        };
        if !event.dragging() {
            // The button was released somewhere we did not see it.
            self.finish_drag(cx);
            cx.notify();
            return;
        }
        let p = pt(event.position);
        match drag {
            Drag::Create => {
                if let Some(shape) = self.shapes.last_mut() {
                    match &mut shape.kind {
                        Kind::Stroke(points) => {
                            if points.last().is_none_or(|last| last.distance(p) >= 1.0) {
                                points.push(p);
                            }
                        }
                        Kind::Ellipse { b, .. } | Kind::Rect { b, .. } => *b = p,
                        Kind::Arrow { to, .. } => *to = p,
                        Kind::Text { .. } => {}
                    }
                }
            }
            Drag::Move { last } => {
                let (dx, dy) = (p.x - last.x, p.y - last.y);
                *last = p;
                if let Some(shape) = self.selected.and_then(|i| self.shapes.get_mut(i)) {
                    shape.translate(dx, dy);
                }
            }
            Drag::Handle(index) => {
                let index = *index;
                if let Some(shape) = self.selected.and_then(|i| self.shapes.get_mut(i)) {
                    shape.move_handle(index, p);
                }
            }
        }
        cx.notify();
    }

    pub(super) fn mouse_up(&mut self, _: &MouseUpEvent, _: &mut Window, cx: &mut Context<Self>) {
        self.finish_drag(cx);
        cx.notify();
    }

    pub(super) fn finish_drag(&mut self, cx: &App) {
        let Some(Drag::Create) = self.drag.take() else {
            return;
        };
        let Some(shape) = self.shapes.last() else {
            return;
        };
        if shape.is_degenerate() {
            self.shapes.pop();
            return;
        }
        let index = self.shapes.len() - 1;
        if self.shared.read(cx).state.fade {
            self.start_fade(index, cx);
        } else if !matches!(shape.kind, Kind::Stroke(_)) {
            // Select new arrows and shapes so their handles show at once.
            self.selected = Some(index);
        }
    }

    /// Follows the pointer while the toolbox grip is held. The pointer may be
    /// outside this overlay, on another monitor; the position is then still
    /// reported relative to this one.
    pub(super) fn drag_toolbox(
        &mut self,
        position: Point<Pixels>,
        held: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(grab) = self.toolbox_grab else {
            return;
        };
        if !held {
            self.toolbox_grab = None;
            return;
        }
        let monitor = self.monitor;
        let local = pt(position);
        self.shared.update(cx, |shared, cx| {
            let origin = shared.monitors[monitor].origin;
            shared.place_toolbox(Pt::new(origin.x + local.x, origin.y + local.y), grab);
            cx.notify();
        });
    }

    /// Keys while typing into a text figure. Nothing reaches the shortcuts.
    fn type_text(&mut self, index: usize, event: &KeyDownEvent, cx: &mut Context<Self>) {
        let keystroke = &event.keystroke;
        let modifiers = keystroke.modifiers;
        let key = keystroke.key.as_str();
        if matches!(key, "enter" | "escape") {
            self.commit_text(cx);
            return;
        }
        let Some(Kind::Text { text, .. }) = self.shapes.get_mut(index).map(|s| &mut s.kind) else {
            return;
        };
        let edit = &mut self.text_edit;

        if modifiers.control {
            match key {
                "a" => edit.select_all(text),
                "c" | "x" if edit.all_selected => {
                    cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
                    if key == "x" {
                        edit.backspace(text);
                    }
                }
                "v" => {
                    if let Some(pasted) = cx.read_from_clipboard().and_then(|item| item.text()) {
                        edit.insert(text, &pasted);
                    }
                }
                _ => {}
            }
            return;
        }
        if modifiers.alt || modifiers.platform {
            return;
        }

        match key {
            "backspace" => edit.backspace(text),
            "delete" => edit.delete(text),
            "left" => edit.left(),
            "right" => edit.right(text),
            "home" | "up" => edit.home(),
            "end" | "down" => edit.end(text),
            _ => match (&keystroke.key_char, key) {
                (Some(typed), _) => edit.insert(text, typed),
                (None, "space") => edit.insert(text, " "),
                _ => {}
            },
        }
    }

    pub(super) fn key_down(
        &mut self,
        event: &KeyDownEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(index) = self.editing {
            self.type_text(index, event, cx);
            cx.notify();
            return;
        }

        let keystroke = &event.keystroke;
        let modifiers = keystroke.modifiers;
        let key = keystroke.key.as_str();

        if modifiers.control {
            match key {
                "z" if modifiers.shift => self.redo(),
                "z" => self.undo(),
                "y" => self.redo(),
                "q" => cx.quit(),
                _ => return,
            }
            cx.notify();
            return;
        }
        if modifiers.alt || modifiers.platform {
            return;
        }

        match key {
            "delete" | "backspace" => self.delete_selected(),
            "escape" => {
                if self.selected.take().is_none() {
                    self.set_drawing(false, cx);
                }
            }
            "v" => self.set_tool(Tool::Select, cx),
            "p" => self.set_tool(Tool::Pen, cx),
            "h" => self.set_tool(Tool::Highlighter, cx),
            "a" => self.set_tool(Tool::Arrow, cx),
            "e" => self.set_tool(Tool::Ellipse, cx),
            "r" => self.set_tool(Tool::Rect, cx),
            "t" => self.set_tool(Tool::Text, cx),
            "f" => self.toggle_fade(cx),
            "c" => self.share(cx, |state| state.clear_epoch += 1),
            "?" | "f1" => self.toggle_panel(Panel::Help, cx),
            "/" if modifiers.shift => self.toggle_panel(Panel::Help, cx),
            _ => match key.parse::<usize>() {
                Ok(n) if (1..=PALETTE_SIZE).contains(&n) => self.set_slot(n - 1, cx),
                _ => return,
            },
        }
        cx.notify();
    }
}
