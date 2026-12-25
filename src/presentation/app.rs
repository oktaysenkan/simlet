use gpui_kit::*;

use super::{
    actions::{ChooseDevice, Home, Quit},
    design::assets::Assets,
    viewer::{Viewer, layout},
};
use crate::application::ports::Ports;

/// How the app was started.
#[derive(Debug, Default, PartialEq)]
pub struct Options {
    /// The name or UDID of the simulator to show first.
    pub wanted: Option<String>,
    /// Prints how long screen changes take to reach the window.
    pub stats: bool,
    /// The bundle id of the app whose window to sit over, instead of having a window of its own.
    pub host: Option<String>,
}

impl Options {
    pub fn parse(mut args: impl Iterator<Item = String>) -> Self {
        let mut options = Self::default();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--stats" => options.stats = true,
                "--dock" => options.host = args.next(),
                _ => options.wanted = Some(arg),
            }
        }
        options
    }
}

pub fn run(options: Options, ports: Ports) {
    let docked = options.host.is_some();
    application().with_assets(Assets).run(move |cx| {
        init(cx);
        cx.bind_keys([KeyBinding::new("cmd-shift-h", Home, None)]);
        if !docked {
            cx.bind_keys([KeyBinding::new("cmd-q", Quit, None), KeyBinding::new("cmd-k", ChooseDevice, None)]);
            cx.activate(true);
        }
        cx.on_action(|_: &Quit, cx| cx.quit());
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        #[cfg(feature = "snapshot")]
        super::snapshot::save_later(cx);
        let window = if docked { docked_window(cx) } else { own_window(cx) };
        open_window(window, cx, move |window, cx| cx.new(|cx| Viewer::new(options, ports, window, cx))).detach_and_log_err(cx);
    });
}

fn own_window(cx: &App) -> WindowOptions {
    WindowOptions {
        titlebar: Some(TitlebarOptions {
            title: Some("gpui-sim".into()),
            appears_transparent: true,
            traffic_light_position: Some(point(px(16.), px((layout::TITLE_BAR - 14.) / 2.))),
        }),
        app_owns_titlebar_drag: true,
        window_min_size: Some(size(px(300.), px(480.))),
        ..any_window(cx)
    }
}

fn docked_window(cx: &App) -> WindowOptions {
    WindowOptions {
        titlebar: None,
        kind: WindowKind::PopUp,
        show: false,
        focus: false,
        window_background: WindowBackgroundAppearance::Transparent,
        ..any_window(cx)
    }
}

fn any_window(cx: &App) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(WindowBounds::centered(None, size(px(400.), px(860.)), cx)),
        // Keeps the picture live beside an editor that has the focus.
        inactive_frame_interval: None,
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::Options;

    #[test]
    fn arguments_are_read_in_any_order() {
        let options = Options::parse(["--stats", "iPhone 17", "--dock", "dev.herdr.app"].map(String::from).into_iter());
        let expected = Options { wanted: Some("iPhone 17".into()), stats: true, host: Some("dev.herdr.app".into()) };
        assert_eq!(options, expected);
    }
}
