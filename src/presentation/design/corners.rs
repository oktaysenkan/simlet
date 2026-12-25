use gpui_kit::*;

/// Covers a square picture's corners with the ground behind it: GPUI cannot round a surface.
pub fn paint_corners(bounds: Bounds<Pixels>, radius: Pixels, ground: Hsla, window: &mut Window) {
    // How far a cubic's handles reach to follow a quarter circle.
    const HANDLE: f32 = 0.552_284_8;
    for (corner, across, down) in [
        (bounds.origin, 1., 1.),
        (bounds.top_right(), -1., 1.),
        (bounds.bottom_left(), 1., -1.),
        (bounds.bottom_right(), -1., -1.),
    ] {
        let at = |x: f32, y: f32| point(corner.x + radius * (x * across), corner.y + radius * (y * down));
        // Reaches a pixel outside so no edge of the picture shows through.
        let out = -1. / f32::from(radius);
        let mut path = PathBuilder::fill();
        path.move_to(at(out, out));
        path.line_to(at(1., out));
        path.line_to(at(1., 0.));
        path.cubic_bezier_to(at(0., 1.), at(1. - HANDLE, 0.), at(0., 1. - HANDLE));
        path.line_to(at(out, 1.));
        path.close();
        if let Ok(path) = path.build() {
            window.paint_path(path, ground);
        }
    }
}
