//! The figures that can be drawn, and the geometry needed to edit them.
//!
//! Everything here is plain `f32` maths with no dependency on the UI toolkit,
//! so it can be unit tested.

use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pt {
    pub x: f32,
    pub y: f32,
}

impl Pt {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub fn distance(self, other: Pt) -> f32 {
        (self.x - other.x).hypot(self.y - other.y)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    /// A freehand line.
    Stroke(Vec<Pt>),
    /// An ellipse inscribed in the rectangle spanned by two opposite corners.
    Ellipse { a: Pt, b: Pt },
    /// A rectangle spanned by two opposite corners.
    Rect { a: Pt, b: Pt },
    /// An arrow pointing at `to`.
    Arrow { from: Pt, to: Pt },
    /// One line of text whose top-left corner is `at`.
    Text {
        at: Pt,
        text: String,
        /// Text height in pixels.
        size: f32,
        /// Font family; empty means the system default.
        font: String,
        /// Width in pixels as measured by the text system, or 0 if not yet
        /// measured.
        measured: f32,
    },
}

/// Line height of text, as a multiple of its size.
pub const TEXT_LINE_HEIGHT: f32 = 1.3;

/// How long a fading figure takes to disappear at the end of its life.
const FADE_OUT: Duration = Duration::from_secs(1);

/// The bottom-right corner of a text figure. Uses the measured width when
/// there is one, and an estimate from the character count otherwise.
fn text_extent(at: Pt, text: &str, size: f32, measured: f32) -> Pt {
    let width = if measured > 0.0 {
        measured
    } else {
        text.chars().count().max(1) as f32 * size * 0.55
    };
    Pt::new(at.x + width.max(size * 0.5), at.y + size * TEXT_LINE_HEIGHT)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Shape {
    pub kind: Kind,
    /// Colour as `0xRRGGBB`.
    pub color: u32,
    pub width: f32,
    /// 1.0 is opaque. The highlighter uses less.
    pub opacity: f32,
    /// When set, the figure fades out and is removed at this time.
    pub expires: Option<Instant>,
}

impl Shape {
    /// Opacity at `now`, including the fade-out before it expires.
    pub fn opacity_at(&self, now: Instant) -> f32 {
        let fade = match self.expires {
            Some(expires) => {
                let left = expires.saturating_duration_since(now);
                (left.as_secs_f32() / FADE_OUT.as_secs_f32()).min(1.0)
            }
            None => 1.0,
        };
        self.opacity * fade
    }

    pub fn is_expired(&self, now: Instant) -> bool {
        self.expires.is_some_and(|expires| expires <= now)
    }

    /// Whether `p` is on the figure's outline, within `tolerance` pixels.
    pub fn hit(&self, p: Pt, tolerance: f32) -> bool {
        let reach = tolerance + self.width / 2.0;
        match &self.kind {
            Kind::Stroke(points) => match points.as_slice() {
                [] => false,
                [only] => only.distance(p) <= reach,
                _ => points
                    .windows(2)
                    .any(|w| distance_to_segment(p, w[0], w[1]) <= reach),
            },
            Kind::Arrow { from, to } => distance_to_segment(p, *from, *to) <= reach,
            Kind::Rect { a, b } => {
                let (c, d) = (Pt::new(b.x, a.y), Pt::new(a.x, b.y));
                [(*a, c), (c, *b), (*b, d), (d, *a)]
                    .iter()
                    .any(|(from, to)| distance_to_segment(p, *from, *to) <= reach)
            }
            Kind::Text {
                at,
                text,
                size,
                measured,
                ..
            } => {
                let end = text_extent(*at, text, *size, *measured);
                (at.x - tolerance..=end.x + tolerance).contains(&p.x)
                    && (at.y - tolerance..=end.y + tolerance).contains(&p.y)
            }
            Kind::Ellipse { a, b } => {
                let (cx, cy) = ((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
                let (rx, ry) = ((a.x - b.x).abs() / 2.0, (a.y - b.y).abs() / 2.0);
                if rx < 1.0 || ry < 1.0 {
                    return distance_to_segment(p, *a, *b) <= reach;
                }
                // Approximate distance to the outline: how far the point is
                // from the unit circle after normalising, scaled back up.
                let d = ((p.x - cx) / rx).hypot((p.y - cy) / ry);
                (d - 1.0).abs() * rx.min(ry) <= reach
            }
        }
    }

    pub fn translate(&mut self, dx: f32, dy: f32) {
        let shift = |p: &mut Pt| {
            p.x += dx;
            p.y += dy;
        };
        match &mut self.kind {
            Kind::Stroke(points) => points.iter_mut().for_each(shift),
            Kind::Ellipse { a, b } | Kind::Rect { a, b } => {
                shift(a);
                shift(b);
            }
            Kind::Arrow { from, to } => {
                shift(from);
                shift(to);
            }
            Kind::Text { at, .. } => shift(at),
        }
    }

    /// The points the user can drag to reshape the figure.
    pub fn handles(&self) -> Vec<Pt> {
        match &self.kind {
            Kind::Stroke(_) | Kind::Text { .. } => Vec::new(),
            Kind::Ellipse { a, b } | Kind::Rect { a, b } => {
                vec![*a, Pt::new(b.x, a.y), *b, Pt::new(a.x, b.y)]
            }
            Kind::Arrow { from, to } => vec![*from, *to],
        }
    }

    /// Moves the handle with the given index (as returned by [`handles`]).
    ///
    /// [`handles`]: Shape::handles
    pub fn move_handle(&mut self, index: usize, p: Pt) {
        match &mut self.kind {
            Kind::Stroke(_) | Kind::Text { .. } => {}
            Kind::Ellipse { a, b } | Kind::Rect { a, b } => match index {
                0 => *a = p,
                1 => {
                    b.x = p.x;
                    a.y = p.y;
                }
                2 => *b = p,
                _ => {
                    a.x = p.x;
                    b.y = p.y;
                }
            },
            Kind::Arrow { from, to } => {
                if index == 0 {
                    *from = p;
                } else {
                    *to = p;
                }
            }
        }
    }

    /// Top-left and bottom-right corners of the bounding box.
    pub fn bounds(&self) -> (Pt, Pt) {
        let points: Vec<Pt> = match &self.kind {
            Kind::Stroke(points) => points.clone(),
            Kind::Ellipse { a, b } | Kind::Rect { a, b } => vec![*a, *b],
            Kind::Arrow { from, to } => vec![*from, *to],
            Kind::Text {
                at,
                text,
                size,
                measured,
                ..
            } => vec![*at, text_extent(*at, text, *size, *measured)],
        };
        let mut min = Pt::new(f32::MAX, f32::MAX);
        let mut max = Pt::new(f32::MIN, f32::MIN);
        for p in points {
            min.x = min.x.min(p.x);
            min.y = min.y.min(p.y);
            max.x = max.x.max(p.x);
            max.y = max.y.max(p.y);
        }
        (min, max)
    }

    /// True for figures too small to be worth keeping, such as a stray click.
    pub fn is_degenerate(&self) -> bool {
        let (min, max) = self.bounds();
        match &self.kind {
            // A single dot is a legitimate freehand mark.
            Kind::Stroke(points) => points.is_empty(),
            Kind::Text { text, .. } => text.trim().is_empty(),
            _ => min.distance(max) < 4.0,
        }
    }
}

fn distance_to_segment(p: Pt, a: Pt, b: Pt) -> f32 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let len_sq = dx * dx + dy * dy;
    if len_sq == 0.0 {
        return p.distance(a);
    }
    let t = (((p.x - a.x) * dx + (p.y - a.y) * dy) / len_sq).clamp(0.0, 1.0);
    p.distance(Pt::new(a.x + t * dx, a.y + t * dy))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shape(kind: Kind) -> Shape {
        Shape {
            kind,
            color: 0xff0000,
            width: 4.0,
            opacity: 1.0,
            expires: None,
        }
    }

    #[test]
    fn arrow_hit_is_along_the_shaft_only() {
        let arrow = shape(Kind::Arrow {
            from: Pt::new(0.0, 0.0),
            to: Pt::new(100.0, 0.0),
        });
        assert!(arrow.hit(Pt::new(50.0, 3.0), 4.0));
        assert!(!arrow.hit(Pt::new(50.0, 20.0), 4.0));
        assert!(!arrow.hit(Pt::new(120.0, 0.0), 4.0));
    }

    #[test]
    fn ellipse_hit_is_on_the_outline_not_inside() {
        let ellipse = shape(Kind::Ellipse {
            a: Pt::new(0.0, 0.0),
            b: Pt::new(200.0, 100.0),
        });
        assert!(ellipse.hit(Pt::new(200.0, 50.0), 4.0));
        assert!(ellipse.hit(Pt::new(100.0, 0.0), 4.0));
        assert!(!ellipse.hit(Pt::new(100.0, 50.0), 4.0));
    }

    #[test]
    fn ellipse_hit_works_when_drawn_right_to_left() {
        let ellipse = shape(Kind::Ellipse {
            a: Pt::new(200.0, 100.0),
            b: Pt::new(0.0, 0.0),
        });
        assert!(ellipse.hit(Pt::new(0.0, 50.0), 4.0));
    }

    #[test]
    fn moving_an_ellipse_corner_keeps_the_opposite_corner() {
        let mut ellipse = shape(Kind::Ellipse {
            a: Pt::new(0.0, 0.0),
            b: Pt::new(10.0, 10.0),
        });
        ellipse.move_handle(1, Pt::new(30.0, -5.0));
        assert_eq!(ellipse.handles()[1], Pt::new(30.0, -5.0));
        assert_eq!(ellipse.handles()[3], Pt::new(0.0, 10.0));
    }

    #[test]
    fn moving_arrow_handles_moves_the_right_end() {
        let mut arrow = shape(Kind::Arrow {
            from: Pt::new(0.0, 0.0),
            to: Pt::new(10.0, 10.0),
        });
        arrow.move_handle(1, Pt::new(50.0, 60.0));
        assert_eq!(
            arrow.kind,
            Kind::Arrow {
                from: Pt::new(0.0, 0.0),
                to: Pt::new(50.0, 60.0)
            }
        );
    }

    #[test]
    fn text_is_hit_inside_its_box_and_empty_text_is_degenerate() {
        let text = |text: &str| {
            shape(Kind::Text {
                at: Pt::new(100.0, 100.0),
                text: text.to_string(),
                size: 20.0,
                font: String::new(),
                measured: 0.0,
            })
        };
        assert!(text("hello").hit(Pt::new(120.0, 110.0), 4.0));
        assert!(!text("hello").hit(Pt::new(300.0, 110.0), 4.0));
        assert!(text("  ").is_degenerate());
        assert!(!text("hi").is_degenerate());
    }

    #[test]
    fn rect_hit_is_on_the_outline_not_inside() {
        let rect = shape(Kind::Rect {
            a: Pt::new(0.0, 0.0),
            b: Pt::new(100.0, 50.0),
        });
        assert!(rect.hit(Pt::new(50.0, 0.0), 4.0));
        assert!(rect.hit(Pt::new(100.0, 25.0), 4.0));
        assert!(!rect.hit(Pt::new(50.0, 25.0), 4.0));
    }

    #[test]
    fn measured_text_width_replaces_the_estimate() {
        let text = shape(Kind::Text {
            at: Pt::new(0.0, 0.0),
            text: "iiii".to_string(),
            size: 20.0,
            font: String::new(),
            measured: 20.0,
        });
        assert!(text.hit(Pt::new(15.0, 10.0), 0.0));
        assert!(!text.hit(Pt::new(35.0, 10.0), 0.0));
    }

    #[test]
    fn fading_figures_dim_in_their_last_second_and_then_expire() {
        let now = Instant::now();
        let mut fading = shape(Kind::Stroke(vec![Pt::new(0.0, 0.0)]));
        assert_eq!(fading.opacity_at(now), 1.0);
        assert!(!fading.is_expired(now));

        fading.expires = Some(now + Duration::from_secs(5));
        assert_eq!(fading.opacity_at(now), 1.0);
        let half = fading.opacity_at(now + Duration::from_millis(4500));
        assert!((half - 0.5).abs() < 0.01);
        assert!(fading.is_expired(now + Duration::from_secs(5)));
    }

    #[test]
    fn translate_moves_every_point() {
        let mut stroke = shape(Kind::Stroke(vec![Pt::new(1.0, 1.0), Pt::new(2.0, 3.0)]));
        stroke.translate(10.0, -1.0);
        assert_eq!(
            stroke.kind,
            Kind::Stroke(vec![Pt::new(11.0, 0.0), Pt::new(12.0, 2.0)])
        );
    }

    #[test]
    fn a_click_without_drag_is_degenerate_for_arrows_but_not_strokes() {
        let p = Pt::new(5.0, 5.0);
        assert!(shape(Kind::Arrow { from: p, to: p }).is_degenerate());
        assert!(!shape(Kind::Stroke(vec![p])).is_degenerate());
    }
}
