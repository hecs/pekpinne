//! The full-screen overlays (one per monitor) and the state they share.

mod input;
mod paint;
mod panels;
mod toolbox;

use std::time::{Duration, Instant};

use gpui::{
    App, Bounds, Context, DispatchPhase, DisplayId, Div, Entity, FocusHandle, MouseButton,
    MouseMoveEvent, MouseUpEvent, Pixels, SharedString, TextRun, Window, canvas, div, prelude::*,
    px, rgb, rgba, size,
};

use crate::config::{Config, DEFAULT_PALETTE, PALETTE_SIZE};
use crate::history::History;
use crate::ipc::Command;
use crate::shape::{Kind, Pt, Shape, TEXT_LINE_HEIGHT};
use crate::text_edit::TextEdit;
use crate::theme::Theme;

use paint::{at, pt};
use toolbox::{toolbox_bounds, toolbox_size};

const MARGIN: f32 = 16.0;
const PANEL_GAP: f32 = 8.0;
const HIGHLIGHTER_OPACITY: f32 = 0.4;
/// How often fading figures are redrawn and expired ones removed.
const TICK: Duration = Duration::from_millis(50);

#[derive(Clone, Copy, PartialEq)]
enum Tool {
    Select,
    Pen,
    Highlighter,
    Arrow,
    Ellipse,
    Rect,
    Text,
}

#[derive(Clone, Copy, PartialEq)]
enum Panel {
    None,
    Help,
    Settings,
}

/// One monitor, in the compositor's global coordinate space.
struct Monitor {
    id: Option<DisplayId>,
    origin: Pt,
    size: Pt,
    /// Unplugged. Its overlay closed with it, and the entry only keeps the
    /// indices of the other monitors stable.
    gone: bool,
}

/// What every overlay has in common.
#[derive(Clone)]
struct State {
    tool: Tool,
    /// When false the overlays are click-through, apart from the toolbox.
    drawing: bool,
    panel: Panel,
    /// Index of the monitor showing the toolbox, and its position there.
    home: usize,
    toolbox: Pt,
    /// Incremented by Clear; overlays drop their figures when it changes.
    clear_epoch: u64,

    palette: [u32; PALETTE_SIZE],
    /// The palette slot in use, and the one being edited in settings.
    slot: usize,
    edit_slot: usize,
    line_width: f32,
    text_size: f32,
    /// Font family for text; empty means the system default. Set in the
    /// config file only.
    font: SharedString,
    /// Whether new figures fade away, and after how many seconds.
    fade: bool,
    fade_seconds: f32,
}

impl State {
    fn color(&self) -> u32 {
        self.palette[self.slot]
    }

    /// Where the open panel goes: beside the toolbox, on the side with room.
    fn panel_bounds(&self, viewport: Pt) -> Option<Bounds<Pixels>> {
        let panel = match self.panel {
            Panel::None => return None,
            Panel::Help => panels::HELP_SIZE,
            Panel::Settings => panels::SETTINGS_SIZE,
        };
        let toolbox = toolbox_size();
        let right = self.toolbox.x + toolbox.x + PANEL_GAP;
        let x = if right + panel.x <= viewport.x {
            right
        } else {
            (self.toolbox.x - panel.x - PANEL_GAP).max(0.0)
        };
        let y = self.toolbox.y.min((viewport.y - panel.y).max(0.0));
        Some(Bounds::new(
            at(Pt::new(x, y)),
            size(px(panel.x), px(panel.y)),
        ))
    }
}

pub struct Shared {
    state: State,
    monitors: Vec<Monitor>,
}

