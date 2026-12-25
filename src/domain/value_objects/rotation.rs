use super::screen_point::ScreenPoint;

/// How the picture is turned from the panel, which itself always stays upright.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Rotation {
    #[default]
    Upright,
    Clockwise,
    UpsideDown,
    CounterClockwise,
}

/// An edge of the panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    Top,
    Left,
    Bottom,
    Right,
}

impl Rotation {
    pub fn from_quarter_turns(turns: u32) -> Self {
        match turns % 4 {
            1 => Self::Clockwise,
            2 => Self::UpsideDown,
            3 => Self::CounterClockwise,
            _ => Self::Upright,
        }
    }

    /// Where on the panel a point of the picture is.
    pub fn on_panel(self, ScreenPoint { x, y }: ScreenPoint) -> ScreenPoint {
        match self {
            Self::Upright => ScreenPoint::new(x, y),
            Self::Clockwise => ScreenPoint::new(y, 1. - x),
            Self::UpsideDown => ScreenPoint::new(1. - x, 1. - y),
            Self::CounterClockwise => ScreenPoint::new(1. - y, x),
        }
    }

    /// The panel's edge that is at the bottom of the picture.
    pub fn bottom_edge(self) -> Edge {
        match self {
            Self::Upright => Edge::Bottom,
            Self::Clockwise => Edge::Right,
            Self::UpsideDown => Edge::Top,
            Self::CounterClockwise => Edge::Left,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Rotation; 4] = [Rotation::Upright, Rotation::Clockwise, Rotation::UpsideDown, Rotation::CounterClockwise];

    #[test]
    fn the_top_left_of_the_picture_is_a_different_panel_corner_each_turn() {
        let corners = ALL.map(|rotation| rotation.on_panel(ScreenPoint::new(0., 0.)));
        assert_eq!(corners, [(0., 0.), (0., 1.), (1., 1.), (1., 0.)].map(|(x, y)| ScreenPoint::new(x, y)));
    }

    #[test]
    fn the_bottom_of_the_picture_lies_on_its_bottom_edge() {
        for rotation in ALL {
            let ScreenPoint { x, y } = rotation.on_panel(ScreenPoint::new(0.5, 1.));
            let edge = match (x, y) {
                (0.5, 0.) => Edge::Top,
                (0., 0.5) => Edge::Left,
                (0.5, 1.) => Edge::Bottom,
                (1., 0.5) => Edge::Right,
                other => panic!("{other:?} is not on an edge"),
            };
            assert_eq!(rotation.bottom_edge(), edge);
        }
    }
}
