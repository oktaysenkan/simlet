use gpui_kit::{prelude::FluentBuilder as _, *};

use super::{Viewer, connection::aspect};
use crate::{
    application::ports::screen::Frame,
    domain::value_objects::screen_point::ScreenPoint,
    presentation::design::{corners::paint_corners, theme::Theme},
};

const FINGER: f32 = 22.;
const PHONE_RADIUS: f32 = 0.12;
const TABLET_RADIUS: f32 = 0.03;

/// The radius of the screen's corners, of its shorter side.
pub fn corner_share(aspect: f32) -> f32 {
    let is_tablet = aspect.min(1. / aspect) > 0.6;
    if is_tablet { TABLET_RADIUS } else { PHONE_RADIUS }
}

fn corner_radius(picture: Size<Pixels>) -> Pixels {
    picture.width.min(picture.height) * corner_share(picture.width / picture.height)
}

fn finger(at: ScreenPoint, theme: &'static Theme) -> Div {
    div()
        .absolute()
        .left(relative(at.x as f32))
        .top(relative(at.y as f32))
        .size(px(FINGER))
        .ml(px(-FINGER / 2.))
        .mt(px(-FINGER / 2.))
        .rounded_full()
        .bg(theme.glass_tint)
        .border_1()
        .border_color(theme.glass_edge)
        .shadow(theme.shadow_float())
}

impl Viewer {
    pub fn screen(&self, frame: Frame, theme: &'static Theme, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let aspect = aspect(&frame);
        let fingers = self.gestures.fingers().into_iter().flatten().map(|at| finger(at, theme));
        div()
            .id("screen")
            .relative()
            .aspect_ratio(aspect)
            .when(aspect < 1., |screen| screen.h_full())
            .when(aspect >= 1., |screen| screen.w_full())
            .on_mouse_down(MouseButton::Left, cx.listener(Self::mouse_down))
            .on_scroll(cx.listener(Self::scrolled))
            .on_pinch(cx.listener(Self::pinched))
            .on_hover(cx.listener(Self::hover_changed))
            .child(self.picture(frame, theme, cx))
            .children(fingers)
    }

    fn picture(&self, frame: Frame, theme: &'static Theme, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let docked = self.docked;
        let viewer = cx.entity();
        let measured = viewer.clone();
        canvas(
            move |bounds, _, cx| measured.update(cx, |this, _| this.picture = bounds),
            move |bounds, _, window, cx| {
                window.paint_surface(bounds, frame.image.clone());
                // The docked window rounds itself.
                if !docked {
                    paint_corners(bounds, corner_radius(bounds.size), theme.canvas, window);
                }
                viewer.update(cx, |this, _| {
                    if let Some(latency) = &mut this.latency {
                        latency.add(frame.changed_at.elapsed());
                    }
                });
                listen_beyond_the_screen(viewer, window);
            },
        )
        .size_full()
    }
}

/// Listens on the window, so a drag that leaves the screen still ends.
fn listen_beyond_the_screen(viewer: Entity<Viewer>, window: &mut Window) {
    let moved = viewer.clone();
    window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
        if phase.bubble() {
            moved.update(cx, |this, cx| this.mouse_moved(event, cx));
        }
    });
    window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
        if phase.bubble() && event.button == MouseButton::Left {
            viewer.update(cx, |this, cx| this.mouse_up(event, cx));
        }
    });
}
