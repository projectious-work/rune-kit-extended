//! The address of a browser: the open page stands after `#`, so that it can be shared and comes
//! back after a reload. Outside a browser there is none.

/// The address after `#`, without it.
#[cfg(target_arch = "wasm32")]
pub fn fragment() -> Option<String> {
    let location = property(&web_sys::window()?.into(), "location")?;
    let hash = property(&location, "hash")?.as_string()?;
    let hash = hash.strip_prefix('#')?;
    (!hash.is_empty()).then(|| hash.to_owned())
}

/// Writes the address without adding to the history. Nothing happens where the browser refuses.
#[cfg(target_arch = "wasm32")]
pub fn show(fragment: &str) {
    use web_sys::js_sys::{Function, Reflect};
    use web_sys::wasm_bindgen::{JsCast, JsValue};

    let Some(window) = web_sys::window() else {
        return;
    };
    let window = JsValue::from(window);
    let history = property(&window, "history");
    let replace = history
        .as_ref()
        .and_then(|h| property(h, "replaceState"))
        .and_then(|f| f.dyn_into::<Function>().ok());
    if let (Some(history), Some(replace)) = (history, replace) {
        let url = JsValue::from_str(&format!("#{fragment}"));
        let _ = Reflect::apply(
            &replace,
            &history,
            &web_sys::js_sys::Array::of3(&JsValue::NULL, &JsValue::from_str(""), &url),
        );
    }
}

/// A property by name, which needs no feature of `web-sys` for each object.
#[cfg(target_arch = "wasm32")]
fn property(
    of: &web_sys::wasm_bindgen::JsValue,
    name: &str,
) -> Option<web_sys::wasm_bindgen::JsValue> {
    let found = web_sys::js_sys::Reflect::get(of, &name.into()).ok()?;
    (!found.is_undefined() && !found.is_null()).then_some(found)
}
