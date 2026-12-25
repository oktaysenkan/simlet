use std::ops::RangeInclusive;

/// A place on the picture: 0...1 from its top left corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScreenPoint {
    pub x: f64,
    pub y: f64,
}

impl ScreenPoint {
    pub const CENTER: Self = Self::new(0.5, 0.5);

    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub fn clamped(self, x: RangeInclusive<f64>, y: RangeInclusive<f64>) -> Self {
        Self::new(self.x.clamp(*x.start(), *x.end()), self.y.clamp(*y.start(), *y.end()))
    }

    pub fn moved(self, x: f64, y: f64) -> Self {
        Self::new(self.x + x, self.y + y)
    }

    pub fn mirrored(self, around: Self) -> Self {
        Self::new(2. * around.x - self.x, 2. * around.y - self.y).clamped(0.0..=1.0, 0.0..=1.0)
    }
}
