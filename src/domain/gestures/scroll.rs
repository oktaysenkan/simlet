use std::ops::RangeInclusive;

use crate::domain::{
    touch::{Touch, TouchPhase},
    value_objects::screen_point::ScreenPoint,
};

/// Short of the edges, where iOS would start a system swipe.
const ACROSS: RangeInclusive<f64> = 0.01..=0.99;
const DOWN: RangeInclusive<f64> = 0.04..=0.96;

/// A finger that scrolling holds on the screen.
#[derive(Clone, Copy)]
pub struct Scroll {
    finger: ScreenPoint,
}

impl Scroll {
    pub fn starting(at: ScreenPoint) -> Self {
        Self { finger: at.clamped(0.05..=0.95, 0.08..=0.92) }
    }

    pub fn move_by(&mut self, x: f64, y: f64) {
        self.finger = self.finger.moved(x, y);
    }

    pub fn touch(&self, phase: TouchPhase) -> Touch {
        Touch::one(phase, self.finger.clamped(ACROSS, DOWN))
    }

    pub fn ran_out_of_screen(&self) -> bool {
        !ACROSS.contains(&self.finger.x) || !DOWN.contains(&self.finger.y)
    }
}
