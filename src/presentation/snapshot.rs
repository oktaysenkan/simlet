use std::time::Duration;

use gpui_kit::*;

/// Saves what the window drew after 5 s to the path in $SNAPSHOT.
pub fn save_later(cx: &mut App) {
    cx.spawn(async move |cx| {
        cx.background_executor().timer(Duration::from_secs(5)).await;
        cx.update(|cx| {
            for window in cx.windows() {
                let saved = window.update(cx, |_, window, cx| {
                    window.draw(cx).clear(cx);
                    window.render_to_image().map(|image| image.save(std::env::var("SNAPSHOT").unwrap()))
                });
                println!("snapshot: {saved:?}");
            }
        });
    })
    .detach();
}
