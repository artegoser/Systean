use systean_core::english::EnglishOffsetEncoding;
use systean_core::semantics::{Literal, Term};
use systean_core::language::LanguagePackage;

fn language() -> LanguagePackage {
    LanguagePackage::load(concat!(env!("CARGO_MANIFEST_DIR"), "/../../language")).unwrap()
}

#[test]
fn english_alignment_offsets_are_explicit_browser_safe_utf16_units() {
    let language = language();
    let payload = "Привет 😀 e\u{301}";
    let rendering = language
        .render_english_term(&Term::Literal(Literal::String(payload.into())))
        .unwrap();

    assert_eq!(rendering.offset_encoding, EnglishOffsetEncoding::Utf16CodeUnits);
    assert_ne!(rendering.text.len(), rendering.text.encode_utf16().count());

    let top = rendering
        .alignments
        .iter()
        .find(|alignment| alignment.semantic_path == "$")
        .expect("top-level alignment");
    assert_eq!(top.start, 0);
    assert_eq!(top.end, rendering.text.encode_utf16().count());
}

#[test]
fn every_unicode_alignment_range_is_valid_in_javascript_string_coordinates() {
    let language = language();
    let term = Term::Call {
        function: "na".into(),
        arguments: [("payload".into(), Term::Literal(Literal::String("Юрий 😀".into())))]
            .into_iter()
            .collect(),
    };
    let rendering = language.render_english_term(&term).unwrap();
    let utf16_len = rendering.text.encode_utf16().count();

    for alignment in &rendering.alignments {
        assert!(alignment.start <= alignment.end);
        assert!(alignment.end <= utf16_len);
    }
}
