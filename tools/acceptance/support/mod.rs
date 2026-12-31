//! Shared by the three downstream examples. Normal launches are interactive.
use elegant_ui::prelude::*;
use std::{cell::Cell, rc::Rc};

pub fn run<V: Render>(
    app: ElegantApp,
    create: impl FnOnce(&mut Window, &mut Context<V>) -> V + 'static,
) {
    let smoke = std::env::args_os().any(|arg| arg == "--smoke");
    let shown = Rc::new(Cell::new(false));
    let completed = shown.clone();
    app.run(move |w, cx| {
        if smoke {
            w.on_next_frame(move |w, cx| {
                w.on_next_frame(move |w, _cx| {
                    let size = w.viewport_size();
                    assert!(size.width > px(0.) && size.height > px(0.));
                    #[cfg(feature = "ui-tests")]
                    assert!(!w.painted_quads().is_empty(), "empty consumer scene");
                    #[cfg(all(feature = "ui-tests", not(target_os = "linux")))]
                    if let Some(path) = std::env::var_os("ELEGANT_HOST_SNAPSHOT") {
                        let frame = w.render_to_image().expect("read consumer frame");
                        assert!(
                            frame.width() > 1
                                && frame.height() > 1
                                && frame.pixels().any(|p| *p != frame[(0, 0)]),
                            "empty consumer frame"
                        );
                        frame.save(path).expect("save consumer frame");
                    }
                    completed.set(true);
                    #[cfg(all(feature = "ui-tests", target_os = "linux"))]
                    if std::env::args_os().any(|s| s == "--inspect-display") {
                        // GPUI 0.3's Linux platform has no render_to_image.
                        // Let the private compositor display the frame before exit.
                        println!("ELEGANT_FRAME quads={}", w.painted_quads().len());
                        std::io::Write::flush(&mut std::io::stdout()).unwrap();
                        w.spawn(_cx, async move |cx| {
                            cx.background_executor()
                                .timer(std::time::Duration::from_secs(3))
                                .await;
                            let _ = cx.update(|w, _| w.remove_window());
                        })
                        .detach();
                        return;
                    }
                    w.remove_window();
                });
                cx.refresh_windows();
            });
        }
        create(w, cx)
    });
    assert!(
        !smoke || shown.get(),
        "consumer window did not reach its second frame"
    );
}
