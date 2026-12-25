use std::time::Duration;

use gpui_kit::*;

use super::Viewer;
use crate::{
    domain::{gestures::GesturePhase, touch::Touch, value_objects::screen_point::ScreenPoint},
    presentation::macos::system,
};

type IsHeld = fn(&Modifiers) -> bool;

const SCROLL_REST: Duration = Duration::from_millis(100);
const PINCH_REST: Duration = Duration::from_millis(500);
/// Each modifier with its USB HID usage.
const MODIFIERS: [(IsHeld, u64); 3] = [(|m| m.control, 0xe0), (|m| m.shift, 0xe1), (|m| m.alt, 0xe2)];

fn gesture_phase(phase: TouchPhase) -> GesturePhase {
    match phase {
        TouchPhase::Started => GesturePhase::Began,
        TouchPhase::Moved => GesturePhase::Changed,
        TouchPhase::Ended | TouchPhase::Cancelled => GesturePhase::Ended,
    }
}

impl Viewer {
    fn point_at(&self, position: Point<Pixels>) -> ScreenPoint {
        let from_corner = position - self.picture.origin;
        let share = |part: Pixels, whole: Pixels| f64::from(part / whole).clamp(0., 1.);
        ScreenPoint::new(share(from_corner.x, self.picture.size.width), share(from_corner.y, self.picture.size.height))
    }

    fn send(&self, touches: impl IntoIterator<Item = Touch>) {
        if let Some(screen) = &self.screen {
            touches.into_iter().for_each(|touch| screen.touch(touch));
        }
    }

    pub fn mouse_down(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.focus(window, cx);
        let touches = self.gestures.press(self.point_at(event.position), event.modifiers.alt);
        self.send(touches);
        cx.notify();
    }

    pub fn mouse_moved(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        let at = self.point_at(event.position);
        let shows_fingers = event.modifiers.alt && self.picture.contains(&event.position);
        if self.gestures.hover(shows_fingers.then_some(at)) {
            cx.notify();
        }
        if event.pressed_button == Some(MouseButton::Left) {
            let touch = self.gestures.drag(at, event.modifiers.shift);
            self.send(touch);
            cx.notify();
        }
    }

    pub fn mouse_up(&mut self, event: &MouseUpEvent, cx: &mut Context<Self>) {
        let touch = self.gestures.release(self.point_at(event.position));
        self.send(touch);
        cx.notify();
    }

    pub fn hover_changed(&mut self, inside: &bool, _: &mut Window, cx: &mut Context<Self>) {
        if !inside && self.gestures.hover(None) {
            cx.notify();
        }
    }

    pub fn pinched(&mut self, event: &PinchEvent, window: &mut Window, cx: &mut Context<Self>) {
        let at = self.point_at(event.position);
        let touches = self.gestures.pinch(event.delta.into(), at, gesture_phase(event.phase));
        self.send(touches);
        self.pinch_rest = cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(PINCH_REST).await;
            let _ = this.update(cx, |this, _| {
                let touch = this.gestures.lift_pinch();
                this.send(touch);
            });
        });
    }

    pub fn scrolled(&mut self, event: &ScrollEvent, window: &mut Window, cx: &mut Context<Self>) {
        let delta = event.delta.pixel_delta(px(20.));
        let (x, y) = (delta.x / self.picture.size.width, delta.y / self.picture.size.height);
        let touches = self.gestures.scroll(x.into(), y.into(), self.point_at(event.position), gesture_phase(event.touch_phase));
        self.send(touches);
        self.scroll_rest = cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(SCROLL_REST).await;
            let _ = this.update(cx, |this, _| {
                let touch = this.gestures.rest_scroll();
                this.send(touch);
            });
        });
    }

    pub fn key_down(&mut self, event: &KeyDownEvent, _: &mut Window, _: &mut Context<Self>) {
        if let Some(usage) = system::current_key_usage().filter(|_| !event.keystroke.modifiers.platform) {
            self.set_key(usage, true);
        }
    }

    pub fn key_up(&mut self, _: &KeyUpEvent, _: &mut Window, _: &mut Context<Self>) {
        if let Some(usage) = system::current_key_usage() {
            self.set_key(usage, false);
        }
    }

    pub fn modifiers_changed(&mut self, event: &ModifiersChangedEvent, _: &mut Window, cx: &mut Context<Self>) {
        if !event.modifiers.alt && self.gestures.hover(None) {
            cx.notify();
        }
        for (held, usage) in MODIFIERS {
            self.set_key(usage, held(&event.modifiers));
        }
    }

    fn set_key(&mut self, usage: u64, down: bool) {
        let Some(screen) = &self.screen else { return };
        if self.keys.set(usage, down) {
            screen.key(usage, down);
        }
    }

    pub fn release_everything(&mut self) {
        let touches = self.gestures.release_all();
        self.send(touches);
        for usage in self.keys.take_all() {
            if let Some(screen) = &self.screen {
                screen.key(usage, false);
            }
        }
    }
}