impl Shared {
    /// Puts the toolbox where the pointer (in global coordinates) drags it.
    /// `grab` is the pointer's offset from the toolbox's top-left corner.
    fn place_toolbox(&mut self, pointer: Pt, grab: Pt) {
        let home = self
            .monitors
            .iter()
            .position(|m| {
                !m.gone
                    && (m.origin.x..m.origin.x + m.size.x).contains(&pointer.x)
                    && (m.origin.y..m.origin.y + m.size.y).contains(&pointer.y)
            })
            .unwrap_or(self.state.home);
        let monitor = &self.monitors[home];
        let toolbox = toolbox_size();
        let max_x = (monitor.size.x - toolbox.x).max(0.0);
        let max_y = (monitor.size.y - toolbox.y).max(0.0);
        self.state.home = home;
        self.state.toolbox = Pt::new(
            (pointer.x - monitor.origin.x - grab.x).clamp(0.0, max_x),
            (pointer.y - monitor.origin.y - grab.y).clamp(0.0, max_y),
        );
    }

    fn save(&self) {
        let mut config = Config {
            line_width: self.state.line_width,
            text_size: self.state.text_size,
            font: self.state.font.to_string(),
            colors: Vec::new(),
            fade: self.state.fade,
            fade_seconds: self.state.fade_seconds,
        };
        config.set_palette(self.state.palette);
        config.save();
    }

    fn run(&mut self, command: Command, cx: &mut Context<Self>) {
        match command {
            Command::Toggle => self.state.drawing = !self.state.drawing,
            Command::Draw => self.state.drawing = true,
            Command::Pass => self.state.drawing = false,
            Command::Clear => self.state.clear_epoch += 1,
            Command::Quit => cx.quit(),
        }
        cx.notify();
    }
}

enum Drag {
    /// Drawing a new figure, which is the last one in `shapes`.
    Create,
    /// Moving the selected figure; `last` is the previous pointer position.
    Move { last: Pt },
    /// Dragging one handle of the selected figure.
    Handle(usize),
}

pub struct Overlay {
    shared: Entity<Shared>,
    /// Which entry of `Shared::monitors` this overlay covers.
    monitor: usize,
    shapes: Vec<Shape>,
    history: History<Vec<Shape>>,
    selected: Option<usize>,
    /// The text figure being typed into, and the caret in it.
    editing: Option<usize>,
    text_edit: TextEdit,
    drag: Option<Drag>,
    /// Set while the toolbox is being dragged: pointer offset inside it.
    toolbox_grab: Option<Pt>,
    seen_clear_epoch: u64,
    /// Whether the timer that repaints fading figures is running.
    fading: bool,
    focus: FocusHandle,
}

impl Overlay {
    fn new(shared: Entity<Shared>, monitor: usize, cx: &mut Context<Self>) -> Self {
        cx.observe(&shared, |this, shared, cx| {
            let state = &shared.read(cx).state;
            let (epoch, drawing) = (state.clear_epoch, state.drawing);
            if epoch != this.seen_clear_epoch {
                this.seen_clear_epoch = epoch;
                this.checkpoint();
                this.shapes.clear();
                this.reset_interaction();
            }
            if !drawing {
                this.finish_drag(cx);
                this.commit_text(cx);
            }
            cx.notify();
        })
        .detach();

        Self {
            shared,
            monitor,
            shapes: Vec::new(),
            history: History::default(),
            selected: None,
            editing: None,
            text_edit: TextEdit::default(),
            drag: None,
            toolbox_grab: None,
            seen_clear_epoch: 0,
            fading: false,
            focus: cx.focus_handle(),
        }
    }

