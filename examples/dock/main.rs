//! An app with several simulators inside its window, each one a `gpui-sim --dock` of its own.
//!
//!     cargo run --example dock
//!     cargo run --example dock -- "iPhone 17 Pro" "iPad (A16)"
//!
//! Needs `gpui-sim` on the PATH: `cargo install --path . --locked`.

mod glass;

use std::{
    io::{BufRead, BufReader, Write},
    process::{Child, Command, Stdio},
    rc::Rc,
};

use futures::{
    StreamExt,
    channel::mpsc::{UnboundedReceiver, unbounded},
};
use gpui_kit::{
    component::{ActiveTheme, Theme, native_menu::NativeMenu},
    *,
};
use serde_json::{Value, json};

use glass::GlassButton;

const TITLE_BAR: f32 = 44.;
const GAP: f32 = 12.;
const BUTTON: f32 = 32.;
const SHOWN_AT_START: usize = 2;

#[derive(Clone, PartialEq, Action)]
#[action(namespace = dock_example, no_json)]
struct AddSimulator {
    udid: String,
}

#[derive(Clone)]
struct Device {
    udid: String,
    name: String,
    booted: bool,
}

/// A glass button that runs `pressed` on `view`.
fn glass_button<V: 'static>(
    symbol: &str,
    label: &str,
    window: &mut Window,
    cx: &mut Context<V>,
    pressed: impl Fn(&mut V, &mut Window, &mut Context<V>) + 'static,
) -> Rc<GlassButton> {
    let (presses, mut received) = unbounded();
    cx.spawn_in(window, async move |view, cx| {
        while received.next().await.is_some() {
            let _ = view.update_in(cx, &pressed);
        }
    })
    .detach();
    Rc::new(GlassButton::new(symbol, label, window, move || drop(presses.unbounded_send(()))))
}

/// Keeps the button's place in the layout.
fn place_of(button: &Rc<GlassButton>) -> impl IntoElement + use<> {
    let button = button.clone();
    canvas(move |bounds, window, _| button.place(bounds, window), |_, _, _, _| {}).flex_none().size(px(BUTTON))
}

/// A `gpui-sim` that lies over this app's window.
struct Docked(Child);

impl Docked {
    fn start() -> std::io::Result<(Self, UnboundedReceiver<Value>)> {
        let mut child = Command::new("gpui-sim")
            .args(["--dock", &std::process::id().to_string()])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        let (messages, received) = unbounded();
        let stdout = child.stdout.take().expect("stdout is piped");
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                if let Ok(message) = serde_json::from_str(&line) {
                    let _ = messages.unbounded_send(message);
                }
            }
        });
        Ok((Self(child), received))
    }

    fn tell(&mut self, message: Value) {
        if let Some(stdin) = &mut self.0.stdin {
            let _ = writeln!(stdin, "{message}");
        }
    }
}

impl Drop for Docked {
    fn drop(&mut self) {
        // It quits when its stdin closes.
        drop(self.0.stdin.take());
        let _ = self.0.wait();
    }
}

enum Status {
    Starting,
    Live,
    Failed(String),
}

struct Simulator {
    device: Device,
    docked: Option<Docked>,
    status: Status,
    /// The last area sent, so only changes are.
    area: Option<[f32; 4]>,
    home: Rc<GlassButton>,
    remove: Rc<GlassButton>,
}

struct Removed;

impl EventEmitter<Removed> for Simulator {}

impl Simulator {
    fn new(device: Device, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let home =
            glass_button("square.grid.3x3.fill", "Home", window, cx, |this: &mut Self, _, _| this.tell(json!({ "home": true })));
        let remove = glass_button("xmark", "Remove", window, cx, |_, _, cx| cx.emit(Removed));
        home.set_enabled(false);
        let mut this = Self { device, docked: None, status: Status::Starting, area: None, home, remove };
        let (docked, mut messages) = match Docked::start() {
            Ok(started) => started,
            Err(error) => {
                this.status = Status::Failed(format!("Couldn't run gpui-sim: {error}"));
                return this;
            }
        };
        this.docked = Some(docked);
        cx.spawn_in(window, async move |this, cx| {
            while let Some(message) = messages.next().await {
                let _ = this.update(cx, |this, cx| this.receive(&message, cx));
            }
            let _ = this.update(cx, |this, cx| {
                this.set_status(Status::Failed("gpui-sim stopped.".into()), cx);
            });
        })
        .detach();
        let udid = this.device.udid.clone();
        this.tell(json!({ "device": udid }));
        this.tell(json!({ "visible": true }));
        this
    }

    fn tell(&mut self, message: Value) {
        if let Some(docked) = &mut self.docked {
            docked.tell(message);
        }
    }

    fn receive(&mut self, message: &Value, cx: &mut Context<Self>) {
        if let Some(error) = message["error"].as_str() {
            self.set_status(Status::Failed(error.into()), cx);
        } else if message["live"].is_string() {
            self.set_status(Status::Live, cx);
        }
    }

    fn set_status(&mut self, status: Status, cx: &mut Context<Self>) {
        self.home.set_enabled(matches!(status, Status::Live));
        self.status = status;
        cx.notify();
    }

    /// gpui-sim measures from the bottom right of the window.
    fn place(&mut self, bounds: Bounds<Pixels>, window: Size<Pixels>) {
        let from_corner = point(window.width - bounds.right(), window.height - bounds.bottom());
        let area = [from_corner.x, from_corner.y, bounds.size.width, bounds.size.height].map(f32::from);
        if self.area != Some(area) {
            self.area = Some(area);
            self.tell(json!({ "area": area }));
        }
    }
}

