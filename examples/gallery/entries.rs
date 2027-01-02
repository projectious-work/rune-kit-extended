//! The examples of the page `forms` for records and signs: an invoice with lines that repeat, in
//! English and German, a customer from a list with columns, stars, texts of a fixed form, a
//! signature and codes to scan (`forms-and-validation@v2`, `form-groups@v1`, `record-picker@v1`,
//! `special-inputs@v1`, `barcodes@v1`, `german-texts@v1`). All names and numbers are made up.

use std::rc::Rc;

use rune::{El, col, row};
use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::form::{
    BarcodeModules, ChoiceOption, FieldKind, FieldSpec, FieldValue, FormEvent, FormOutput,
    FormState, GroupSpec, LinearKind, Mask, QrLevel, Record, RecordColumn, RecordList, Rule,
    linear_code, qr_code,
};
use rune_kit_extended::rune_kit::{Kit, SegmentedControl};
use rune_kit_extended::view::messages::german;
use rune_kit_extended::view::patterns::{
    Barcode, CodeDraft, CodeEvent, CodeInput, Form, FormEdits, MaskDraft, MaskEvent, MaskedInput,
    Rating, RatingValue, RecordDraft, RecordEvent, RecordPicker, SignatureDraft, SignaturePad,
    SignatureValue,
};

use super::patterns::{note, section};
use super::{Gallery, space};

const WIDTH: f32 = 420.0;
/// How many customers the list has.
const CUSTOMERS: usize = 2_000;
/// The code that the host of the example takes.
const CODE: &str = "471100";
const LINK: &str = "https://example.com/tickets/4711";

/// The words of the invoice in one language. They belong to the host, not to the library.
struct Words {
    payment: &'static str,
    transfer: &'static str,
    card: &'static str,
    date: &'static str,
    note: &'static str,
    lines: &'static str,
    line: &'static str,
    what: &'static str,
    amount: &'static str,
    price: &'static str,
    submit: &'static str,
}

const ENGLISH: Words = Words {
    payment: "Payment",
    transfer: "Bank transfer",
    card: "Card",
    date: "Date",
    note: "Note",
    lines: "Lines",
    line: "Line",
    what: "Description",
    amount: "Amount",
    price: "Price",
    submit: "Save invoice",
};

const GERMAN: Words = Words {
    payment: "Zahlung",
    transfer: "Überweisung",
    card: "Karte",
    date: "Datum",
    note: "Notiz",
    lines: "Positionen",
    line: "Position",
    what: "Bezeichnung",
    amount: "Menge",
    price: "Preis",
    submit: "Rechnung speichern",
};

struct Invoice {
    german: bool,
    form: Option<FormState>,
    edits: FormEdits,
    said: String,
}

struct Customers {
    list: Option<Rc<RecordList>>,
    chosen: Option<Id>,
    draft: RecordDraft,
}

struct Codes {
    account: Option<Mask>,
    typed: MaskDraft,
    code: CodeDraft,
    wrong: bool,
    said: String,
}

/// The state of the examples.
pub struct Entries {
    invoice: Invoice,
    customers: Customers,
    stars: Option<u8>,
    codes: Codes,
    signature: SignatureDraft,
    barcodes: Vec<(&'static str, BarcodeModules)>,
}

fn words(german: bool) -> &'static Words {
    if german { &GERMAN } else { &ENGLISH }
}

fn text(value: &str) -> FieldValue {
    FieldValue::Text(value.into())
}

fn invoice(german: bool) -> Option<FormState> {
    let words = words(german);
    let way = |id: &str, label: &str| ChoiceOption {
        id: Id::new(id),
        label: label.into(),
    };
    let ways = FieldKind::List(vec![
        way("transfer", words.transfer),
        way("card", words.card),
    ]);
    let required =
        |id: &str, label: &str| FieldSpec::new(id, label, FieldKind::Text).rule(Rule::Required);
    let lines = GroupSpec::new(
        "lines",
        words.lines,
        words.line,
        vec![
            required("what", words.what),
            required("amount", words.amount),
            required("price", words.price),
        ],
    );
    let parts = vec![
        FieldSpec::new("date", words.date, FieldKind::Date)
            .rule(Rule::Required)
            .into(),
        FieldSpec::new("payment", words.payment, ways)
            .rule(Rule::Required)
            .into(),
        lines.rows(1, 6).into(),
        FieldSpec::new("note", words.note, FieldKind::Lines).into(),
    ];
    let mut form = FormState::with_parts(parts).ok()?;
    form.set_initial("date", text("2026-12-29")).ok()?;
    let line = |what: &str, amount: &str, price: &str| {
        vec![
            (Id::new("what"), text(what)),
            (Id::new("amount"), text(amount)),
            (Id::new("price"), text(price)),
        ]
    };
    let rows = if german {
        vec![
            line("Schrauben M8", "200", "12,40"),
            line("Muttern M8", "200", "8,10"),
        ]
    } else {
        vec![
            line("Bolts, M8", "200", "12.40"),
            line("Nuts, M8", "200", "8.10"),
        ]
    };
    form.set_rows("lines", rows).ok()?;
    Some(form)
}

