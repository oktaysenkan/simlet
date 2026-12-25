use crate::domain::{
    touch::{Fingers, Touch, TouchPhase},
    value_objects::screen_point::ScreenPoint,
};

/// From here down, a press starts the swipe home instead of touching what is there.
const HOME_BAND: f64 = 0.93;

/// What the held mouse button is doing.
#[derive(Clone, Copy)]
pub enum Press {
    One {
        from_bottom_edge: bool,
    },
    /// The other finger mirrors the pointer around `center`.
    Two {
        center: ScreenPoint,
        pointer: ScreenPoint,
    },
}

impl Press {
    pub fn one(at: ScreenPoint) -> Self {
        Self::One { from_bottom_edge: at.y >= HOME_BAND }
    }

    pub fn two(at: ScreenPoint) -> Self {
        Self::Two { center: ScreenPoint::CENTER, pointer: at }
    }

    pub fn drag(&mut self, to: ScreenPoint, together: bool) {
        let Self::Two { center, pointer } = self else { return };
        if together {
            *center = center.moved(to.x - pointer.x, to.y - pointer.y);
        }
        *pointer = to;
    }

    pub fn touch(&self, phase: TouchPhase, at: ScreenPoint) -> Touch {
        match *self {
            Self::One { from_bottom_edge } => Touch { phase, fingers: Fingers::One { at, from_bottom_edge } },
            Self::Two { center, .. } => Touch::two(phase, [at, at.mirrored(center)]),
        }
    }

    pub fn pair(&self) -> Option<[ScreenPoint; 2]> {
        match *self {
            Self::One { .. } => None,
            Self::Two { center, pointer } => Some([pointer, pointer.mirrored(center)]),
        }
    }
}
