//! The "viewfinder": brackets on the four corners of a rectangle.

use egui::epaint::{PathShape, PathStroke};
use egui::{Color32, Painter, Pos2, Rect, Stroke, pos2, vec2};

const WIDTH: f32 = 3.0;
const STEPS: u8 = 6;

/// Brackets with arms `arm` long, bent with `radius`, just inside `rect`.
pub fn corner_brackets(painter: &Painter, rect: Rect, color: Color32, arm: f32, radius: f32) {
    let rect = rect.shrink(WIDTH / 2.0);
    let corners = [
        (rect.left_top(), vec2(1.0, 1.0)),
        (rect.right_top(), vec2(-1.0, 1.0)),
        (rect.left_bottom(), vec2(1.0, -1.0)),
        (rect.right_bottom(), vec2(-1.0, -1.0)),
    ];
    for (corner, inward) in corners {
        let points = bracket(corner, inward.x, inward.y, arm, radius);
        let stroke: PathStroke = Stroke::new(WIDTH, color).into();
        painter.add(PathShape::line(points, stroke));
    }
}

/// From the end of the vertical arm around the bend to the end of the horizontal one.
fn bracket(corner: Pos2, dx: f32, dy: f32, arm: f32, radius: f32) -> Vec<Pos2> {
    let centre = corner + vec2(dx * radius, dy * radius);
    let mut points = vec![pos2(corner.x, corner.y + dy * arm)];
    for step in 0..=STEPS {
        let angle = f32::from(step) / f32::from(STEPS) * std::f32::consts::FRAC_PI_2;
        points.push(centre - vec2(dx * radius * angle.cos(), dy * radius * angle.sin()));
    }
    points.push(pos2(corner.x + dx * arm, corner.y));
    points
}
