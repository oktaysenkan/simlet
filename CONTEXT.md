# gpui-sim

gpui-sim shows the screen of an iOS simulator in a native window, or over an area of another app's window, and sends it touches and keys.

## Language

**Device**:
A simulator that Xcode knows, with a **UDID**, a name and a runtime. It is running or not.
_Avoid_: simulator (for the value itself), phone

**Panel**:
The device's physical display. It always stays upright; touches and **edges** are placed on it.
_Avoid_: framebuffer, display

**Picture**:
What the user sees of the panel, turned the right way up. Its **rotation** says how it is turned from the panel.
_Avoid_: image, view

**Frame**:
One picture at one moment, with its rotation and when it changed.
_Avoid_: screenshot, surface

**Rotation**:
How the picture is turned from the panel, which follows the app's interface.
_Avoid_: orientation (when the picture is meant)

**Orientation**:
How the device is held. Changing it asks the app to turn its interface; an app may refuse.
_Avoid_: rotation (when the device is meant)

**Screen point**:
A place on the picture, 0...1 from its top left corner.
_Avoid_: position, coordinates

**Touch**:
One step of what one or two fingers do on the picture: start, move or end.
_Avoid_: event, tap

**Gesture**:
What the user does with the mouse or trackpad, which becomes touches: a press, a pinch or a scroll. Only one holds the screen at a time.
_Avoid_: touch (when the mouse or trackpad is meant)

**Capture**:
A screenshot or a recording saved to the Desktop.
_Avoid_: export

**Docked**:
Shown over an area of another app's window, the **host**, which says where and which device.
_Avoid_: embedded, panel mode

## Layers

Dependencies point inward. `arch-lint.toml` has the rules.

- `src/domain`: the rules, with no macOS, GPUI or Xcode in them.
- `src/application`: `use_cases`, and the `ports` they need from the outside.
- `src/infrastructure`: the ports' adapters. `core_simulator` has the screen and input, `xcode` its command line tools, `macos` the Desktop.
- `src/presentation`: the window. `viewer` is what it shows, `design` is deui in GPUI, `macos` the parts that are AppKit's.
- `src/main.rs`: chooses the adapter for each port.
- `native`: the Objective-C that `core_simulator` and `macos` call.

## Relationships

- A **gesture** becomes **touches** on the **picture**; the **rotation** places them on the **panel**.
- Changing the **orientation** may change the **rotation** of the next **frame**.
- A new **frame** replaces one that was not drawn yet, so the picture is never behind.

## Flagged ambiguities

- "Simulator" is the product and Apple's name in APIs. Use **device** for one of them.
- `Frame` holds a `CVPixelBuffer` in an application port. The pixels stay on the GPU from the simulator to the window; copying them into a type of our own would cost the latency this app exists for.