    /// Redraws while figures are fading and drops them when they are gone.
    /// The timer runs only while there is something to fade.
    fn keep_fading(&mut self, cx: &mut Context<Self>) {
        if self.fading || !self.shapes.iter().any(|shape| shape.expires.is_some()) {
            return;
        }
        self.fading = true;
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(TICK).await;
                let fading = this.update(cx, |this, cx| {
                    this.fading = this.expire_shapes();
                    cx.notify();
                    this.fading
                });
                if !matches!(fading, Ok(true)) {
                    break;
                }
            }
        })
        .detach();
    }

    fn state(&self, cx: &App) -> State {
        self.shared.read(cx).state.clone()
    }

    /// Changes the shared state and redraws every overlay.
    fn share(&self, cx: &mut Context<Self>, change: impl FnOnce(&mut State)) {
        self.shared.update(cx, |shared, cx| {
            change(&mut shared.state);
            cx.notify();
        });
    }

    /// Like [`share`](Self::share), for changes that belong in the config file.
    fn change_setting(&self, cx: &mut Context<Self>, change: impl FnOnce(&mut State)) {
        self.shared.update(cx, |shared, cx| {
            change(&mut shared.state);
            shared.save();
            cx.notify();
        });
    }

    /// Remembers the figures for undo. Call just before changing them.
    fn checkpoint(&mut self) {
        self.history.checkpoint(&self.shapes);
    }

    fn reset_interaction(&mut self) {
        self.selected = None;
        self.editing = None;
        self.drag = None;
    }

    fn undo(&mut self) {
        if self.history.undo(&mut self.shapes) {
            self.reset_interaction();
        }
    }

    fn redo(&mut self) {
        if self.history.redo(&mut self.shapes) {
            self.reset_interaction();
        }
    }

    fn selected_shape(&mut self) -> Option<&mut Shape> {
        self.selected.and_then(|i| self.shapes.get_mut(i))
    }

    /// Changes the selected figure, if there is one, as one undo step.
    fn edit_selected(&mut self, change: impl FnOnce(&mut Shape)) {
        if self.selected_shape().is_some() {
            self.checkpoint();
        }
        if let Some(shape) = self.selected_shape() {
            change(shape);
        }
    }

    fn set_slot(&mut self, slot: usize, cx: &mut Context<Self>) {
        let color = self.state(cx).palette[slot];
        self.edit_selected(|shape| shape.color = color);
        self.share(cx, |state| state.slot = slot);
    }

    fn set_tool(&mut self, tool: Tool, cx: &mut Context<Self>) {
        self.commit_text(cx);
        self.share(cx, |state| {
            state.tool = tool;
            state.drawing = true;
        });
    }

    fn set_drawing(&mut self, drawing: bool, cx: &mut Context<Self>) {
        self.share(cx, |state| state.drawing = drawing);
    }

    fn toggle_panel(&mut self, panel: Panel, cx: &mut Context<Self>) {
        self.share(cx, |state| {
            state.panel = if state.panel == panel {
                Panel::None
            } else {
                panel
            };
        });
    }

    fn toggle_fade(&mut self, cx: &mut Context<Self>) {
        self.change_setting(cx, |state| state.fade = !state.fade);
    }

    fn set_line_width(&mut self, width: f32, cx: &mut Context<Self>) {
        self.edit_selected(|shape| {
            // The highlighter keeps its own, wider line.
            if shape.opacity == 1.0 {
                shape.width = width;
            }
        });
        self.change_setting(cx, |state| state.line_width = width);
    }

    fn set_text_size(&mut self, text_size: f32, cx: &mut Context<Self>) {
        self.edit_selected(|shape| {
            if let Kind::Text { size, .. } = &mut shape.kind {
                *size = text_size;
            }
        });
        self.change_setting(cx, |state| state.text_size = text_size);
    }

    /// Gives the palette slot being edited a new colour.
    fn pick_color(&mut self, color: u32, cx: &mut Context<Self>) {
        let state = self.state(cx);
        if state.edit_slot == state.slot {
            self.edit_selected(|shape| shape.color = color);
        }
        self.change_setting(cx, |state| state.palette[state.edit_slot] = color);
    }

    fn reset_settings(&mut self, cx: &mut Context<Self>) {
        let defaults = Config::default();
        self.change_setting(cx, |state| {
            state.palette = DEFAULT_PALETTE;
            state.line_width = defaults.line_width;
            state.text_size = defaults.text_size;
            state.fade_seconds = defaults.fade_seconds;
        });
    }

    fn delete_selected(&mut self) {
        if let Some(index) = self.selected.take() {
            self.checkpoint();
            self.shapes.remove(index);
        }
    }

    /// A new figure of the given kind, styled by the current settings.
    fn new_shape(kind: Kind, state: &State) -> Shape {
        let highlighter = state.tool == Tool::Highlighter;
        Shape {
            kind,
            color: state.color(),
            width: if highlighter {
                (state.line_width * 4.0).max(16.0)
            } else {
                state.line_width
            },
            opacity: if highlighter {
                HIGHLIGHTER_OPACITY
            } else {
                1.0
            },
            expires: None,
        }
    }

    /// Starts the countdown on a finished figure when fading ink is on.
    fn start_fade(&mut self, index: usize, cx: &App) {
        let state = &self.shared.read(cx).state;
        if state.fade
            && let Some(shape) = self.shapes.get_mut(index)
        {
            shape.expires = Some(Instant::now() + Duration::from_secs_f32(state.fade_seconds));
        }
    }

    /// Removes figures whose time is up. Returns whether any figure is still
    /// fading, in which case the overlay has to be redrawn.
    fn expire_shapes(&mut self) -> bool {
        if !self.shapes.iter().any(|shape| shape.expires.is_some()) {
            return false;
        }
        let now = Instant::now();
        let (selected, editing) = (self.selected, self.editing);
        let mut kept = Vec::with_capacity(self.shapes.len());
        for (index, mut shape) in std::mem::take(&mut self.shapes).into_iter().enumerate() {
            // A figure the user is working on stays, and stops fading.
            let in_use = selected == Some(index) || editing == Some(index);
            if in_use {
                shape.expires = None;
            } else if shape.is_expired(now) {
                continue;
            }
            if selected == Some(index) {
                self.selected = Some(kept.len());
            }
            if editing == Some(index) {
                self.editing = Some(kept.len());
            }
            kept.push(shape);
        }
        self.shapes = kept;
        true
    }

    /// Stores the real width of each text figure, for selecting and outlining.
    fn measure_text(&mut self, window: &mut Window) {
        let base = window.text_style().font();
        for shape in &mut self.shapes {
            let Kind::Text {
                text,
                size,
                font,
                measured,
                ..
            } = &mut shape.kind
            else {
                continue;
            };
            if text.is_empty() {
                *measured = 0.0;
                continue;
            }
            let mut run_font = base.clone();
            if !font.is_empty() {
                run_font.family = SharedString::from(font.clone());
            }
            let run = TextRun {
                len: text.len(),
                font: run_font,
                color: gpui::black(),
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            let line = window.text_system().shape_line(
                SharedString::from(text.clone()),
                px(*size),
                &[run],
                None,
            );
            *measured = line.width.into();
        }
    }

    /// Text figures are laid out as elements, so the text system shapes them.
    fn text_element(&self, index: usize, shape: &Shape, now: Instant) -> Option<Div> {
        let Kind::Text {
            at: origin,
            text,
            size: text_size,
            font,
            ..
        } = &shape.kind
        else {
            return None;
        };
        let line_height = text_size * TEXT_LINE_HEIGHT;
        Some(
            div()
                .absolute()
                .left(px(origin.x))
                .top(px(origin.y))
                .h(px(line_height))
                .flex()
                .items_center()
                .whitespace_nowrap()
                .text_size(px(*text_size))
                .line_height(px(line_height))
                .text_color(rgb(shape.color))
                .opacity(shape.opacity_at(now))
                .when(!font.is_empty(), |element| {
                    element.font_family(font.clone())
                })
                .map(|element| {
                    if self.editing != Some(index) {
                        return element.child(text.clone());
                    }
                    let edit = &self.text_edit;
                    let (before, after) = edit.split(text);
                    let caret = div()
                        .w(px(2.))
                        .h(px(*text_size))
                        .flex_none()
                        .bg(rgb(shape.color));
                    element
                        .when(edit.all_selected, |element| element.bg(rgba(0x3b82f666)))
                        .when(!before.is_empty(), |element| {
                            element.child(before.to_string())
                        })
                        .child(caret)
                        .when(!after.is_empty(), |element| {
                            element.child(after.to_string())
                        })
                }),
        )
    }
}

