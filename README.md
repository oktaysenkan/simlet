# gpui-sim

Shows an iOS simulator in a native GPUI Kit window. Needs Xcode 27.

    ./bundle.sh && open target/gpui-sim.app
    open -n target/gpui-sim.app --args "iPhone 17 Pro"   # name or UDID

`--stats` prints how long each screen change took to reach the window.
Command-Shift-H presses Home, Command-K chooses a simulator. The bar below the screen has Home, screenshot and recording (both saved to the Desktop) and rotate. The buttons and the menu are the system's own glass (macOS 26).

- Drag up from the bottom edge: go home. Pause on the way for the app switcher.
- Drag from the left edge: back. From the top edge: notifications.
- Option-drag: pinch with two fingers. Add Shift to move both together.
- Trackpad: scroll and pinch.

The interface is deui's: `src/presentation/design` reads its tokens from `assets/deui`, which
`./sync-deui.sh` copies from a local deui checkout.

[CONTEXT.md](CONTEXT.md) has the terms and the layers of the code.

`./lint.sh` checks the format (rustfmt), the code (Clippy) and what each layer may depend on
(arch-lint); `./lint.sh --fix` fixes what it can. rustfmt and Clippy install themselves;
arch-lint needs `cargo install arch-lint-cli --version 0.13.1 --locked` once.
