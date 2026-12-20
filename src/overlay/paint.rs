//! Painting figures and the selection decoration on the canvas.

use std::time::Instant;

use gpui::{
    BorderStyle, Bounds, LineCap, LineJoin, PathBuilder, PathStyle, Pixels, Point, Rgba,
    StrokeOptions, Window, point, px, quad, rgb, size, transparent_black,
};

use crate::shape::{Kind, Pt, Shape};

const HANDLE_SIZE: f32 = 10.0;

pub(super) fn pt(p: Point<Pixels>) -> Pt {
    Pt::new(p.x.into(), p.y.into())
}

pub(super) fn at(p: Pt) -> Point<Pixels> {
    point(px(p.x), px(p.y))
}

fn stroke(width: f32) -> PathBuilder {
    PathBuilder::stroke(px(width)).with_style(PathStyle::Stroke(StrokeOptions {
        line_width: width,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Default::default()
    }))
}

fn paint(window: &mut Window, builder: PathBuilder, color: Rgba) {
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
}

pub(super) fn paint_shape(window: &mut Window, shape: &Shape, now: Instant) {
    let color = Rgba {
        a: shape.opacity_at(now),
        ..rgb(shape.color)
    };
    match &shape.kind {
        // Text is laid out as an element, see `Overlay::text_element`.
        Kind::Text { .. } => {}
        Kind::Stroke(points) => match points.as_slice() {
            [] => {}
            [dot] => {
                let r = shape.width / 2.0;
                let bounds = Bounds::new(
                    at(Pt::new(dot.x - r, dot.y - r)),
                    size(px(shape.width), px(shape.width)),
                );
                window.paint_quad(quad(
                    bounds,
                    px(r),
                    color,
                    px(0.),
                    transparent_black(),
                    BorderStyle::default(),
                ));
            }
            [first, rest @ ..] => {
                let mut builder = stroke(shape.width);
                builder.move_to(at(*first));
                for p in rest {
                    builder.line_to(at(*p));
                }
                paint(window, builder, color);
            }
        },
        Kind::Rect { a, b } => {
            let mut builder = stroke(shape.width);
            builder.move_to(at(*a));
            builder.line_to(at(Pt::new(b.x, a.y)));
            builder.line_to(at(*b));
            builder.line_to(at(Pt::new(a.x, b.y)));
            builder.close();
            paint(window, builder, color);
        }
        Kind::Ellipse { a, b } => {
            let (cx, cy) = ((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
            let (rx, ry) = ((a.x - b.x).abs() / 2.0, (a.y - b.y).abs() / 2.0);
            if rx < 0.5 || ry < 0.5 {
                return;
            }
            let radii = point(px(rx), px(ry));
            let (right, left) = (at(Pt::new(cx + rx, cy)), at(Pt::new(cx - rx, cy)));
            let mut builder = stroke(shape.width);
            builder.move_to(right);
            builder.arc_to(radii, px(0.), false, false, left);
            builder.arc_to(radii, px(0.), false, false, right);
            builder.close();
            paint(window, builder, color);
        }
        Kind::Arrow { from, to } => {
            let length = from.distance(*to);
            if length < 1.0 {
                return;
            }
            let (ux, uy) = ((to.x - from.x) / length, (to.y - from.y) / length);
            // The head is as wide as it is long, and grows with the line.
            let head = (24.0 + shape.width * 6.0).min(length);
            let base = Pt::new(to.x - ux * head, to.y - uy * head);
            let half = head * 0.5;

            let mut shaft = stroke(shape.width);
            shaft.move_to(at(*from));
            shaft.line_to(at(base));
            paint(window, shaft, color);

            let mut tip = PathBuilder::fill();
            tip.add_polygon(
                &[
                    at(*to),
                    at(Pt::new(base.x - uy * half, base.y + ux * half)),
                    at(Pt::new(base.x + uy * half, base.y - ux * half)),
                ],
                true,
            );
            paint(window, tip, color);
        }
    }
}

pub(super) fn paint_selection(window: &mut Window, shape: &Shape) {
    let accent = rgb(0x3b82f6);
    let handles = shape.handles();

    if handles.is_empty() {
        // Freehand lines and text have no handles; outline them instead.
        let (min, max) = shape.bounds();
        let pad = match shape.kind {
            Kind::Text { .. } => 4.0,
            _ => shape.width / 2.0 + 4.0,
        };
        let bounds = Bounds::new(
            at(Pt::new(min.x - pad, min.y - pad)),
            size(px(max.x - min.x + 2.0 * pad), px(max.y - min.y + 2.0 * pad)),
        );
        window.paint_quad(quad(
            bounds,
            px(2.),
            transparent_black(),
            px(1.),
            accent,
            BorderStyle::Dashed,
        ));
    }

    let half = HANDLE_SIZE / 2.0;
    for handle in handles {
        let bounds = Bounds::new(
            at(Pt::new(handle.x - half, handle.y - half)),
            size(px(HANDLE_SIZE), px(HANDLE_SIZE)),
        );
        window.paint_quad(quad(
            bounds,
            px(2.),
            rgb(0xffffff),
            px(2.),
            accent,
            BorderStyle::default(),
        ));
    }
}