impl Render for Overlay {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.keep_fading(cx);
        let state = self.state(cx);
        let theme = Theme::for_appearance(window.appearance());
        let is_home = state.home == self.monitor;
        let viewport = window.viewport_size();
        let viewport = Pt::new(viewport.width.into(), viewport.height.into());
        let panel_bounds = state.panel_bounds(viewport).filter(|_| is_home);

        // Keep the monitor table in step with the real surface size.
        let monitor = self.monitor;
        self.shared.update(cx, |shared, _| {
            shared.monitors[monitor].size = viewport;
        });

        // In pass-through mode only the toolbox and its panel take the pointer.
        if state.drawing {
            window.set_input_region(None);
        } else if is_home {
            let mut region = vec![toolbox_bounds(state.toolbox)];
            region.extend(panel_bounds);
            window.set_input_region(Some(&region));
        } else {
            window.set_input_region(Some(&[]));
        }

        self.measure_text(window);
        let now = Instant::now();
        let shapes = self.shapes.clone();
        let selected = self.selected;
        let entity = cx.entity();
        let texts: Vec<Div> = self
            .shapes
            .iter()
            .enumerate()
            .filter_map(|(index, shape)| self.text_element(index, shape, now))
            .collect();

        div()
            .size_full()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key_down))
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    // A thin frame shows that the overlay is catching the mouse.
                    .when(state.drawing, |layer| {
                        layer.border_2().border_color(theme.accent)
                    })
                    .child(
                        canvas(
                            |_, _, _| {},
                            move |_, _, window, _| {
                                for shape in &shapes {
                                    paint::paint_shape(window, shape, now);
                                }
                                if let Some(shape) = selected.and_then(|i| shapes.get(i)) {
                                    paint::paint_selection(window, shape);
                                }

                                // Window-level listeners, so the toolbox keeps
                                // following the pointer outside its own bounds.
                                let moved = entity.clone();
                                window.on_mouse_event(
                                    move |event: &MouseMoveEvent, phase, _, cx| {
                                        if phase == DispatchPhase::Bubble {
                                            moved.update(cx, |this, cx| {
                                                this.drag_toolbox(
                                                    event.position,
                                                    event.dragging(),
                                                    cx,
                                                )
                                            });
                                        }
                                    },
                                );
                                let released = entity.clone();
                                window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                                    if phase == DispatchPhase::Bubble {
                                        released.update(cx, |this, cx| {
                                            this.drag_toolbox(event.position, false, cx)
                                        });
                                    }
                                });
                            },
                        )
                        .size_full(),
                    )
                    .children(texts)
                    .on_mouse_down(MouseButton::Left, cx.listener(Self::mouse_down))
                    .on_mouse_move(cx.listener(Self::mouse_move))
                    .on_mouse_up(MouseButton::Left, cx.listener(Self::mouse_up)),
            )
            .when(is_home, |root| root.child(self.toolbar(&state, theme, cx)))
            .when_some(panel_bounds, |root, bounds| {
                root.child(match state.panel {
                    Panel::Settings => self.settings_panel(bounds, &state, theme, cx),
                    _ => self.help_panel(bounds, theme),
                })
            })
    }
}

