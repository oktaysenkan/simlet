use futures::{StreamExt, channel::mpsc::UnboundedReceiver};
use gpui_kit::*;
use objc2_core_video::{CVPixelBufferGetHeight, CVPixelBufferGetWidth};

use super::{Status, Viewer, layout, screen::corner_share};
use crate::{
    application::{
        ports::screen::{Connection, Frame, Screen},
        use_cases::{list_devices::list_devices, open_simulator::open_simulator},
    },
    domain::device::Device,
    presentation::macos::dock,
};

pub fn aspect(frame: &Frame) -> f32 {
    CVPixelBufferGetWidth(&frame.image) as f32 / CVPixelBufferGetHeight(&frame.image) as f32
}

impl Viewer {
    pub fn show(&mut self, device: Device, window: &mut Window, cx: &mut Context<Self>) {
        self.release_everything();
        self.following = Task::ready(());
        self.screen = None;
        self.frame = None;
        self.recording = None;
        self.notice = None;
        self.status = Status::Busy(if device.booted { "Connecting" } else { "Starting the simulator" });
        self.device = Some(device.clone());
        self.update_controls();
        let ports = self.ports.clone();
        self.opening = cx.spawn_in(window, async move |this, cx| {
            let (opened, devices) =
                cx.background_spawn(async move { (open_simulator(&ports, &device.udid), list_devices(&ports)) }).await;
            let _ = this.update_in(cx, |this, window, cx| {
                match opened {
                    Ok(Connection { screen, woken }) => {
                        this.status = Status::Live;
                        this.screen = Some(screen);
                        this.follow(woken, window, cx);
                    }
                    Err(error) => {
                        if this.docked {
                            dock::report_error(&error.to_string());
                        }
                        this.status = Status::Failed(error);
                    }
                }
                this.devices = devices.unwrap_or_default();
                cx.notify();
            });
        });
        cx.notify();
    }

    fn follow(&mut self, mut woken: UnboundedReceiver<()>, window: &mut Window, cx: &mut Context<Self>) {
        self.following = cx.spawn_in(window, async move |this, cx| {
            while woken.next().await.is_some() {
                if this.update_in(cx, Self::take_frame).is_err() {
                    break;
                }
            }
        });
    }

    fn take_frame(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(frame) = self.screen.as_deref().and_then(Screen::take_frame) else { return };
        let shape = aspect(&frame);
        let reshaped = self.frame.as_ref().is_none_or(|last| aspect(last) != shape);
        self.frame = Some(frame);
        if reshaped {
            self.fit(shape, window);
            self.update_controls();
        }
        cx.notify();
    }

    fn fit(&self, aspect: f32, window: &mut Window) {
        if self.docked {
            dock::set_shape(aspect, corner_share(aspect));
            dock::report_live(self.device.as_ref().map_or("", |device| device.udid.as_str()));
        } else {
            window.resize(layout::window_for(aspect, window.viewport_size()));
        }
    }
}
