mod graph;
mod state;
mod view;

use gpui::{AppContext, Application, Rgba, WindowOptions};
use gpui_platform_web::{CanvasFontFallback, WebBackendPreference, WebPlatform};
use js_sys::Function;
use serde::Deserialize;
use state::History;
use std::{borrow::Cow, rc::Rc};
use wasm_bindgen::prelude::*;

#[derive(Clone, Copy, Deserialize)]
struct Palette {
    bg: Rgba,
    fg: Rgba,
    muted: Rgba,
    subtle: Rgba,
    active: Rgba,
    active_fg: Rgba,
    border: Rgba,
    primary: Rgba,
    on_primary: Rgba,
    added: Rgba,
    removed: Rgba,
}

#[wasm_bindgen]
pub fn launch(
    regular: Vec<u8>,
    bold: Vec<u8>,
    mono: Vec<u8>,
    palette: JsValue,
    send: Function,
    ready: Function,
    fail: Function,
) -> Result<(), JsValue> {
    gpui_platform::web_init();
    let colors: Palette = serde_wasm_bindgen::from_value(palette)?;
    let web = WebPlatform::new_with_backend_and_font_fallback(
        false,
        WebBackendPreference::Auto,
        CanvasFontFallback::EmojiAndCjk,
    );
    Application::with_platform(Rc::new(web)).run(move |cx| {
        let fonts = vec![Cow::Owned(regular), Cow::Owned(bold), Cow::Owned(mono)];
        if cx.text_system().add_fonts(fonts).is_err() {
            let _ = fail.call0(&JsValue::NULL);
            return;
        }
        let window = cx.open_window(WindowOptions::default(), move |window, cx| {
            cx.new(|cx| {
                let focus = cx.focus_handle();
                window.focus(&focus, cx);
                History::new(colors, focus, send)
            })
        });
        cx.spawn(async move |cx| {
            let Ok(handle) = window.await else {
                let _ = fail.call0(&JsValue::NULL);
                return;
            };
            let mut app = cx.clone();
            let update = Closure::<dyn FnMut(String, JsValue)>::new(move |event: String, data| {
                let _ = handle.update(&mut app, |view, _, cx| {
                    view.receive(&event, data);
                    cx.notify();
                });
            });
            let _ = ready.call1(&JsValue::NULL, &update.into_js_value());
        })
        .detach();
    });
    Ok(())
}
