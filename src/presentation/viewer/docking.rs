use futures::StreamExt;
use gpui_kit::*;

use super::Viewer;
use crate::{
    application::use_cases::list_devices::list_devices,
    presentation::macos::dock::{self, Request},
};

impl Viewer {
    pub fn dock(&self, host: &str, window: &mut Window, cx: &mut Context<Self>) {
        let mut requests = dock::start(host, window);
        cx.spawn_in(window, async move |this, cx| {
            while let Some(request) = requests.next().await {
                let _ = this.update_in(cx, |this, window, cx| this.obey(request, window, cx));
            }
            cx.update(|_, cx| cx.quit()).ok();
        })
        .detach();
    }

    fn obey(&mut self, request: Request, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(udid) = request.device {
            match list_devices(&self.ports).map(|devices| devices.into_iter().find(|device| device.udid.as_str() == udid)) {
                Ok(Some(device)) => self.show(device, window, cx),
                Ok(None) => dock::report_error("This simulator no longer exists."),
                Err(error) => dock::report_error(&error.to_string()),
            }
        }
        if let Some(area) = request.area {
            dock::set_area(area);
        }
        if let Some(centered) = request.centered {
            dock::set_centered(centered);
        }
        if let Some(visible) = request.visible {
            dock::set_visible(visible);
            cx.notify();
        }
        if request.home {
            self.press_home();
        }
    }
}