impl Invoice {
    fn new(german: bool) -> Invoice {
        let form = invoice(german);
        Invoice {
            german,
            edits: form.as_ref().map(FormEdits::new).unwrap_or_default(),
            form,
            said: "Nothing saved yet".into(),
        }
    }

    fn event(&mut self, event: FormEvent) {
        let Some(form) = &mut self.form else { return };
        for output in form.apply(event) {
            match output {
                FormOutput::Submitted(_) => {
                    let lines = form.group("lines").map_or(0, |g| g.rows().len());
                    self.said = format!("Saved with {lines} lines");
                }
                FormOutput::Invalid { .. } => self.said = "Fix the marked fields".into(),
                _ => {}
            }
        }
    }
}

/// Made-up customers: every pair of the names stands in several cities.
fn customers() -> Option<Rc<RecordList>> {
    let first = [
        "Alder", "Birch", "Cedar", "Elm", "Hazel", "Maple", "Oak", "Willow",
    ];
    let second = ["Foods", "Homes", "Paper", "Tools", "Travel"];
    let cities = ["Bern", "Graz", "Köln", "Lyon", "Oslo", "Porto", "Turku"];
    let columns = vec![
        RecordColumn::new("Name").share(2.0),
        RecordColumn::new("City"),
        RecordColumn::new("Number").at_end(),
    ];
    let records = (0..CUSTOMERS).map(|at| {
        let number = (10_000 + at).to_string();
        let name = format!(
            "{} {}",
            first[at % first.len()],
            second[(at / first.len()) % second.len()]
        );
        let city = cities[at % cities.len()].to_owned();
        Record::new(number.clone(), [name, city, number])
    });
    RecordList::new(columns, records.collect())
        .ok()
        .map(Rc::new)
}

fn barcodes() -> Vec<(&'static str, BarcodeModules)> {
    let made = [
        ("Ticket", qr_code(LINK, QrLevel::Medium)),
        ("Article", linear_code(LinearKind::Ean13, "400638133393")),
        ("Parcel", linear_code(LinearKind::Code128, "RK-4711")),
    ];
    let made = made.into_iter();
    made.filter_map(|(label, code)| Some((label, code.ok()?)))
        .collect()
}

impl Entries {
    pub fn new() -> Entries {
        Entries {
            invoice: Invoice::new(false),
            customers: Customers {
                list: customers(),
                chosen: None,
                draft: RecordDraft::default(),
            },
            stars: Some(4),
            codes: Codes {
                account: Mask::new("AA99 9999 9999 9999 9999 99").ok(),
                typed: MaskDraft::default(),
                code: CodeDraft::default(),
                wrong: false,
                said: format!("The code is {CODE}. Another one is refused."),
            },
            signature: SignatureDraft::default(),
            barcodes: barcodes(),
        }
    }

    fn mask(&mut self, event: MaskEvent) {
        if let MaskEvent::Changed {
            typed,
            complete: true,
        } = event
        {
            self.codes.said = format!("Account reported: {typed}");
        }
    }

    fn code(&mut self, event: CodeEvent) {
        let codes = &mut self.codes;
        if let CodeEvent::Completed(code) = event {
            codes.wrong = code != CODE;
            if codes.wrong {
                codes.code.clear();
            }
            let said = if codes.wrong {
                "Code refused"
            } else {
                "Code taken"
            };
            codes.said = said.into();
        }
    }
}

/// An input in the width of a form.
fn narrow(input: El) -> El {
    col().w_full().max_w(WIDTH).child(input)
}

