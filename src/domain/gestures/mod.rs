//! Turns what the mouse and trackpad do into touches. At most one gesture holds the screen.

mod pinch;
mod press;
mod scroll;

use super::{
    touch::{Touch, TouchPhase},
    value_objects::screen_point::ScreenPoint,
};
use pinch::Pinch;
use press::Press;
use scroll::Scroll;

/// How far a trackpad gesture is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GesturePhase {
    Began,
    Changed,
    Ended,
}

#[derive(Default)]
pub struct Gestures {
    press: Option<Press>,
    pinch: Option<Pinch>,
    scroll: Option<Scroll>,
    /// The fingers left the trackpad: what still arrives is macOS's own momentum.
    coasting: bool,
    /// Where the pointer is while two fingers would be placed, to show them before the press.
    hovering: Option<ScreenPoint>,
}

impl Gestures {
    pub fn press(&mut self, at: ScreenPoint, with_two: bool) -> Vec<Touch> {
        let press = if with_two { Press::two(at) } else { Press::one(at) };
        self.press = Some(press);
        let lifted = [self.lift_scroll(), self.lift_pinch()];
        lifted.into_iter().flatten().chain([press.touch(TouchPhase::Start, at)]).collect()
    }

    /// `together` keeps two fingers' distance and moves both.
    pub fn drag(&mut self, to: ScreenPoint, together: bool) -> Option<Touch> {
        let press = self.press.as_mut()?;
        press.drag(to, together);
        Some(press.touch(TouchPhase::Move, to))
    }

    pub fn release(&mut self, at: ScreenPoint) -> Option<Touch> {
        Some(self.press.take()?.touch(TouchPhase::End, at))
    }

    /// Whether the fingers to show changed.
    pub fn hover(&mut self, at: Option<ScreenPoint>) -> bool {
        let changed = self.hovering != at;
        self.hovering = at;
        changed
    }

    pub fn pinch(&mut self, by: f64, at: ScreenPoint, phase: GesturePhase) -> Vec<Touch> {
        if self.press.is_some() {
            return Vec::new();
        }
        let mut touches: Vec<_> = self.lift_scroll().into_iter().collect();
        if by != 0. {
            let pinch = self.pinch.get_or_insert_with(|| {
                let pinch = Pinch::starting(at, by);
                touches.push(pinch.touch(TouchPhase::Start));
                pinch
            });
            pinch.spread_by(by);
            touches.push(pinch.touch(TouchPhase::Move));
        }
        if phase == GesturePhase::Ended {
            touches.extend(self.lift_pinch());
        }
        touches
    }

    /// `x` and `y` are how far to move, in screens.
    pub fn scroll(&mut self, x: f64, y: f64, at: ScreenPoint, phase: GesturePhase) -> Vec<Touch> {
        if self.press.is_some() || self.pinch.is_some() {
            return Vec::new();
        }
        let mut touches = Vec::new();
        match phase {
            GesturePhase::Began => self.coasting = false,
            // iOS adds its own momentum once the finger lifts, so macOS's is dropped.
            GesturePhase::Ended => {
                touches.extend(self.lift_scroll());
                self.coasting = true;
            }
            GesturePhase::Changed => {}
        }
        let still = x == 0. && y == 0.;
        if self.coasting || still {
            return touches;
        }
        let finger = self.scroll.get_or_insert_with(|| {
            let finger = Scroll::starting(at);
            touches.push(finger.touch(TouchPhase::Start));
            finger
        });
        finger.move_by(x, y);
        touches.push(finger.touch(TouchPhase::Move));
        if finger.ran_out_of_screen() {
            touches.extend(self.lift_scroll());
        }
        touches
    }

    /// Nothing scrolled for a while, so a mouse wheel is done and a new scroll may start.
    pub fn rest_scroll(&mut self) -> Option<Touch> {
        self.coasting = false;
        self.lift_scroll()
    }

    pub fn lift_pinch(&mut self) -> Option<Touch> {
        Some(self.pinch.take()?.touch(TouchPhase::End))
    }

    pub fn release_all(&mut self) -> Vec<Touch> {
        self.hovering = None;
        [self.lift_scroll(), self.lift_pinch(), self.release(ScreenPoint::CENTER)].into_iter().flatten().collect()
    }

    /// The fingers to show, which are only those that the pointer does not show itself.
    pub fn fingers(&self) -> Option<[ScreenPoint; 2]> {
        match self.press {
            Some(press) => press.pair(),
            None => self.hovering.and_then(|at| Press::two(at).pair()),
        }
    }

