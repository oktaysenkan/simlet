# gpui-sim

Use iOS simulators in a lightweight native window, or right inside another Mac app.

Touch, type, pinch and scroll as on the device, take screenshots and recordings, and rotate.
The picture goes from the simulator to the window on the GPU, without a video stream between.

Built with Rust and GPUI Kit. Needs macOS and Xcode 27.

    cargo install --path . --locked
    gpui-sim "iPhone 17 Pro"   # name or UDID; without it, the first one running

For an app to open from Finder, `cargo install cargo-bundle --version 0.12.0 --locked` once, then
`cargo bundle --release --format osx`. It puts `gpui-sim.app` in `target/release/bundle/osx`.

`--stats` prints how long each screen change took to reach the window.
Command-Shift-H presses Home, Command-K chooses a simulator. The bar below the screen has Home, screenshot and recording (both saved to the Desktop) and rotate. The buttons and the menu are the system's own glass (macOS 26).

- Drag up from the bottom edge: go home. Pause on the way for the app switcher.
- Drag from the left edge: back. From the top edge: notifications.
- Option-drag: pinch with two fingers. Add Shift to move both together.
- Trackpad: scroll and pinch.

## Inside another app

`gpui-sim --dock <bundle id>` has no window of its own: it lies over an area of that app's window.
The app starts it, writes JSON lines to its stdin and reads them from its stdout. It quits when
stdin closes.

| To gpui-sim | |
|---|---|
| `{"device": "<udid>"}` | Show this simulator, and start it if needed |
| `{"area": [right, bottom, width, height]}` | Where to lie, from the bottom right of the window |
| `{"visible": true}` | Show the area, which starts hidden. `false` hides it, for example under a menu |
| `{"home": true}` | Press Home |

| From gpui-sim | |
|---|---|
| `{"live": "<udid>"}` | The screen is showing |
| `{"error": "<message>"}` | It could not be shown |

## Development

The interface is deui's: `src/presentation/design` reads its tokens from `assets/deui`, which
`./sync-deui.sh` copies from a local deui checkout.

[CONTEXT.md](CONTEXT.md) has the terms and the layers of the code.

`./lint.sh` checks the format (rustfmt), the code (Clippy) and what each layer may depend on
(arch-lint); `./lint.sh --fix` fixes what it can. rustfmt and Clippy install themselves;
arch-lint needs `cargo install arch-lint-cli --version 0.13.1 --locked` once.