fn open_window(shared: Entity<Shared>, monitor: usize, display: Option<DisplayId>, cx: &mut App) {
    use gpui::layer_shell::{Anchor, KeyboardInteractivity, Layer, LayerShellOptions};
    use gpui::{WindowBackgroundAppearance, WindowKind, WindowOptions};

    cx.open_window(
        WindowOptions {
            titlebar: None,
            app_id: Some("pekpinne".to_string()),
            display_id: display,
            window_background: WindowBackgroundAppearance::Transparent,
            kind: WindowKind::LayerShell(LayerShellOptions {
                namespace: "pekpinne".to_string(),
                layer: Layer::Overlay,
                anchor: Anchor::TOP | Anchor::BOTTOM | Anchor::LEFT | Anchor::RIGHT,
                // Take the keyboard only when clicked, so that pass-through
                // mode leaves typing to the applications underneath.
                keyboard_interactivity: KeyboardInteractivity::OnDemand,
                ..Default::default()
            }),
            ..Default::default()
        },
        move |window, cx| {
            let overlay = cx.new(|cx| Overlay::new(shared, monitor, cx));
            // Follow the desktop when it switches between light and dark.
            window
                .observe_window_appearance(|window, _| window.refresh())
                .detach();
            let focus = overlay.read(cx).focus.clone();
            window.focus(&focus, cx);
            overlay
        },
    )
    .detach_and_log_err(cx);
}

