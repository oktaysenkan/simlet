//! The window's view: one simulator's screen, and the controls around it.

mod commands;
mod connection;
mod docking;
mod input;
mod latency;
pub mod layout;
mod placeholder;
mod screen;

use futures::StreamExt;
use gpui_kit::{prelude::FluentBuilder as _, *};

use self::latency::Latency;
use super::{
    actions::{ChooseDevice, Home, ShowDevice},
    app::Options,
    design::{
        LIFT,
        theme::Theme,
        typography::{TEXT_SM, TEXT_XS, Type},
    },
    macos::controls::{self, Control, Placement},
};
use crate::{
    application::{
        ports::{
            Ports,
            recorder::Recording,
            screen::{Frame, Screen},
        },
        use_cases::list_devices::list_devices,
    },
    domain::{
        device::{self, Device},
        errors::SimulatorError,
        gestures::Gestures,
        held_keys::HeldKeys,
    },
};

enum Status {
    Empty,
    Busy(&'static str),
    Failed(SimulatorError),
    Live,
}

pub struct Viewer {
    ports: Ports,
    docked: bool,
    focus: FocusHandle,
    latency: Option<Latency>,

    device: Option<Device>,
    devices: Vec<Device>,
    status: Status,
    screen: Option<Box<dyn Screen>>,
    frame: Option<Frame>,
    opening: Task<()>,
    following: Task<()>,

    gestures: Gestures,
    keys: HeldKeys,
    pinch_rest: Task<()>,
    scroll_rest: Task<()>,
    /// Where the picture was drawn last.
    picture: Bounds<Pixels>,

    recording: Option<Box<dyn Recording>>,
    notice: Option<SharedString>,
}

impl Viewer {
    pub fn new(options: Options, ports: Ports, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        cx.observe_window_appearance(window, |_, _, cx| cx.notify()).detach();
        cx.observe_window_activation(window, |this, window, _| {
            if !window.is_window_active() {
                this.release_everything();
            }
        })
        .detach();
        let mut this = Self {
            ports,
            docked: options.host.is_some(),
            focus,
            latency: options.stats.then(Latency::default),
            device: None,
            devices: Vec::new(),
            status: Status::Empty,
            screen: None,
            frame: None,
            opening: Task::ready(()),
            following: Task::ready(()),
            gestures: Gestures::default(),
            keys: HeldKeys::default(),
            pinch_rest: Task::ready(()),
            scroll_rest: Task::ready(()),
            picture: Bounds::default(),
            recording: None,
            notice: None,
        };
        match options.host {
            Some(host) => this.dock(&host, window, cx),
            None => this.start(options.wanted.as_deref(), window, cx),
        }
        this
    }

    fn start(&mut self, wanted: Option<&str>, window: &mut Window, cx: &mut Context<Self>) {
        cx.on_app_quit(|this, _| {
            this.recording = None;
            async {}
        })
        .detach();
        self.listen_to_controls(window, cx);
        self.update_controls();
        match list_devices(&self.ports) {
            Ok(devices) => self.devices = devices,
            Err(error) => self.status = Status::Failed(error),
        }
        if let Some(device) = device::first_to_show(&self.devices, wanted).cloned() {
            self.show(device, window, cx);
        }
    }

    fn listen_to_controls(&self, window: &mut Window, cx: &mut Context<Self>) {
        let placement = Placement { left: layout::PICKER_LEFT, margin: LIFT, title_bar_middle: layout::TITLE_BAR / 2. };
        let mut presses = controls::start(placement, window);
        cx.spawn_in(window, async move |this, cx| {
            while let Some(control) = presses.next().await {
                let _ = this.update_in(cx, |this, window, cx| match control {
                    Control::Home => this.press_home(),
                    Control::Picker => this.open_device_menu(window, cx),
                    Control::Screenshot => this.take_screenshot(window, cx),
                    Control::Record => this.toggle_recording(window, cx),
                    Control::Rotate => this.rotate(window, cx),
                });
            }
        })
        .detach();
    }

    fn update_controls(&self) {
        if !self.docked {
            let title = self.device.as_ref().map_or("Choose a simulator", |device| &device.name);
            controls::update(title, self.frame.is_some(), self.recording.is_some());
        }
    }

    fn title_bar(&self) -> impl IntoElement {
        div().id("title-bar").h(px(layout::TITLE_BAR)).flex_none().on_mouse_down(MouseButton::Left, |event, window, _| {
            if event.click_count == 2 { window.titlebar_double_click() } else { window.start_window_move() }
        })
    }

    fn notice(&self) -> Option<SharedString> {
        let deaf = self.screen.as_ref().is_some_and(|screen| !screen.accepts_input());
        self.notice.clone().or_else(|| deaf.then(|| "This simulator doesn't accept input.".into()))
    }
}

impl Render for Viewer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(window);
        let screen = self.frame.clone().map(|frame| self.screen(frame, theme, cx));
        let content = div().flex_1().min_h_0().flex().items_center().justify_center();
        let root = div()
            .key_context("Simulator")
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &Home, _, _| this.press_home()))
            .on_action(cx.listener(|this, show: &ShowDevice, window, cx| this.choose_device(&show.udid, window, cx)))
            .on_action(cx.listener(|this, _: &ChooseDevice, window, cx| this.open_device_menu(window, cx)))
            .on_key_down(cx.listener(Self::key_down))
            .on_key_up(cx.listener(Self::key_up))
            .on_modifiers_changed(cx.listener(Self::modifiers_changed))
            .size_full()
            .flex()
            .flex_col()
            .relative()
            .ui_text(TEXT_SM)
            .text_color(theme.ink);
        if self.docked {
            return root.child(content.children(screen));
        }
        root.bg(theme.canvas)
            .child(self.title_bar())
            .child(
                content
                    .px(px(LIFT))
                    .when(screen.is_none(), |content| content.child(self.placeholder(theme, cx)))
                    .children(screen),
            )
            .when_some(self.notice(), |root, notice| {
                root.child(div().px(px(LIFT)).pt(px(LIFT)).ui_text(TEXT_XS).text_center().text_color(theme.due).child(notice))
            })
            .child(div().h(px(layout::BOTTOM_BAR)).flex_none())
    }
}
