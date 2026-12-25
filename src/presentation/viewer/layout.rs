use gpui_kit::*;

use crate::presentation::design::LIFT;

pub const TITLE_BAR: f32 = 44.;
/// The controls under the screen, with the gap on both sides of them.
pub const BOTTOM_BAR: f32 = 36. + 2. * LIFT;
/// Clear of the window's own buttons.
pub const PICKER_LEFT: f32 = 88.;

/// The window for a picture of `aspect`. The longer side stays as it is, so turning the
/// simulator does not grow the window.
pub fn window_for(aspect: f32, window: Size<Pixels>) -> Size<Pixels> {
    let around = size(px(2. * LIFT), px(TITLE_BAR + BOTTOM_BAR));
    let area = window - around;
    let long = area.width.max(area.height);
    let picture = if aspect < 1. { size(long * aspect, long) } else { size(long, long / aspect) };
    size((picture.width + around.width).round(), (picture.height + around.height).round())
}

#[cfg(test)]
mod tests {
    use gpui_kit::{px, size};

    use super::window_for;

    #[test]
    fn turning_twice_gives_the_same_window() {
        let portrait = window_for(0.5, size(px(400.), px(896.)));
        assert_eq!(portrait, size(px(416.), px(896.)));
        assert_eq!(window_for(0.5, window_for(2., portrait)), portrait);
    }
}