/// Opens an overlay on every monitor that does not have one yet, and moves
/// the toolbox off a monitor that has gone away.
fn sync_monitors(shared: &Entity<Shared>, cx: &mut App) {
    let displays = cx.displays();
    let mut added = Vec::new();
    shared.update(cx, |shared, cx| {
        // Wayland reuses ids, so a monitor that left must stop claiming its
        // id, or the next one plugged in would get no overlay.
        for monitor in &mut shared.monitors {
            if let Some(id) = monitor.id
                && !displays.iter().any(|d| d.id() == id)
            {
                monitor.gone = true;
            }
        }
        for display in &displays {
            let id = display.id();
            let bounds = display.bounds();
            let known = shared
                .monitors
                .iter_mut()
                .find(|m| !m.gone && m.id == Some(id));
            if let Some(monitor) = known {
                // The layout may have changed.
                monitor.origin = pt(bounds.origin);
                continue;
            }
            shared.monitors.push(Monitor {
                id: Some(id),
                origin: pt(bounds.origin),
                size: Pt::new(bounds.size.width.into(), bounds.size.height.into()),
                gone: false,
            });
            added.push((shared.monitors.len() - 1, id));
        }

        if shared.monitors[shared.state.home].gone
            && let Some(home) = shared.monitors.iter().position(|m| !m.gone)
        {
            shared.state.home = home;
            shared.state.toolbox = Pt::new(MARGIN, MARGIN);
        }
        cx.notify();
    });
    for (monitor, id) in added {
        open_window(shared.clone(), monitor, Some(id), cx);
    }
}

/// Opens one overlay on every monitor, sharing one toolbox, and follows
/// `commands` from other invocations of the program.
pub fn open(commands: async_channel::Receiver<Command>, cx: &mut App) {
    let config = Config::load();
    let shared = cx.new(|_| Shared {
        state: State {
            tool: Tool::Arrow,
            drawing: true,
            panel: Panel::None,
            home: 0,
            toolbox: Pt::new(MARGIN, MARGIN),
            clear_epoch: 0,
            palette: config.palette(),
            slot: 0,
            edit_slot: 0,
            line_width: config.line_width,
            text_size: config.text_size,
            font: SharedString::from(config.font),
            fade: config.fade,
            fade_seconds: config.fade_seconds,
        },
        monitors: Vec::new(),
    });

    if cx.displays().is_empty() {
        // No monitor list: one overlay wherever the compositor puts it. Its
        // size is filled in on first render.
        shared.update(cx, |shared, _| {
            shared.monitors.push(Monitor {
                id: None,
                origin: Pt::new(0.0, 0.0),
                size: Pt::new(0.0, 0.0),
                gone: false,
            });
        });
        open_window(shared.clone(), 0, None, cx);
    } else {
        sync_monitors(&shared, cx);
    }

    // Monitors plugged in while running get an overlay too.
    let for_displays = shared.clone();
    cx.observe_displays(move |_, cx| sync_monitors(&for_displays, cx))
        .detach();

    cx.spawn(async move |cx| {
        while let Ok(command) = commands.recv().await {
            shared.update(cx, |shared, cx| shared.run(command, cx));
        }
    })
    .detach();
}
