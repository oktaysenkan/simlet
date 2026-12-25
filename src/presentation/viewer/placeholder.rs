use gpui_kit::*;

use super::{Status, Viewer};
use crate::presentation::{
    design::{
        components::{accent_button, icon, progress},
        theme::Theme,
        typography::{TEXT_BASE, TEXT_LG, TEXT_SM, Type},
    },
    macos::system,
};

fn title(text: &'static str) -> Div {
    div().ui_semibold(TEXT_LG).line_height(px(24.)).text_center().child(text)
}

fn detail(text: impl Into<SharedString>, theme: &'static Theme) -> Div {
    let text =
        div().max_w(px(280.)).ui_text(TEXT_SM).line_height(px(20.)).text_center().text_color(theme.ink_2).child(text.into());
    div().pt(px(4.)).child(text)
}

/// The space around the words is wider than the space between them, so they read as one.
fn action(button: Stateful<Div>) -> Div {
    div().pt(px(20.)).child(button)
}

impl Viewer {
    /// What the window shows while there is no picture.
    pub fn placeholder(&self, theme: &'static Theme, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let column = div().flex().flex_col().items_center().p(px(24.));
        let waiting = |step: &'static str| {
            let step = div().ui_medium(TEXT_BASE).child(step);
            div().flex().flex_col().items_center().gap(px(16.)).child(step).child(progress(theme, !system::reduced_motion()))
        };
        match &self.status {
            Status::Busy(step) => column.child(waiting(step)),
            Status::Live => column.child(waiting("Waiting for the screen")),
            Status::Failed(error) => {
                let label = if self.device.is_some() { "Try again" } else { "Choose a simulator" };
                let retry = accent_button("retry", theme).child(label).on_click(cx.listener(|this, _, window, cx| {
                    match this.device.clone() {
                        Some(device) => this.show(device, window, cx),
                        None => this.open_device_menu(window, cx),
                    }
                }));
                column.child(title("Couldn't show the simulator")).child(detail(error.to_string(), theme)).child(action(retry))
            }
            Status::Empty => {
                let choose = accent_button("choose", theme)
                    .child("Choose a simulator")
                    .on_click(cx.listener(|this, _, window, cx| this.open_device_menu(window, cx)));
                column
                    .child(div().pb(px(16.)).child(icon("phone", 40., theme.ink_3)))
                    .child(title("No simulator is running"))
                    .child(detail("Choose one and it starts here.", theme))
                    .child(action(choose))
            }
        }
    }
}
