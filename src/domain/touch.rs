use super::value_objects::screen_point::ScreenPoint;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TouchPhase {
    Start,
    Move,
    End,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fingers {
    /// iOS only starts the swipe home from a touch that says it began at the bottom edge.
    One {
        at: ScreenPoint,
        from_bottom_edge: bool,
    },
    Two(ScreenPoint, ScreenPoint),
}

/// One step of what fingers do on the picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Touch {
    pub phase: TouchPhase,
    pub fingers: Fingers,
}

impl Touch {
    pub fn one(phase: TouchPhase, at: ScreenPoint) -> Self {
        Self { phase, fingers: Fingers::One { at, from_bottom_edge: false } }
    }

    pub fn two(phase: TouchPhase, [one, two]: [ScreenPoint; 2]) -> Self {
        Self { phase, fingers: Fingers::Two(one, two) }
    }
}
