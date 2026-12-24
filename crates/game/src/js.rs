//! Shorthands for talking to the browser.
use wasm_bindgen::prelude::*;
/// a JS object literal
#[macro_export]
macro_rules! jo { ($($k:literal : $v:expr),* $(,)?) => { $crate::js::obj(&[ $( ($k, $crate::js::val($v)) ),* ]) } }
/// a JS array literal
#[macro_export]
macro_rules! ja { ($($v:expr),* $(,)?) => { $crate::js::arr(&[ $( $crate::js::val($v) ),* ]) } }
pub fn obj(v: &[(&str, JsValue)]) -> js_sys::Object { let o = js_sys::Object::new(); for (k, v) in v { set(&o, k, v); } o }
pub fn arr(v: &[JsValue]) -> js_sys::Array { let a = js_sys::Array::new(); for v in v { a.push(v); } a }
pub use crate::{ja, jo};
/// anything the browser can be given, owned or borrowed
pub fn val(v: impl Into<JsValue>) -> JsValue { v.into() }
pub fn get(o: &JsValue, k: &str) -> JsValue { js_sys::Reflect::get(o, &wasm_bindgen::intern(k).into()).unwrap_or(JsValue::UNDEFINED) }
pub fn set(o: &JsValue, k: &str, v: &JsValue) { let _ = js_sys::Reflect::set(o, &wasm_bindgen::intern(k).into(), v); }
fn f(o: &JsValue, k: &str) -> js_sys::Function { get(o, k).dyn_into().unwrap_or_else(|_| panic!("no method {k}")) }
fn ok(k: &str, r: Result<JsValue, JsValue>) -> JsValue { r.unwrap_or_else(|e| panic!("{k}: {}", text(&e))) }
pub fn call0(o: &JsValue, k: &str) -> JsValue { ok(k, f(o, k).call0(o)) }
pub fn call1(o: &JsValue, k: &str, a: &JsValue) -> JsValue { ok(k, f(o, k).call1(o, a)) }
pub fn call2(o: &JsValue, k: &str, a: &JsValue, b: &JsValue) -> JsValue { ok(k, f(o, k).call2(o, a, b)) }
pub fn call3(o: &JsValue, k: &str, a: &JsValue, b: &JsValue, c: &JsValue) -> JsValue { ok(k, f(o, k).call3(o, a, b, c)) }
/// whatever it is, as words
pub fn text(v: &JsValue) -> String { v.as_string().unwrap_or_else(|| js_sys::JsString::from(js_sys::Object::from(v.clone()).to_string()).into()) }
pub async fn wait(p: JsValue) -> Result<JsValue, JsValue> { wasm_bindgen_futures::JsFuture::from(p.unchecked_into::<js_sys::Promise>()).await }
pub fn num(o: &JsValue, k: &str) -> f64 { get(o, k).as_f64().unwrap_or(0.) }
pub fn log(s: &str) { web_sys::console::log_1(&s.into()); }
pub fn warn(s: &str) { web_sys::console::warn_1(&s.into()); }
pub fn now() -> f64 { web_sys::window().unwrap().performance().unwrap().now() }
