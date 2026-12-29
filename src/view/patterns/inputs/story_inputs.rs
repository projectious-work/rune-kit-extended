//! What the stories of the special inputs show. It is made here because `view.stories` may not
//! use `model.form`.

use rune::{El, col, row};
use rune_kit::Kit;

use super::{
    Barcode, CodeDraft, CodeInput, MaskDraft, MaskedInput, Rating, RatingValue, SignatureDraft,
    SignaturePad, SignatureValue,
};
use crate::model::form::{LinearKind, Mask, QrLevel, Signature, linear_code, qr_code};
use crate::view::tokens::measures;

/// Stars to choose, and an average of many.
pub(in crate::view) fn story_rating(kit: &Kit) -> El {
    let layout = measures(kit);
    let input = Rating::new("quality", "Quality", Some(3)).on_change(|(): &mut (), _, _| {});
    col()
        .gap(layout.space.group)
        .child(input.build(kit))
        .child(RatingValue::new(4.3).count(128).build(kit))
}

/// A text in a pattern and a code of six digits, each once with an error.
pub(in crate::view) fn story_codes(kit: &Kit) -> El {
    let layout = measures(kit);
    let Ok(mask) = Mask::new("AA99 9999 9999 9999") else {
        return col();
    };
    let mut half = MaskDraft::default();
    half.set(&mask, "DE8937");
    let code = CodeDraft::default();
    let account = |key: &str, error: Option<&str>| {
        MaskedInput::new(key, "Account", &mask, &half)
            .error(error)
            .build(kit)
    };
    let sent = |key: &str, error: Option<&str>| {
        CodeInput::new(key, "Code from the message", 6, &code)
            .error(error)
            .build(kit)
    };
    col()
        .w(layout.size.reading / 2.0)
        .gap(layout.space.group)
        .child(account("account", None))
        .child(account(
            "wrong-account",
            Some("The account is not complete."),
        ))
        .child(sent("code", None))
        .child(sent("wrong-code", Some("The code is not right.")))
}

/// A signature that was drawn, one that was typed, and an empty pad.
pub(in crate::view) fn story_signature(kit: &Kit) -> El {
    let layout = measures(kit);
    let wave = (0..60_u8).map(|at| {
        let x = f32::from(at) / 60.0;
        [0.1 + 0.7 * x, 0.2 + 0.08 * (x * 25.0).sin()]
    });
    let drawn = Signature::from_lines(vec![wave.collect()]).unwrap_or_default();
    let drafts = [
        ("drawn", SignatureDraft::of(SignatureValue::Drawn(drawn))),
        (
            "typed",
            SignatureDraft::of(SignatureValue::Typed("Ada Alder".into())),
        ),
        ("empty", SignatureDraft::default()),
    ];
    let pads = drafts
        .iter()
        .map(|(key, draft)| SignaturePad::new(*key, "Signature", draft).build(kit));
    col()
        .gap(layout.space.group)
        .children(pads.collect::<Vec<_>>())
}

/// A QR code and three kinds of bars.
pub(in crate::view) fn story_barcodes(kit: &Kit) -> El {
    let layout = measures(kit);
    let codes = [
        (
            "Ticket",
            qr_code("https://example.com/t/4711", QrLevel::Medium),
        ),
        ("Article", linear_code(LinearKind::Ean13, "400638133393")),
        ("Parcel", linear_code(LinearKind::Code128, "RK-2026-4711")),
        ("Shelf", linear_code(LinearKind::Code39, "A-17")),
    ];
    let pictures = codes.into_iter().filter_map(|(label, code)| {
        let code = code.ok()?;
        Some(Barcode::new(label, &code).text(true).build(kit))
    });
    row()
        .flex_wrap()
        .items_start()
        .gap(layout.space.group)
        .children(pictures.collect::<Vec<_>>())
}