impl Render for Simulator {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        let status = match &self.status {
            Status::Starting if self.device.booted => "Connecting…".into(),
            Status::Starting => "Starting the simulator…".into(),
            Status::Live => SharedString::default(),
            Status::Failed(error) => error.clone().into(),
        };
        let name = div().flex_1().min_w_0().truncate().font_weight(FontWeight::MEDIUM).child(self.device.name.clone());
        let header = div().flex_none().flex().items_center().gap(px(GAP / 2.)).child(name);
        let measure = canvas(
            move |bounds, window, cx| this.update(cx, |this, _| this.place(bounds, window.viewport_size())),
            |_, _, _, _| {},
        );
        // The simulator covers the status, so it only shows while there is no picture.
        let area = div().relative().flex_1().min_h_0().flex().items_center().justify_center();
        div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .gap(px(GAP))
            .p(px(GAP))
            .rounded(px(16. + GAP))
            .bg(cx.theme().secondary)
            .text_sm()
            .child(header.child(place_of(&self.home)).child(place_of(&self.remove)))
            .child(area.text_color(cx.theme().muted_foreground).child(status).child(measure.absolute().size_full()))
    }
}

struct Example {
    /// The menu's choice goes to what has the focus.
    focus: FocusHandle,
    devices: Vec<Device>,
    simulators: Vec<Entity<Simulator>>,
    add: Rc<GlassButton>,
}

impl Example {
    fn new(wanted: &[String], window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe_window_appearance(window, |_, window, cx| Theme::sync_system_appearance(Some(window), cx)).detach();
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        let devices = devices();
        let shown: Vec<_> = if wanted.is_empty() {
            devices.iter().take(SHOWN_AT_START).cloned().collect()
        } else {
            wanted
                .iter()
                .filter_map(|wanted| devices.iter().find(|device| device.name == *wanted || device.udid == *wanted))
                .cloned()
                .collect()
        };
        let add = glass_button("plus", "Add a simulator", window, cx, Self::open_menu);
        let mut this = Self { focus, devices, simulators: Vec::new(), add };
        for device in shown {
            this.show(device, window, cx);
        }
        this
    }

    fn show(&mut self, device: Device, window: &mut Window, cx: &mut Context<Self>) {
        let simulator = cx.new(|cx| Simulator::new(device, window, cx));
        cx.subscribe(&simulator, |this, removed, _: &Removed, cx| {
            this.simulators.retain(|simulator| *simulator != removed);
            cx.notify();
        })
        .detach();
        self.simulators.push(simulator);
        cx.notify();
    }

    fn open_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.devices = devices();
        let mut menu = NativeMenu::new();
        for device in &self.devices {
            let is_shown = self.simulators.iter().any(|simulator| simulator.read(cx).device.udid == device.udid);
            if !is_shown {
                menu = menu.menu(device.name.clone(), Box::new(AddSimulator { udid: device.udid.clone() }));
            }
        }
        menu.show(point(window.viewport_size().width - px(GAP + BUTTON), px(TITLE_BAR)), window, cx);
    }

    fn add(&mut self, AddSimulator { udid }: &AddSimulator, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(device) = self.devices.iter().find(|device| device.udid == *udid).cloned() {
            self.show(device, window, cx);
        }
    }

    fn title_bar(&self) -> impl IntoElement + use<> {
        div()
            .id("title-bar")
            .h(px(TITLE_BAR))
            .flex_none()
            .flex()
            .items_center()
            .justify_end()
            .px(px(GAP))
            .on_mouse_down(MouseButton::Left, |_, window, _| window.start_window_move())
            .child(place_of(&self.add))
    }
}

impl Render for Example {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .track_focus(&self.focus)
            .on_action(cx.listener(Self::add))
            .child(self.title_bar())
            .child(div().flex_1().min_h_0().flex().gap(px(GAP)).px(px(GAP)).pb(px(GAP)).children(self.simulators.clone()))
    }
}

/// The running ones first.
fn devices() -> Vec<Device> {
    let output = Command::new("xcrun").args(["simctl", "list", "devices", "available", "-j"]).output();
    let listed: Value = output.ok().and_then(|output| serde_json::from_slice(&output.stdout).ok()).unwrap_or_default();
    let runtimes = listed["devices"].as_object().into_iter().flatten();
    let mut devices: Vec<_> = runtimes
        .flat_map(|(_, devices)| devices.as_array().into_iter().flatten())
        .map(|device| Device {
            udid: device["udid"].as_str().unwrap_or_default().into(),
            name: device["name"].as_str().unwrap_or_default().into(),
            booted: device["state"] == "Booted",
        })
        .collect();
    devices.sort_by(|a, b| b.booted.cmp(&a.booted).then_with(|| a.name.cmp(&b.name)));
    devices
}

fn main() {
    let wanted: Vec<_> = std::env::args().skip(1).collect();
    application().with_assets(gpui_kit::assets::Assets).run(move |cx| {
        init(cx);
        Theme::sync_system_appearance(None, cx);
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        cx.activate(true);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::centered(None, size(px(1080.), px(820.)), cx)),
            window_min_size: Some(size(px(480.), px(400.))),
            titlebar: Some(TitlebarOptions {
                title: Some("gpui-sim dock example".into()),
                appears_transparent: true,
                traffic_light_position: Some(point(px(16.), px((TITLE_BAR - 14.) / 2.))),
            }),
            app_owns_titlebar_drag: true,
            ..Default::default()
        };
        open_window(options, cx, move |window, cx| cx.new(|cx| Example::new(&wanted, window, cx))).detach_and_log_err(cx);
    });
}
