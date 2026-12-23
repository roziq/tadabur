//! Logika inti Tadabur Qur'ani.
use js_sys::{Array, Reflect};
use wasm_bindgen::prelude::*;

/// Kunci "surah:ayat"; None jika data tidak lengkap.
fn key(item: &JsValue) -> Option<String> {
    let get = |k: &str| {
        let v = Reflect::get(item, &k.into()).ok()?;
        if !v.is_truthy() { return None; }
        v.as_f64().map(|n| n.to_string()).or_else(|| v.as_string())
    };
    Some(format!("{}:{}", get("surahNum")?, get("ayahNum")?))
}

/// Buang entri rusak dan ganda; urutan dipertahankan.
#[wasm_bindgen]
pub fn dedupe_history(list: &Array) -> Array {
    let mut seen = std::collections::HashSet::new();
    list.iter().filter(|i| key(i).is_some_and(|k| seen.insert(k))).collect()
}

/// Taruh ayat terbaru di paling atas.
#[wasm_bindgen]
pub fn push_history(list: &Array, item: JsValue) -> Array {
    let all = Array::of1(&item).concat(list);
    dedupe_history(&all)
}

/// "2:255", "2.255", "2-255", "2 255" menjadi [2, 255].
#[wasm_bindgen]
pub fn parse_ref(q: &str) -> Option<Vec<u32>> {
    let number = |s: &str| {
        ((1..=3).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit())).then(|| s.parse().ok()).flatten()
    };
    let end = q.find(|c: char| !c.is_ascii_digit())?;
    let (surah, rest) = q.split_at(end);
    let t = rest.trim_start();
    let ayah = match t.strip_prefix([':', '.', '-']) {
        Some(a) => a.trim_start(),
        None if t.len() < rest.len() => t,
        None => return None,
    };
    Some(vec![number(surah)?, number(ayah)?])
}

/// Hapus harakat dan tanda waqaf, samakan alif washal.
#[wasm_bindgen]
pub fn strip_arabic_marks(text: &str) -> String {
    text.chars()
        .filter(|c| !matches!(c, '\u{0610}'..='\u{061A}' | '\u{064B}'..='\u{065F}' | '\u{0670}' | '\u{06D6}'..='\u{06ED}'))
        .map(|c| if c == 'ٱ' { 'ا' } else { c })
        .collect::<String>()
        .trim()
        .to_string()
}
