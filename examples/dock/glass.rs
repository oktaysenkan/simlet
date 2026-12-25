//! The system's own glass buttons, placed over the GPUI view. Before macOS 26 they are
//! ordinary system buttons.

use gpui_kit::{Bounds, Pixels, Window};
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, available, define_class, msg_send, rc::Retained, sel};
use objc2_app_kit::{NSAccessibility, NSBezelStyle, NSButton, NSControlBorderShape, NSControlSize, NSImage, NSView};
use objc2_foundation::{NSObject, NSPoint, NSRect, NSSize, NSString};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = Box<dyn Fn()>]
    struct Target;

    impl Target {
        #[unsafe(method(press:))]
        fn press(&self, _: &NSButton) {
            (self.ivars())();
        }
    }
);

pub struct GlassButton {
    button: Retained<NSButton>,
    /// The button does not keep its target alive.
    _target: Retained<Target>,
}

impl GlassButton {
    /// `symbol` is the name of an SF Symbol. `pressed` runs outside of any GPUI update.
    pub fn new(symbol: &str, label: &str, window: &Window, pressed: impl Fn() + 'static) -> Self {
        let main_thread = MainThreadMarker::new().expect("GPUI runs on the main thread");
        let target = Target::alloc(main_thread).set_ivars(Box::new(pressed));
        let target: Retained<Target> = unsafe { msg_send![super(target), init] };
        let label = NSString::from_str(label);
        let image = NSImage::imageWithSystemSymbolName_accessibilityDescription(&NSString::from_str(symbol), Some(&label))
            .expect("the symbol exists");
        let button = unsafe { NSButton::buttonWithImage_target_action(&image, Some(&target), Some(sel!(press:)), main_thread) };
        button.setToolTip(Some(&label));
        button.setAccessibilityLabel(Some(&label));
        button.setRefusesFirstResponder(true);
        button.setControlSize(NSControlSize::Large);
        if available!(macos = 26.0) {
            button.setBezelStyle(NSBezelStyle::Glass);
            button.setBorderShape(NSControlBorderShape::Circle);
        }
        button.setHidden(true);
        if let Some(view) = ns_view(window) {
            view.addSubview(&button);
        }
        Self { button, _target: target }
    }

    pub fn place(&self, bounds: Bounds<Pixels>, window: &Window) {
        let from_top = f64::from(bounds.top());
        let from_bottom = f64::from(window.viewport_size().height - bounds.bottom());
        let is_flipped = ns_view(window).is_some_and(|view| view.isFlipped());
        let origin = NSPoint::new(bounds.left().into(), if is_flipped { from_top } else { from_bottom });
        self.button.setFrame(NSRect::new(origin, NSSize::new(bounds.size.width.into(), bounds.size.height.into())));
        self.button.setHidden(false);
    }

    pub fn set_enabled(&self, enabled: bool) {
        self.button.setEnabled(enabled);
    }
}

impl Drop for GlassButton {
    fn drop(&mut self) {
        self.button.removeFromSuperview();
    }
}

fn ns_view(window: &Window) -> Option<&NSView> {
    match HasWindowHandle::window_handle(window).ok()?.as_raw() {
        RawWindowHandle::AppKit(handle) => Some(unsafe { handle.ns_view.cast().as_ref() }),
        _ => None,
    }
}
