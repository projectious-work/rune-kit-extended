//! The line with the title and the buttons, and what opens over a list: the settings of the view, a
//! field, a record, and the choices or the days of one field.

use rune::{Drag, El, KeyEvent, ScrollSpec, Tx, TxHandler, col, el, icon, row, text, text_input};
use rune_kit::headless::TextField;
use rune_kit::{
    Button, ButtonVariant, ControlSize, IconButton, IconButtonVariant, SegmentedControl, glyphs,
};

use super::act::{Act, Open, RecordsState, Spot, What, by_text, steps_of, test_of};
use super::draw::Face;
use super::plan::Part;
use super::pointer::{Wire, group_name};
use crate::model::base::Id;
use crate::model::canvas::{
    FieldKind, FilterTest, Layout, RecordChoice, RecordField, RecordValue, TimeScale, date_of,
    day_of, month_from, weekday_of,
};
use crate::view::messages::{InputMessages, fill};
use crate::view::tokens::{Design, caption, segments};

/// The width of what opens over a list.
const WIDE: f32 = 320.0;
/// The most height that it has before it scrolls.
const HIGH: f32 = 460.0;
/// The least width of a list that shows its three layouts in the title line.
const ROOMY: f32 = 520.0;

/// What draws the buttons and what opens.
pub(super) struct Panels<'a, S> {
    pub(super) face: &'a Face<'a>,
    pub(super) wire: &'a Wire<S>,
    pub(super) state: &'a RecordsState,
}

impl<S: 'static> Panels<'_, S> {
    fn key(&self, part: &str) -> String {
        format!("{}/{part}", self.wire.key)
    }

