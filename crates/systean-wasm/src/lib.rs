use std::cell::OnceCell;

use serde::Serialize;
use systean_core::{EnglishStyle, Language};
use wasm_bindgen::prelude::*;

thread_local! {
    static LANGUAGE: OnceCell<Result<Language, systean_core::Error>> = const { OnceCell::new() };
}

fn with_language<T>(f: impl FnOnce(&Language) -> Result<T, JsValue>) -> Result<T, JsValue> {
    LANGUAGE.with(|slot| {
        let language = slot
            .get_or_init(Language::standard)
            .as_ref()
            .map_err(js_error)?;
        f(language)
    })
}

fn js_error(error: impl std::fmt::Display) -> JsValue {
    JsValue::from_str(&error.to_string())
}

fn json(data: &impl Serialize) -> Result<String, JsValue> {
    serde_json::to_string(data).map_err(js_error)
}

#[wasm_bindgen]
pub fn alphabet_json() -> Result<String, JsValue> {
    with_language(|language| json(language.alphabet()))
}

#[wasm_bindgen]
pub fn dictionary_json() -> Result<String, JsValue> {
    with_language(|language| json(language.words()))
}

#[wasm_bindgen]
pub fn pronounce(text: &str) -> Result<String, JsValue> {
    with_language(|language| language.alphabet().pronounce(text).map_err(js_error))
}

#[wasm_bindgen]
pub fn analyze_json(sentence: &str) -> Result<String, JsValue> {
    with_language(|language| json(&language.analyze(sentence).map_err(js_error)?))
}

#[wasm_bindgen]
pub fn hear_json(phonemes: &str) -> Result<String, JsValue> {
    with_language(|language| json(&language.analyze_spoken(phonemes).map_err(js_error)?))
}

#[wasm_bindgen]
pub fn inspect_json(source: &str, spoken: bool) -> Result<String, JsValue> {
    with_language(|language| {
        let inspection = language
            .inspect(source, spoken)
            .map_err(|error| input_error(source, error))?;
        json(&inspection)
    })
}

#[wasm_bindgen]
pub fn inspect_text_json(
    source: &str,
    spoken: bool,
    natural: Option<bool>,
) -> Result<String, JsValue> {
    let style = if natural.unwrap_or_default() {
        EnglishStyle::Natural
    } else {
        EnglishStyle::Exact
    };
    with_language(|language| {
        let inspections = language
            .inspect_text_with_style(source, spoken, style)
            .map_err(|error| input_error(source, error))?;
        json(&inspections)
    })
}

fn input_error(source: &str, error: systean_core::Error) -> JsValue {
    let range = error
        .span()
        .and_then(|span| systean_core::TextRange::from_bytes(source, span));
    let related = error
        .related_spans()
        .iter()
        .filter_map(|span| systean_core::TextRange::from_bytes(source, span.clone()))
        .collect::<Vec<_>>();
    JsValue::from_str(
        &serde_json::json!({
            "message": error.to_string(),
            "detail": error.detail(),
            "guidance": error.guidance(),
            "range": range,
            "related": related
        })
        .to_string(),
    )
}
