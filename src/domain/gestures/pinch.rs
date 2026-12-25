use crate::domain::{
    touch::{Touch, TouchPhase},
    value_objects::screen_point::ScreenPoint,
};

/// Two fingers a trackpad pinch holds on the screen, `spread` either side of `center`.
#[derive(Clone, Copy)]
pub struct Pinch {
    center: ScreenPoint,
    spread: f64,
}

impl Pinch {
    /// Leaves room to move in the direction the pinch begins.
    pub fn starting(at: ScreenPoint, by: f64) -> Self {
        Self { center: at.clamped(0.25..=0.75, 0.25..=0.75), spread: if by > 0. { 0.08 } else { 0.35 } }
    }

    pub fn spread_by(&mut self, by: f64) {
        self.spread = (self.spread * (1. + by)).clamp(0.03, 0.45);
    }

    pub fn touch(&self, phase: TouchPhase) -> Touch {
        let half = self.spread / 2.;
        let fingers = [self.center.moved(-self.spread, -half), self.center.moved(self.spread, half)];
        Touch::two(phase, fingers.map(|finger| finger.clamped(0.01..=0.99, 0.04..=0.92)))
    }
}
