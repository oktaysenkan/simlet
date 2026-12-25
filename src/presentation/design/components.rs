use std::time::Duration;

use gpui_kit::{component::animation::cubic_bezier, *};

use super::{
    theme::Theme,
    typography::{TEXT_SM, Type},
};

const CONTROL: f32 = 32.;
const PROGRESS_LOOP: Duration = Duration::from_millis(1400);

pub fn icon(name: &str, size: f32, color: Hsla) -> Svg {
    svg().path(format!("deui/{name}.svg")).size(px(size)).flex_none().text_color(color)
}

/// `Button variant="solid" tone="accent"`.
pub fn accent_button(id: &'static str, theme: &'static Theme) -> Stateful<Div> {
    pressable(id, theme.hover)
        .h(px(CONTROL))
        .px(px(16.))
        .gap(px(8.))
        .ui_medium(TEXT_SM)
        .bg(theme.accent)
        .text_color(theme.on_accent)
}

/// The hover wash lies over the button's own ground, as deui's `after:` layer does.
fn pressable(id: &'static str, wash: Hsla) -> Stateful<Div> {
    div()
        .id(id)
        .group(id)
        .relative()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded_full()
        .cursor_default()
        .active(|style| style.opacity(0.7))
        .child(div().absolute().inset_0().rounded_full().group_hover(id, move |style| style.bg(wash)))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
}

/// `Progress` with no value.
pub fn progress(theme: &'static Theme, animate: bool) -> impl IntoElement {
    let bar = div().absolute().top_0().bottom_0().rounded_full().bg(theme.accent);
    div().relative().w(px(160.)).h(px(4.)).rounded_full().overflow_hidden().bg(theme.track).child(if animate {
        bar.w(relative(0.4))
            .with_animation(
                "run",
                Animation::new(PROGRESS_LOOP).repeat().with_easing(cubic_bezier(0.215, 0.61, 0.355, 1.)),
                |bar, t| bar.left(relative(t * 1.4 - 0.4)),
            )
            .into_any_element()
    } else {
        bar.w_full().into_any_element()
    })
}