    fn lift_scroll(&mut self) -> Option<Touch> {
        Some(self.scroll.take()?.touch(TouchPhase::End))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::touch::Fingers;

    const AT: ScreenPoint = ScreenPoint::new(0.3, 0.4);

    fn phases(touches: &[Touch]) -> Vec<TouchPhase> {
        touches.iter().map(|touch| touch.phase).collect()
    }

    fn starts_at_bottom(touches: &[Touch]) -> bool {
        matches!(touches[0].fingers, Fingers::One { from_bottom_edge: true, .. })
    }

    #[test]
    fn a_click_is_one_finger_down_and_up() {
        let mut gestures = Gestures::default();
        assert_eq!(gestures.press(AT, false), [Touch::one(TouchPhase::Start, AT)]);
        assert_eq!(gestures.release(AT), Some(Touch::one(TouchPhase::End, AT)));
        assert_eq!(gestures.release(AT), None);
        assert_eq!(gestures.fingers(), None);
    }

    #[test]
    fn only_a_press_near_the_bottom_starts_the_swipe_home() {
        assert!(starts_at_bottom(&Gestures::default().press(ScreenPoint::new(0.5, 0.95), false)));
        assert!(!starts_at_bottom(&Gestures::default().press(ScreenPoint::new(0.5, 0.9), false)));
    }

    #[test]
    fn the_second_finger_mirrors_the_first() {
        let mut gestures = Gestures::default();
        gestures.press(AT, true);
        let to = ScreenPoint::new(0.25, 0.5);
        gestures.drag(to, false);
        assert_eq!(gestures.fingers(), Some([to, ScreenPoint::new(0.75, 0.5)]));
    }

    #[test]
    fn dragging_two_fingers_together_keeps_their_distance() {
        let mut gestures = Gestures::default();
        gestures.press(ScreenPoint::new(0.25, 0.5), true);
        gestures.drag(ScreenPoint::new(0.375, 0.5), true);
        assert_eq!(gestures.fingers(), Some([ScreenPoint::new(0.375, 0.5), ScreenPoint::new(0.875, 0.5)]));
    }

    #[test]
    fn a_pinch_lifts_when_it_ends() {
        let mut gestures = Gestures::default();
        assert_eq!(phases(&gestures.pinch(0.1, AT, GesturePhase::Began)), [TouchPhase::Start, TouchPhase::Move]);
        assert_eq!(phases(&gestures.pinch(0.1, AT, GesturePhase::Changed)), [TouchPhase::Move]);
        assert_eq!(phases(&gestures.pinch(0., AT, GesturePhase::Ended)), [TouchPhase::End]);
    }

    #[test]
    fn momentum_after_a_scroll_is_dropped_until_the_next_one() {
        let mut gestures = Gestures::default();
        gestures.scroll(0., 0.1, AT, GesturePhase::Began);
        assert_eq!(phases(&gestures.scroll(0., 0., AT, GesturePhase::Ended)), [TouchPhase::End]);
        assert!(gestures.scroll(0., 0.1, AT, GesturePhase::Changed).is_empty());
        assert_eq!(phases(&gestures.scroll(0., 0.1, AT, GesturePhase::Began)), [TouchPhase::Start, TouchPhase::Move]);
    }

    #[test]
    fn a_long_scroll_lifts_at_the_edge_and_starts_again() {
        let mut gestures = Gestures::default();
        let long = gestures.scroll(0., 0.9, AT, GesturePhase::Changed);
        assert_eq!(phases(&long), [TouchPhase::Start, TouchPhase::Move, TouchPhase::End]);
        assert_eq!(phases(&gestures.scroll(0., 0.1, AT, GesturePhase::Changed)), [TouchPhase::Start, TouchPhase::Move]);
    }

    #[test]
    fn a_press_takes_the_screen_from_a_scroll() {
        let mut gestures = Gestures::default();
        gestures.scroll(0., 0.1, AT, GesturePhase::Began);
        assert_eq!(phases(&gestures.press(AT, false)), [TouchPhase::End, TouchPhase::Start]);
        assert!(gestures.scroll(0., 0.1, AT, GesturePhase::Changed).is_empty());
    }

    #[test]
    fn releasing_everything_leaves_no_finger_down() {
        let mut gestures = Gestures::default();
        gestures.press(AT, true);
        assert_eq!(phases(&gestures.release_all()), [TouchPhase::End]);
        assert!(gestures.release_all().is_empty());
    }
}