/// The example `invoice`.
pub(super) fn invoice_form(state: &Gallery, k: &Kit) -> El {
    let own = &state.entries.invoice;
    let mut control = SegmentedControl::new(&["English", "Deutsch"], Some(usize::from(own.german)))
        .label("Language")
        .key("entries/language");
    for (i, id) in ["english", "german"].iter().enumerate() {
        control = control.segment_key(i, format!("entries/{id}"));
    }
    let control = control
        .on_pick(|s: &mut Gallery, i, _| s.entries.invoice = Invoice::new(i == 1))
        .build(k);
    let Some(form) = &own.form else { return col() };
    let kit = if own.german {
        german(k.clone())
    } else {
        k.clone()
    };
    let view = Form::new("invoice", form, &own.edits)
        .submit_label(words(own.german).submit)
        .on_event(
            |s: &mut Gallery| &mut s.entries.invoice.edits,
            |s, event, _| s.entries.invoice.event(event),
        )
        .build_in(&kit, &mut state.layers.borrow_mut());
    section(
        k,
        vec![
            control,
            col().w_full().child(view),
            note(k, "entries/invoice-said", &own.said),
        ],
    )
}

/// The example `records`.
pub(super) fn records(state: &Gallery, k: &Kit) -> El {
    let own = &state.entries.customers;
    let Some(list) = &own.list else { return col() };
    let picker = RecordPicker::new("entries/customer", "Customer", list, &own.draft)
        .hint("Several words may stand in different columns, such as oak graz.")
        .chosen(own.chosen.as_ref())
        .on_event(
            |s: &mut Gallery| &mut s.entries.customers.draft,
            |s, event, _| {
                if let RecordEvent::Chose(id) = event {
                    s.entries.customers.chosen = id;
                }
            },
        )
        .build(k, &mut state.layers.borrow_mut());
    let said = own.chosen.as_ref().map_or_else(
        || format!("{CUSTOMERS} customers to choose from"),
        |id| format!("Number reported: {id}"),
    );
    section(
        k,
        vec![narrow(picker), note(k, "entries/customer-said", &said)],
    )
}

/// The example `rating`.
pub(super) fn rating(state: &Gallery, k: &Kit) -> El {
    let stars = Rating::new(
        "entries/stars",
        "How was the delivery?",
        state.entries.stars,
    )
    .on_change(|s: &mut Gallery, stars, _| s.entries.stars = stars)
    .build(k);
    let average = RatingValue::new(4.3).count(128).build(k);
    section(k, vec![stars, average])
}

/// The example `codes`.
pub(super) fn codes(state: &Gallery, k: &Kit) -> El {
    let own = &state.entries.codes;
    let Some(mask) = &own.account else {
        return col();
    };
    let account = MaskedInput::new("entries/account", "Account", mask, &own.typed)
        .placeholder("DE00 0000 0000 0000 0000 00")
        .hint("Spaces come by themselves, also in a pasted text.")
        .on_event(
            |s: &mut Gallery| &mut s.entries.codes.typed,
            |s, event, _| s.entries.mask(event),
        )
        .build(k);
    let code = CodeInput::new("entries/code", "Code from the message", 6, &own.code)
        .error(own.wrong.then_some("This code is not right. Try again."))
        .on_event(
            |s: &mut Gallery| &mut s.entries.codes.code,
            |s, event, _| s.entries.code(event),
        )
        .build(k);
    section(
        k,
        vec![
            narrow(account),
            narrow(code),
            note(k, "entries/codes-said", &own.said),
        ],
    )
}

/// The example `signature`.
pub(super) fn signature(state: &Gallery, k: &Kit) -> El {
    let own = &state.entries.signature;
    let pad = SignaturePad::new("entries/signature", "Signature", own)
        .on_change(|s: &mut Gallery| &mut s.entries.signature, |_, _| {})
        .build(k);
    let said = match own.value() {
        None => "No signature reported".into(),
        Some(SignatureValue::Drawn(drawn)) => format!("Lines reported: {}", drawn.lines().len()),
        Some(SignatureValue::Typed(name)) => format!("Name reported: {name}"),
        Some(_) => "Signature reported".into(),
    };
    section(k, vec![pad, note(k, "entries/signature-said", &said)])
}

/// The example `barcodes`.
pub(super) fn codes_to_scan(state: &Gallery, k: &Kit) -> El {
    let codes = state.entries.barcodes.iter();
    let codes = codes.map(|(label, code)| Barcode::new(*label, code).text(true).build(k));
    row()
        .w_full()
        .flex_wrap()
        .items_start()
        .gap(space::of(k).group)
        .children(codes.collect::<Vec<_>>())
}