    fn button(&self, label: &str, part: &str, on: Option<bool>, act: Act) -> El {
        let wire = self.wire.clone();
        let button = Button::new(label)
            .control_size(ControlSize::Small)
            .press_on_return(true)
            .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                wire.act(s, act.clone(), tx);
            }));
        let button = match on {
            Some(true) => button.pressed(true).variant(ButtonVariant::Contrast),
            Some(false) => button.pressed(false),
            None => button,
        };
        button.build(self.face.kit).key(self.key(part))
    }

    fn sign(&self, sign: &'static rune::Icon, label: &str, part: &str, act: Act) -> El {
        let wire = self.wire.clone();
        IconButton::new(sign)
            .variant(IconButtonVariant::Ghost)
            .side(self.face.sizes.row)
            .help(label.to_owned())
            .press_on_return(true)
            .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                wire.act(s, act.clone(), tx);
            }))
            .build(self.face.kit)
            .key(self.key(part))
            .label(label.to_owned())
    }

    /// The text field, if it writes this.
    fn field(&self, what: &What, label: &str) -> Option<El> {
        let draft = self.state.draft.as_ref().filter(|d| d.what == *what)?;
        let kit = self.face.kit;
        let layout = &self.face.layout;
        let [edits, keys, left] = std::array::from_fn(|_| self.wire.clone());
        let what = what.clone();
        let raw = text_input(&draft.edit, kit.ty.body)
            .color(kit.c.text_strong)
            .w_full()
            .on_edit_opt(move |s: &mut S| edits.state(s).draft.as_mut().map(|d| &mut d.edit))
            .on_key_preview(move |s: &mut S, event: &KeyEvent, tx| keys.writing(s, event, tx))
            .on_focus_change(move |s: &mut S, here, tx| {
                let own = left.state(s).draft.as_ref().is_some_and(|d| d.what == what);
                if !here && own {
                    left.blurred(s, tx);
                }
            });
        let input = TextField::wrap(raw)
            .single_line()
            .label(label.to_owned())
            .invalid(draft.wrong)
            .build()
            .key(self.wire.field());
        let edge = if draft.wrong {
            kit.c.danger.icon
        } else {
            self.face.tokens.chosen
        };
        Some(
            row()
                .items_center()
                .min_h(self.face.sizes.row)
                .grow(1.0)
                .min_w(0.0)
                .px(self.face.sizes.gap)
                .radius(layout.shape.small)
                .fill(self.face.ground())
                .border(layout.shape.line_strong, edge)
                .child(input),
        )
    }

    /// A text that becomes a field with a press.
    fn text(&self, what: What, part: &str, label: &str, shown: El) -> El {
        if let Some(field) = self.field(&what, label) {
            return field;
        }
        let wire = self.wire.clone();
        row()
            .key(self.key(part))
            .role("button")
            .label(label.to_owned())
            .focusable(true)
            .items_center()
            .min_h(self.face.sizes.row)
            .grow(1.0)
            .min_w(0.0)
            .px(self.face.sizes.gap)
            .radius(self.face.layout.shape.small)
            .border(self.face.layout.shape.line, self.face.kit.c.border_muted)
            .cursor(rune::Cursor::Text)
            .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                wire.act(s, Act::Write(what.clone(), None), tx);
            }))
            .child(shown)
    }

    /// The line with the title and, for the user in the list, the buttons.
    pub(super) fn head(&self, wide: f32) -> El {
        let face = self.face;
        let (kit, sizes, messages) = (face.kit, face.sizes, face.messages);
        let list = face.list;
        let titled = !list.title.trim().is_empty();
        let title = if titled {
            list.title.replace('\n', " ")
        } else {
            messages.untitled.clone()
        };
        let ink = if titled {
            kit.c.text_strong
        } else {
            kit.c.text_muted
        };
        let mut parts = Vec::new();
        let field = self.field(&What::Title, &messages.name);
        parts.push(field.unwrap_or_else(|| {
            let shown = face.line(title.clone(), kit.ty.ui_medium, ink);
            if !face.live {
                return row().grow(1.0).min_w(0.0).child(shown);
            }
            let wire = self.wire.clone();
            row()
                .key(self.key("title"))
                .role("button")
                .label(title)
                .focusable(true)
                .items_center()
                .min_h(sizes.row)
                .grow(1.0)
                .min_w(0.0)
                .cursor(rune::Cursor::Text)
                .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                    wire.act(s, Act::Write(What::Title, None), tx);
                }))
                .child(shown)
        }));
        let (shown, count) = (list.shown().len(), list.records().len());
        if shown < count {
            let known = [("shown", shown.to_string()), ("count", count.to_string())];
            let known = known
                .each_ref()
                .map(|(name, count)| (*name, count.as_str()));
            let words = fill(&messages.shown, &known);
            parts.push(
                text(words)
                    .font(caption(kit))
                    .color(kit.c.text_muted)
                    .single_line(),
            );
        }
        if face.live && !list.fields().is_empty() {
            if wide >= ROOMY {
                parts.push(self.layouts());
            }
            let open = self.state.open == Some(Open::View);
            let next = (!open).then_some(Open::View);
            parts.push(self.button(&messages.view, "view", Some(open), Act::Open(next)));
        }
        row()
            .items_center()
            .h(sizes.head())
            .w_full()
            .px(sizes.pad)
            .gap(sizes.gap)
            .children(parts)
    }

    fn layouts(&self) -> El {
        let messages = self.face.messages;
        let names = [&messages.table, &messages.board, &messages.timeline];
        let all = [Layout::Table, Layout::Columns, Layout::Timeline];
        let chosen = all
            .iter()
            .position(|layout| *layout == self.face.list.layout);
        let wire = self.wire.clone();
        let mut control = SegmentedControl::new(&names, chosen)
            .label(messages.layouts.clone())
            .key(self.key("layouts"));
        for (at, part) in ["table", "board", "timeline"].into_iter().enumerate() {
            control = control.segment_key(at, self.key(&format!("layout/{part}")));
        }
        let control = control
            .on_pick(move |s: &mut S, at: usize, tx: &mut Tx| {
                wire.act(s, Act::Layout(all[at]), tx);
            })
            .fit();
        row().child(control.build(&segments(self.face.kit)))
    }

    /// What a list without fields or without a field for its layout says, with a way out.
    pub(super) fn missing(&self) -> Option<El> {
        let list = self.face.list;
        let messages = self.face.messages;
        let (says, label, act) = if list.fields().is_empty() {
            (&messages.empty, &messages.start, Act::Start)
        } else if list.layout == Layout::Columns && list.column_field().is_none() {
            (&messages.no_columns, &messages.add_state, Act::AddState)
        } else if list.layout == Layout::Timeline && list.span_fields() == [None, None] {
            (&messages.no_days, &messages.add_days, Act::AddDays)
        } else {
            return None;
        };
        let words = text(says.clone())
            .font(self.face.kit.ty.body)
            .color(self.face.kit.c.text_muted)
            .wrap();
        let button = self
            .face
            .live
            .then(|| self.button(label, "begin", None, act));
        Some(
            col()
                .grow(1.0)
                .w_full()
                .items_center()
                .justify_center()
                .px(self.face.sizes.pad)
                .gap(self.face.sizes.pad)
                .child(words)
                .children(button),
        )
    }

    /// The text field over the part that it writes, inside the content.
    pub(super) fn inline(&self, plan: &super::plan::Plan<'_>) -> Option<(El, bool)> {
        let What::Cell(spot) = &self.state.draft.as_ref()?.what else {
            return None;
        };
        if self.state.open.is_some() {
            return None;
        }
        let list = self.face.list;
        let part = match list.layout {
            Layout::Table => Part::Cell(spot.record.clone(), spot.field.clone()),
            Layout::Columns => Part::Card(spot.record.clone()),
            Layout::Timeline => Part::Name(spot.record.clone()),
        };
        let [x, y, w, h] = plan.place(&part)?.area;
        let label = list.field(&spot.field).map_or("", |f| f.name.as_str());
        let high = h.min(self.face.sizes.row);
        let field = self.field(&What::Cell(spot.clone()), label)?;
        let side = list.layout == Layout::Timeline;
        Some((field.absolute(x, y).size(w, high), side))
    }

    /// What is open over the list, beside `anchor` in the list.
    pub(super) fn open(&self, plan: &super::plan::Plan<'_>) -> Option<El> {
        let face = self.face;
        let [width, _] = self.wire.size;
        let right = width - WIDE - face.sizes.pad;
        let top = face.sizes.head();
        let place = |part: &Part| {
            let [x, y, _, h] = plan.place(part)?.area;
            let [left, up, ..] = self.state.scroll;
            let fixed = matches!(part, Part::Field(_) | Part::Column(_));
            let y = if fixed { y } else { y - up };
            Some([x - left, top + y + h])
        };
        let (name, at, mut inner) = match &self.state.open {
            Some(Open::View) => ("settings", [right, top], self.settings()),
            Some(Open::Field(field)) => {
                let at = place(&Part::Field(field.clone())).unwrap_or([right, top]);
                ("field-menu", at, self.about(face.list.field(field)?))
            }
            Some(Open::Column(field, choice)) => {
                let field = face.list.field(field)?;
                let own = Some(RecordValue::Choice(choice.clone()));
                let column = plan.columns.iter().position(|group| group.value == own);
                let at = column.and_then(|column| place(&Part::Column(column)));
                let inner = self.column(field, field.choice(choice)?);
                ("column-menu", at.unwrap_or([right, top]), inner)
            }
            Some(Open::Sheet(record)) => ("sheet", [right, top], self.sheet(record)?),
            None => {
                let spot = self.state.pick.as_ref()?;
                let part = Part::Cell(spot.record.clone(), spot.field.clone());
                ("pick", place(&part)?, self.pick(spot)?)
            }
        };
        // What can be done with an entry stays in view.
        let last = (name == "sheet").then(|| inner.pop()).flatten();
        // It may reach over the lower edge of the list, but not over its sides.
        let left = at[0].clamp(0.0, (width - WIDE).max(0.0));
        let design = face.kit.ext::<Design>();
        let level = &design.level[2];
        let panel = col()
            .key(self.key(name))
            .role("group")
            .absolute(left, at[1])
            .w(WIDE)
            .radius(face.layout.shape.panel)
            .fill(blended(level.surface, face))
            .border(face.layout.shape.line, face.kit.c.border_base)
            // A press beside its parts is not one for the list or for the canvas.
            .on_drag(|_: &mut S, _: &mut Drag, _| {})
            .child(
                col()
                    .w_full()
                    .max_h(HIGH)
                    .scroll(ScrollSpec {
                        stick_bottom: false,
                    })
                    .child(
                        col()
                            .w_full()
                            .padding(face.sizes.pad)
                            .gap(face.sizes.pad)
                            .children(inner),
                    ),
            )
            .children(last.map(|row| {
                let line = face.layout.shape.line;
                let row = row.px(face.sizes.pad).py(face.sizes.pad);
                col()
                    .w_full()
                    .child(el().w_full().h(line).fill(face.kit.c.border_muted))
                    .child(row)
            }));
        Some(face.kit.elevate(panel, &level.shadow))
    }

    /// A line with what it is for and, below, its buttons.
    fn setting(&self, name: &str, parts: Vec<El>) -> El {
        let face = self.face;
        col()
            .role("group")
            .label(name.to_owned())
            .w_full()
            .gap(face.sizes.small)
            .child(
                text(name.to_owned())
                    .font(caption(face.kit))
                    .color(face.kit.c.text_muted)
                    .a11y_hidden(),
            )
            .child(
                row()
                    .w_full()
                    .flex_wrap()
                    .items_center()
                    .gap(face.sizes.gap)
                    .children(parts),
            )
    }

    fn settings(&self) -> Vec<El> {
        let list = self.face.list;
        let messages = self.face.messages;
        let mut out = Vec::new();
        if self.wire.size[0] < ROOMY {
            out.push(self.setting(&messages.layouts, vec![self.layouts()]));
        }
        let groups = || list.fields().iter().filter(|field| field.groups());
        if list.layout == Layout::Columns {
            let used = list.column_field().map(|field| &field.id);
            let of = |field: &RecordField| {
                let part = format!("columns/{}", field.id.key_part());
                let on = Some(used == Some(&field.id));
                self.button(&field.name, &part, on, Act::Columns(field.id.clone()))
            };
            out.push(self.setting(&messages.columns, groups().map(of).collect()));
            let field = list.column_field().filter(|f| !f.choices().is_empty());
            out.extend(field.map(|field| {
                let of = |(at, choice): (usize, &RecordChoice)| {
                    let open = Open::Column(field.id.clone(), choice.id.clone());
                    let part = format!("rules/{at}");
                    self.button(&choice.name, &part, None, Act::Open(Some(open)))
                };
                let all = field.choices().iter().enumerate().map(of);
                self.setting(&messages.column_rules, all.collect())
            }));
        }
        if list.layout == Layout::Timeline {
            out.extend(self.time_settings());
        }
        let used = list.section_field().map(|field| &field.id);
        let none = self.button(
            &messages.none,
            "sections/none",
            Some(used.is_none()),
            Act::Sections(None),
        );
        // The columns of cards are no headings over them too.
        let columns = list.column_field().map(|field| &field.id);
        let taken = columns.filter(|_| list.layout == Layout::Columns);
        let of = |field: &RecordField| {
            let part = format!("sections/{}", field.id.key_part());
            let on = Some(used == Some(&field.id));
            self.button(
                &field.name,
                &part,
                on,
                Act::Sections(Some(field.id.clone())),
            )
        };
        let sections = groups().filter(|field| Some(&field.id) != taken).map(of);
        out.push(self.setting(
            &messages.sections,
            [none].into_iter().chain(sections).collect(),
        ));
        out.extend(self.estimates());
        let sorts = list.fields().iter().map(|field| {
            let sort = list.sorts.iter().find(|sort| sort.field == field.id);
            let label = match sort {
                Some(sort) if sort.falling => format!("{} ↓", field.name),
                Some(_) => format!("{} ↑", field.name),
                None => field.name.clone(),
            };
            let part = format!("sort/{}", field.id.key_part());
            self.button(
                &label,
                &part,
                Some(sort.is_some()),
                Act::Sort(field.id.clone()),
            )
        });
        out.push(self.setting(&messages.sort, sorts.collect()));
        out.push(self.filters());
        out
    }

    /// Which number says how much work an entry is, where there is one.
    fn estimates(&self) -> Option<El> {
        let list = self.face.list;
        let messages = self.face.messages;
        let used = list.estimate_field().map(|field| &field.id);
        let numbers = list.fields().iter().filter(|f| f.kind == FieldKind::Number);
        let numbers = numbers.map(|field| {
            let part = format!("estimate/{}", field.id.key_part());
            let on = Some(used == Some(&field.id));
            let act = Act::Estimate(Some(field.id.clone()));
            self.button(&field.name, &part, on, act)
        });
        let mut parts: Vec<El> = numbers.collect();
        if parts.is_empty() {
            return None;
        }
        let on = Some(used.is_none());
        let none = self.button(&messages.none, "estimate/none", on, Act::Estimate(None));
        parts.insert(0, none);
        Some(self.setting(&messages.estimate, parts))
    }

    /// A column of cards: its name, its color, its limit and its rule.
    fn column(&self, field: &RecordField, choice: &RecordChoice) -> Vec<El> {
        let face = self.face;
        let messages = face.messages;
        let both = || (field.id.clone(), choice.id.clone());
        let line = |parts: [El; 2]| row().w_full().items_center().children(parts);
        let (of, id) = both();
        let name = self.text(
            What::Choice(of, id),
            "column-name",
            &format!("{}: {}", messages.name, choice.name),
            self.words_or(&choice.name, &messages.name),
        );
        let name = line([self.color(field, choice, "column-color"), name]);
        let (of, id) = both();
        let limit = choice
            .limit
            .map_or_else(String::new, |limit| limit.to_string());
        let said = if limit.is_empty() {
            &messages.no_limit
        } else {
            &limit
        };
        let limit = self.text(
            What::Limit(of, id),
            "column-limit",
            &format!("{}: {said}", messages.limit),
            self.words_or(&limit, &messages.no_limit),
        );
        let (of, id) = both();
        let rule = choice.rule.replace('\n', " ");
        let rule = self.text(
            What::Rule(of, id),
            "column-rule",
            &format!("{}: {rule}", messages.rule),
            self.words_or(&rule, &messages.no_rule),
        );
        let open = |open| Act::Open(open);
        let all = open(Some(Open::Field(field.id.clone())));
        vec![
            self.setting(&messages.name, vec![name]),
            self.setting(&messages.limit, vec![limit]),
            self.setting(&messages.rule, vec![rule]),
            row()
                .w_full()
                .gap(face.sizes.gap)
                .child(self.button(&messages.all_columns, "all-columns", None, all))
                .child(el().grow(1.0))
                .child(self.button(&messages.close, "close", None, open(None))),
        ]
    }

    /// The steps of a record, to tick, write, add and remove them.
    fn steps(&self, spot: &Spot) -> El {
        let face = self.face;
        let messages = face.messages;
        let steps = steps_of(face.list, spot);
        let lines = steps.iter().enumerate().map(|(at, step)| {
            let known = [("name", step.text.as_str())];
            let side = face.sizes.row;
            let wire = self.wire.clone();
            let act = Act::Tick(spot.clone(), at);
            let tick = row()
                .key(self.key(&format!("step/{at}/tick")))
                .role("checkbox")
                .label(fill(&messages.tick, &known))
                .checked(step.done)
                .focusable(true)
                .size(side, side)
                .items_center()
                .justify_center()
                .cursor(rune::Cursor::Pointer)
                .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                    wire.act(s, act.clone(), tx);
                }))
                .child(face.check(step.done));
            let shown = self.words_or(&step.text, &messages.new_step);
            let part = format!("step/{at}/text");
            row()
                .w_full()
                .items_center()
                .child(tick)
                .child(self.text(What::Step(spot.clone(), at), &part, &step.text, shown))
                .child(self.sign(
                    &glyphs::CLOSE,
                    &fill(&messages.remove, &known),
                    &format!("step/{at}/remove"),
                    Act::RemoveStep(spot.clone(), at),
                ))
        });
        let mut lines: Vec<El> = lines.collect();
        let new = What::Step(spot.clone(), steps.len());
        let words = &messages.new_step;
        let shown = self.words_or("", words);
        lines.push(
            row()
                .w_full()
                .child(self.text(new, "new-step", words, shown)),
        );
        col().w_full().gap(face.sizes.small).children(lines)
    }

    fn time_settings(&self) -> Vec<El> {
        let list = self.face.list;
        let messages = self.face.messages;
        let scales = [&messages.days, &messages.weeks, &messages.months];
        let scales = TimeScale::ALL.into_iter().zip(scales).enumerate();
        let scales = scales.map(|(at, (scale, name))| {
            let on = Some(list.scale == scale);
            self.button(name, &format!("scale/{at}"), on, Act::Scale(scale))
        });
        let mut out = vec![self.setting(&messages.scale, scales.collect())];
        let used = list.span_fields();
        for (at, name) in [&messages.start_field, &messages.end_field]
            .into_iter()
            .enumerate()
        {
            let dates = list.fields().iter().filter(|f| f.kind == FieldKind::Date);
            let of = |field: &RecordField| {
                let on = used[at] == Some(&field.id);
                let part = format!("span/{at}/{}", field.id.key_part());
                let next = (!on).then(|| field.id.clone());
                self.button(&field.name, &part, Some(on), Act::Span(at, next))
            };
            out.push(self.setting(name, dates.map(of).collect()));
        }
        out
    }

    fn filters(&self) -> El {
        let list = self.face.list;
        let messages = self.face.messages;
        let fields = list.fields().iter().map(|field| {
            let on = list.filters.iter().any(|filter| filter.field == field.id);
            let open = self.state.test.as_ref() == Some(&field.id);
            let part = format!("filter/{}", field.id.key_part());
            self.button(
                &field.name,
                &part,
                Some(on || open),
                Act::Test(field.id.clone()),
            )
        });
        let mut out = vec![self.setting(&messages.filter, fields.collect())];
        let shown = self.state.test.as_ref().and_then(|test| list.field(test));
        out.extend(shown.map(|field| self.test(field)));
        if !list.filters.is_empty() {
            out.push(row().child(self.button(
                &messages.clear,
                "filter-clear",
                None,
                Act::ClearFilters,
            )));
        }
        col().w_full().gap(self.face.sizes.gap).children(out)
    }

    /// The filter of one field: its groups, a text, or a least and a greatest value.
    fn test(&self, field: &RecordField) -> El {
        let messages = self.face.messages;
        let list = self.face.list;
        if field.groups() {
            let allowed = list.filters.iter().find(|f| f.field == field.id);
            let allowed = match allowed.map(|filter| &filter.test) {
                Some(FilterTest::OneOf(all)) => all.as_slice(),
                _ => &[],
            };
            let groups = list.groups_by(field);
            let groups = groups.iter().enumerate().map(|(at, group)| {
                let name = group_name(group, &field.name, messages);
                let on = Some(allowed.contains(&group.value));
                let act = Act::Allow(field.id.clone(), group.value.clone());
                self.button(&name, &format!("allow/{at}"), on, act)
            });
            return self.setting(&field.name, groups.collect());
        }
        let edge = |high: bool, label: &str, part: &str| {
            let what = if high {
                What::High(field.id.clone())
            } else {
                What::Low(field.id.clone())
            };
            let shown = test_of(list, &field.id, high, self.wire.decimal);
            let shown = self.words_or(&shown, label);
            self.text(what, part, &format!("{}: {label}", field.name), shown)
        };
        let parts = if by_text(&field.kind) {
            vec![edge(false, &messages.contains, "low")]
        } else {
            let from = edge(false, &messages.from, "low");
            vec![from, edge(true, &messages.to, "high")]
        };
        self.setting(&field.name, parts)
    }

    /// A text, or in its place what belongs there.
    fn words_or(&self, words: &str, label: &str) -> El {
        let kit = self.face.kit;
        if words.is_empty() {
            self.face.line(label, kit.ty.body, kit.c.text_muted)
        } else {
            self.face.line(words, kit.ty.body, kit.c.text_base)
        }
    }

    /// A field: its name, its kind, its choices and what can be done with it.
    fn about(&self, field: &RecordField) -> Vec<El> {
        let messages = self.face.messages;
        let name = self.words_or(&field.name, &messages.name);
        let name = self.text(
            What::Field(field.id.clone()),
            "field-name",
            &messages.name,
            name,
        );
        let mut out = vec![self.setting(&messages.name, vec![name])];
        let first = self
            .face
            .list
            .fields()
            .first()
            .is_some_and(|f| f.id == field.id);
        if !first {
            let kinds = [
                (&messages.kind_text, FieldKind::Text),
                (&messages.kind_number, FieldKind::Number),
                (&messages.kind_date, FieldKind::Date),
                (
                    &messages.kind_choice,
                    FieldKind::Choice(field.choices().to_vec()),
                ),
                (&messages.kind_person, FieldKind::Person),
                (&messages.kind_check, FieldKind::Check),
                (&messages.kind_tasks, FieldKind::Tasks),
            ];
            let kinds = kinds.into_iter().enumerate().map(|(at, (name, kind))| {
                let on = std::mem::discriminant(&kind) == std::mem::discriminant(&field.kind);
                let act = Act::Kind(field.id.clone(), kind);
                self.button(name, &format!("kind/{at}"), Some(on), act)
            });
            out.push(self.setting(&messages.kind, kinds.collect()));
        }
        if matches!(field.kind, FieldKind::Choice(_)) {
            out.push(self.choices(field));
        }
        if !first {
            let known = [("name", field.name.as_str())];
            let id = &field.id;
            out.push(
                row()
                    .w_full()
                    .items_center()
                    .gap(self.face.sizes.gap)
                    .child(self.sign(
                        &glyphs::CHEVRON_LEFT,
                        &fill(&messages.earlier, &known),
                        "field-earlier",
                        Act::MoveField(id.clone(), -1),
                    ))
                    .child(self.sign(
                        &glyphs::CHEVRON_RIGHT,
                        &fill(&messages.later, &known),
                        "field-later",
                        Act::MoveField(id.clone(), 1),
                    ))
                    .child(el().grow(1.0))
                    .child(self.button(
                        &fill(&messages.remove, &known),
                        "field-remove",
                        None,
                        Act::RemoveField(id.clone()),
                    )),
            );
        }
        out
    }

    /// The button that gives a choice its next color.
    fn color(&self, field: &RecordField, choice: &RecordChoice, part: &str) -> El {
        let face = self.face;
        let wire = self.wire.clone();
        let next = Act::Color(field.id.clone(), choice.id.clone());
        let side = face.sizes.row;
        row()
            .key(self.key(part))
            .role("button")
            .label(fill(&face.messages.color, &[("name", &choice.name)]))
            .focusable(true)
            .size(side, side)
            .items_center()
            .justify_center()
            .cursor(rune::Cursor::Pointer)
            .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                wire.act(s, next.clone(), tx);
            }))
            .child(
                el().size(face.layout.icon.regular, face.layout.icon.regular)
                    .radius(face.layout.shape.small)
                    .fill(face.area(choice.color))
                    .border(face.layout.shape.line, face.ink(choice.color)),
            )
    }

    /// The choices of a field, to name, color, move and remove them.
    fn choices(&self, field: &RecordField) -> El {
        let face = self.face;
        let messages = face.messages;
        let lines = field.choices().iter().enumerate().map(|(at, choice)| {
            let known = [("name", choice.name.as_str())];
            let (of, id) = (field.id.clone(), choice.id.clone());
            let color = self.color(field, choice, &format!("choice/{at}/color"));
            let what = What::Choice(of.clone(), id.clone());
            let shown = self.words_or(&choice.name, &messages.name);
            let part = format!("choice/{at}/name");
            row()
                .w_full()
                .items_center()
                .child(color)
                .child(self.text(what, &part, &choice.name, shown))
                .child(self.sign(
                    &glyphs::CHEVRON_UP,
                    &fill(&messages.earlier, &known),
                    &format!("choice/{at}/earlier"),
                    Act::MoveChoice(of.clone(), id.clone(), -1),
                ))
                .child(self.sign(
                    &glyphs::CLOSE,
                    &fill(&messages.remove, &known),
                    &format!("choice/{at}/remove"),
                    Act::RemoveChoice(of, id),
                ))
        });
        let mut lines: Vec<El> = lines.collect();
        lines.push(self.new_choice(field, None));
        self.setting(&messages.choices, lines)
    }

    fn new_choice(&self, field: &RecordField, record: Option<&Id>) -> El {
        let words = &self.face.messages.new_choice;
        let shown = self.words_or("", words);
        let what = What::NewChoice(field.id.clone(), record.cloned());
        row()
            .w_full()
            .child(self.text(what, "new-choice", words, shown))
    }

    /// All fields of a record.
    fn sheet(&self, record: &Id) -> Option<Vec<El>> {
        let face = self.face;
        let messages = face.messages;
        let of = face.list.record(record)?;
        let mut out = Vec::new();
        for field in face.list.fields() {
            let spot = Spot {
                record: record.clone(),
                field: field.id.clone(),
            };
            if field.kind == FieldKind::Tasks {
                out.push(self.setting(&field.name, vec![self.steps(&spot)]));
                continue;
            }
            let value = of.values.get(&field.id);
            let shown = match (&field.kind, value) {
                (FieldKind::Check, value) => face.value(field, value),
                (_, Some(value)) => face.value(field, Some(value)),
                (_, None) => self.words_or("", "–"),
            };
            let said = value.map_or_else(String::new, |value| face.words(field, value));
            let label = format!("{}: {said}", field.name);
            let part = format!("sheet/{}", field.id.key_part());
            let line = self
                .field(&What::Cell(spot.clone()), &field.name)
                .unwrap_or_else(|| self.sheet_line(&spot, &part, &label, shown));
            let mut parts = vec![line];
            if self.state.pick.as_ref() == Some(&spot) {
                parts.extend(self.pick(&spot)?);
            }
            out.push(self.setting(&field.name, parts));
        }
        out.push(
            row()
                .w_full()
                .flex_wrap()
                .gap(face.sizes.gap)
                .child(self.button(
                    &messages.duplicate,
                    "duplicate",
                    None,
                    Act::Duplicate(record.clone()),
                ))
                .child(self.take_out(record))
                .child(self.button(
                    &messages.remove_entry,
                    "remove-entry",
                    None,
                    Act::Remove(record.clone()),
                ))
                .child(el().grow(1.0))
                .child(self.button(&messages.close, "close", None, Act::Open(None))),
        );
        Some(out)
    }

    /// The button that makes a card on the canvas of a record.
    fn take_out(&self, record: &Id) -> El {
        let wire = self.wire.clone();
        let record = record.clone();
        Button::new(self.face.messages.take_out.as_str())
            .control_size(ControlSize::Small)
            .press_on_return(true)
            .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                wire.take_out(s, &record, tx);
            }))
            .build(self.face.kit)
            .key(self.key("take-out"))
    }

    fn sheet_line(&self, spot: &Spot, part: &str, label: &str, shown: El) -> El {
        let wire = self.wire.clone();
        let act = Act::Use(spot.clone());
        row()
            .key(self.key(part))
            .role("button")
            .label(label.to_owned())
            .focusable(true)
            .items_center()
            .min_h(self.face.sizes.row)
            .w_full()
            .px(self.face.sizes.gap)
            .radius(self.face.layout.shape.small)
            .border(self.face.layout.shape.line, self.face.kit.c.border_muted)
            .cursor(rune::Cursor::Pointer)
            .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                wire.act(s, act.clone(), tx);
            }))
            .child(shown)
    }

    /// The choices or the days for a field of a record.
    fn pick(&self, spot: &Spot) -> Option<Vec<El>> {
        let list = self.face.list;
        let field = list.field(&spot.field)?;
        let value = list.record(&spot.record)?.values.get(&spot.field);
        Some(match field.kind {
            FieldKind::Choice(_) => self.pick_choice(field, spot, value),
            FieldKind::Date => self.pick_day(field, spot, value),
            FieldKind::Tasks => vec![self.steps(spot)],
            _ => return None,
        })
    }

    fn pick_choice(
        &self,
        field: &RecordField,
        spot: &Spot,
        value: Option<&RecordValue>,
    ) -> Vec<El> {
        let face = self.face;
        let line = |part: &str, name: &str, on: bool, act: Act, shown: El| {
            let wire = self.wire.clone();
            let sign = on
                .then(|| icon(&glyphs::CHECK, face.layout.icon.small).color(face.kit.c.icon_muted));
            row()
                .key(self.key(part))
                .role("option")
                .label(name.to_owned())
                .checked(on)
                .focusable(true)
                .w_full()
                .min_h(face.sizes.row)
                .items_center()
                .gap(face.sizes.gap)
                .px(face.sizes.gap)
                .radius(face.layout.shape.small)
                .hover_fill(face.kit.c.hover)
                .cursor(rune::Cursor::Pointer)
                .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                    wire.act(s, act.clone(), tx);
                }))
                .child(shown)
                .child(el().grow(1.0))
                .children(sign)
        };
        let mut lines: Vec<El> = Vec::new();
        for (at, choice) in field.choices().iter().enumerate() {
            let own = RecordValue::Choice(choice.id.clone());
            let on = value == Some(&own);
            let act = Act::Set(spot.clone(), Some(own));
            let chip = face.chip(&choice.name, choice.color);
            lines.push(line(&format!("pick/{at}"), &choice.name, on, act, chip));
        }
        let none = &face.messages.none;
        let shown = self.words_or("", none);
        let act = Act::Set(spot.clone(), None);
        lines.push(line("pick/none", none, value.is_none(), act, shown));
        vec![
            col()
                .role("listbox")
                .label(field.name.clone())
                .w_full()
                .children(lines),
            self.new_choice(field, Some(&spot.record)),
        ]
    }

    /// A month to choose a day in, and the day as a text.
    fn pick_day(&self, field: &RecordField, spot: &Spot, value: Option<&RecordValue>) -> Vec<El> {
        let face = self.face;
        let words = face.kit.ext::<InputMessages>();
        let first = month_from(self.state.month, 0);
        let title = date_of(first).map_or_else(String::new, |(year, month, _)| {
            face.written.month(year, month)
        });
        let chosen = match value {
            Some(RecordValue::Date(day)) => Some(*day),
            _ => None,
        };
        let head = row()
            .w_full()
            .items_center()
            .child(self.sign(
                &glyphs::CHEVRON_LEFT,
                &words.date_previous_month,
                "month/previous",
                Act::Month(month_from(first, -1)),
            ))
            .child(row().grow(1.0).justify_center().child(face.line(
                title,
                face.kit.ty.ui_medium,
                face.kit.c.text_base,
            )))
            .child(self.sign(
                &glyphs::CHEVRON_RIGHT,
                &words.date_next_month,
                "month/next",
                Act::Month(month_from(first, 1)),
            ));
        let mut weeks = vec![
            row()
                .w_full()
                .children(face.weekdays().into_iter().map(|name| {
                    row()
                        .grow(1.0)
                        .flex_basis(0.0)
                        .justify_center()
                        .child(face.line(name, caption(face.kit), face.kit.c.text_muted))
                })),
        ];
        let start = first - i64::from(weekday_of(first));
        let end = month_from(first, 1);
        let mut monday = start;
        while monday < end {
            let days = (monday..monday + 7).map(|day| self.day(spot, day, first, end, chosen));
            weeks.push(row().w_full().children(days.collect::<Vec<_>>()));
            monday += 7;
        }
        let typed = What::Cell(spot.clone());
        let shown = chosen.map_or_else(String::new, |day| face.day(day));
        let shown = self.words_or(&shown, &words.date_choose);
        let mut out = Vec::new();
        // In the sheet, the line above the month is the text already.
        if self.state.open.is_none() {
            out.push(
                row()
                    .w_full()
                    .child(self.text(typed, "day-text", &field.name, shown)),
            );
        }
        out.push(
            col()
                .w_full()
                .gap(face.sizes.small)
                .child(head)
                .children(weeks),
        );
        out.push(row().child(self.button(
            &face.messages.no_date,
            "no-date",
            None,
            Act::Set(spot.clone(), None),
        )));
        out
    }

    fn day(&self, spot: &Spot, day: i64, first: i64, end: i64, chosen: Option<i64>) -> El {
        let face = self.face;
        let place = row()
            .grow(1.0)
            .flex_basis(0.0)
            .h(face.sizes.row)
            .items_center()
            .justify_center();
        let Some((year, month, date)) = date_of(day).filter(|_| (first..end).contains(&day)) else {
            return place;
        };
        let on = chosen == Some(day);
        let wire = self.wire.clone();
        let act = Act::Set(
            spot.clone(),
            day_of(year, month, date).map(RecordValue::Date),
        );
        let ink = if on {
            face.ink(crate::model::canvas::Hue::Blue)
        } else {
            face.kit.c.text_base
        };
        let mut out = place
            .key(self.key(&format!("day/{date}")))
            .role("button")
            .label(face.day(day))
            .focusable(true)
            .radius(face.layout.shape.small)
            .hover_fill(face.kit.c.hover)
            .cursor(rune::Cursor::Pointer)
            .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                wire.act(s, act.clone(), tx);
            }))
            .child(face.line(date.to_string(), face.kit.ty.body, ink));
        if on {
            out = out
                .fill(face.area(crate::model::canvas::Hue::Blue))
                .checked(true);
        }
        if face.today == Some(day) {
            out = out.border(
                face.layout.shape.line,
                face.ink(crate::model::canvas::Hue::Red),
            );
        }
        out
    }
}

fn blended<'a>(surface: rune::Color, face: &Face<'a>) -> rune::Color {
    crate::view::tokens::blend(surface, face.ground())
}
