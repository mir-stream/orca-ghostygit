mod fixture;
mod graph;
mod view;

use gpui::{AppContext, Application, FocusHandle, Rgba, UniformListScrollHandle, WindowOptions};
use gpui_platform_web::{CanvasFontFallback, WebBackendPreference, WebPlatform};
use js_sys::Function;
use serde::Deserialize;
use std::{borrow::Cow, rc::Rc};
use wasm_bindgen::prelude::*;

#[derive(Clone, Copy, Deserialize)]
struct Palette {
    dark: bool,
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
    lanes: [Rgba; 3],
}

#[derive(Default, PartialEq, Deserialize)]
struct Sample {
    repository: String,
    rows: usize,
}

struct History {
    colors: Palette,
    sample: Sample,
    focus: FocusHandle,
    scroll: UniformListScrollHandle,
    selected: usize,
    main_only: bool,
    find: Option<view::Find>,
    expanded: bool,
}

#[wasm_bindgen]
pub fn launch(
    regular: Vec<u8>,
    bold: Vec<u8>,
    mono: Vec<u8>,
    palette: JsValue,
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
        if let Err(error) = cx.text_system().add_fonts(fonts) {
            let _ = fail.call1(&JsValue::NULL, &error.to_string().into());
            return;
        }
        let window = cx.open_window(WindowOptions::default(), move |window, cx| {
            cx.new(|cx| {
                let focus = cx.focus_handle();
                window.focus(&focus, cx);
                History {
                    colors,
                    focus,
                    sample: Sample::default(),
                    scroll: UniformListScrollHandle::new(),
                    selected: 0,
                    main_only: false,
                    find: None,
                    expanded: false,
                }
            })
        });
        cx.spawn(async move |cx| {
            let handle = match window.await {
                Ok(handle) => handle,
                Err(error) => {
                    let _ = fail.call1(&JsValue::NULL, &error.to_string().into());
                    return;
                }
            };
            let mut app = cx.clone();
            let update = Closure::<dyn FnMut(JsValue, JsValue)>::new(move |doc, palette| {
                let Ok(sample) = serde_wasm_bindgen::from_value::<Sample>(doc) else {
                    return;
                };
                let Ok(colors) = serde_wasm_bindgen::from_value(palette) else {
                    return;
                };
                let _ = handle.update(&mut app, |view, _, cx| {
                    if view.sample != sample {
                        view.sample = sample;
                        view.selected = 0;
                        view.find = None;
                        view.expanded = false;
                        view.scroll = UniformListScrollHandle::new();
                    }
                    view.colors = colors;
                    cx.notify();
                });
            });
            let _ = ready.call1(&JsValue::NULL, &update.into_js_value());
        })
        .detach();
    });
    Ok(())
}
