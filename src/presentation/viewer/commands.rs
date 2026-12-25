use gpui_kit::{component::native_menu::NativeMenu, *};

use super::{Viewer, layout};
use crate::{
    application::use_cases::{
        capture_screen::{start_recording, take_screenshot},
        list_devices::list_devices,
        rotate_simulator::rotate_simulator,
    },
    domain::errors::SimulatorError,
    presentation::{actions::ShowDevice, macos::controls},
};

impl Viewer {
    pub fn press_home(&self) {
        if let Some(screen) = &self.screen {
            screen.press_home();
        }
    }

    pub fn open_device_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.docked {
            return;
        }
        if let Ok(devices) = list_devices(&self.ports) {
            self.devices = devices;
        }
        self.release_everything();
        let running = self.devices.iter().filter(|device| device.booted).count();
        let mut menu = NativeMenu::new();
        for (index, device) in self.devices.iter().enumerate() {
            if index == running && running > 0 {
                menu = menu.separator();
            }
            let current = self.device.as_ref().is_some_and(|current| current.udid == device.udid);
            let show = Box::new(ShowDevice { udid: device.udid.to_string() });
            menu = menu.menu_with_check(format!("{} · {}", device.name, device.runtime), current, show);
        }
        menu.show(point(px(controls::picker_left()), px(layout::TITLE_BAR)), window, cx);
    }

    pub fn choose_device(&mut self, udid: &str, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(device) = self.devices.iter().find(|device| device.udid.as_str() == udid).cloned() {
            self.show(device, window, cx);
        }
    }

    pub fn take_screenshot(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(device) = self.device.clone() else { return };
        let ports = self.ports.clone();
        self.in_background(window, cx, move || take_screenshot(&ports, &device), controls::show_screenshot_saved);
    }

    pub fn toggle_recording(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(device) = &self.device else { return };
        if let Some(recording) = self.recording.take() {
            self.update_controls();
            return self.in_background(window, cx, move || recording.finish(), controls::show_recording_saved);
        }
        match start_recording(&self.ports, device) {
            Ok(recording) => self.recording = Some(recording),
            Err(error) => self.notice = Some(error.to_string().into()),
        }
        self.update_controls();
        cx.notify();
    }

    pub fn rotate(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(device), Some(shown)) = (self.device.clone(), self.frame.as_ref().map(|frame| frame.rotation)) else { return };
        let ports = self.ports.clone();
        self.release_everything();
        self.in_background(window, cx, move || rotate_simulator(&ports, &device, shown), || ());
    }

    fn in_background(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
        work: impl FnOnce() -> Result<(), SimulatorError> + Send + 'static,
        done: impl FnOnce() + 'static,
    ) {
        cx.spawn_in(window, async move |this, cx| {
            let result = cx.background_spawn(async move { work() }).await;
            let _ = this.update(cx, |this, cx| {
                this.notice = result.as_ref().err().map(|error| error.to_string().into());
                if result.is_ok() {
                    done();
                }
                cx.notify();
            });
        })
        .detach();
    }
}
