//! Whole screens made of many components, as kitchen sinks of web frameworks show them.

use std::borrow::Cow;

use rune::{Align, El, SurfaceFit, TextEdit, TextStyle, Tx, col, el, row, text};
use rune_kit_extended::rune_kit::*;

use super::helpers::flex;
use super::{close, is_open, toggle};
use rune_kit_extended::view::theme_projectious::rune_theme_projectious::icons as t;

use super::super::{G, looks};

/// State of the screens.
pub struct Screens {
    name: TextEdit,
    email: TextEdit,
    password: TextEdit,
    about: TextEdit,
    seats: NumberFieldState,
    start: DateFieldState,
    /// The form was sent at least once, so it shows its errors.
    checked: bool,
    sent: bool,
    pub projects: TableState,
    hovered: Option<usize>,
}

impl Default for Screens {
    fn default() -> Self {
        Screens {
            name: TextEdit::new(""),
            email: TextEdit::new("ada@example"),
            password: TextEdit::new(""),
            about: TextEdit::new(""),
            seats: NumberFieldState::new(Some(5.0)),
            start: DateFieldState::new(DateValue::new(2027, 1, 15)),
            checked: false,
            sent: false,
            projects: TableState::new().key("projects"),
            hovered: None,
        }
    }
}

#[cfg(test)]
impl Screens {
    pub fn shows_errors(&self) -> bool {
        self.checked && !self.sent
    }

    pub fn is_sent(&self) -> bool {
        self.sent
    }

    pub fn fill_in(&mut self) {
        self.name = TextEdit::new("Ada Lovelace");
        self.email = TextEdit::new("ada@example.com");
        self.password = TextEdit::new("not a real one");
    }
}

/// The brand's heading family in any size.
pub(crate) fn heading(k: &Kit, size: f32, weight: f32) -> TextStyle {
    TextStyle { size, weight, line_height: (size * 1.3).round(), ..k.ty.ui_medium }
}

fn panel(k: &Kit) -> El {
    col().w_full().padding(24.0).gap(20.0).radius(k.radius.xl).fill(k.c.layer_01).border(1.0, k.c.border_base)
}

fn section(k: &Kit, title: &str, lead: &str) -> El {
    panel(k).child(
        col()
            .gap(4.0)
            .child(text(title.to_owned()).font(heading(k, 18.0, 600.0)).color(k.c.text_strong))
            .child(text(lead.to_owned()).font(k.ty.text_small).color(k.c.text_muted).wrap()),
    )
}

/// Two columns that become one where there is no room.
fn pair(left: El, right: El) -> El {
    let half = |child: El| col().w(0.0).grow(1.0).min_w(240.0).child(child);
    row().w_full().gap(20.0).flex_wrap().child(half(left)).child(half(right))
}

fn field(label: &str, help: &str, error: Option<&str>, control: El, k: &Kit) -> El {
    let field = Field::new().label(label).control(control).error_opt(error);
    // An error takes the place of the help.
    if error.is_some() || help.is_empty() { field.build(k) } else { field.suffix(help).build(k) }
}

fn choice(s: &G, k: &Kit, layer: &mut Vec<El>, key: &'static str, label: &str, options: &[&str]) -> El {
    let current = s.pick.get(key).cloned();
    Select::new(key, options)
        .label(label)
        .placeholder("Please choose")
        .appearance(SelectAppearance::Field)
        // As high as the text fields beside it; Rune's own height is 28.
        .control_size(ControlSize::Regular)
        .fill()
        .current(current.as_deref())
        .open(is_open(s, key))
        .on_toggle(toggle(key))
        .on_close(close)
        .on_choose(move |s: &mut G, value: &str, _: &mut Tx| {
            s.pick.insert(key.to_owned(), value.to_owned());
            s.open = None;
        })
        .build(k, layer)
}

/// The first thing that is wrong with each field of the form.
struct Errors {
    name: Option<&'static str>,
    email: Option<&'static str>,
    password: Option<&'static str>,
    role: Option<&'static str>,
    terms: Option<&'static str>,
}

fn errors(s: &G) -> Errors {
    let form = &s.screens;
    let email_ok = form
        .email
        .text
        .split_once('@')
        .is_some_and(|(user, host)| !user.is_empty() && host.contains('.') && !host.ends_with('.'));
    Errors {
        name: form.name.text.trim().is_empty().then_some("Enter your name."),
        email: (!email_ok).then_some("Enter an address such as ada@example.com."),
        password: (form.password.text.chars().count() < 8).then_some("Use at least 8 characters."),
        role: s.pick.get("form-role").is_none().then_some("Choose a role."),
        terms: (!s.is("form-terms")).then_some("Agree to the terms to continue."),
    }
}

impl Errors {
    fn count(&self) -> usize {
        [self.name, self.email, self.password, self.role, self.terms].iter().flatten().count()
    }
}

/// A sign-up form with every standard control.
pub(super) fn form(s: &G, k: &Kit, layer: &mut Vec<El>) -> El {
    let f = &s.screens;
    let all = errors(s);
    let shown = |error: Option<&'static str>| error.filter(|_| f.checked);

    let name = TextInput::new(&f.name)
        .label("Name")
        .placeholder("Ada Lovelace")
        .width(None)
        .invalid(shown(all.name).is_some())
        .on_edit(|s: &mut G| &mut s.screens.name)
        .build(k)
        .key("form-name");
    let email = TextInput::new(&f.email)
        .label("Email")
        .placeholder("ada@example.com")
        .width(None)
        .invalid(shown(all.email).is_some())
        .on_edit(|s: &mut G| &mut s.screens.email)
        .build(k)
        .key("form-email");
    let password = TextInput::new(&f.password)
        .label("Password")
        .secure()
        .width(None)
        .invalid(shown(all.password).is_some())
        .on_edit(|s: &mut G| &mut s.screens.password)
        .build(k)
        .key("form-password");
    let role = choice(s, k, layer, "form-role", "Role", &["Design", "Development", "Management", "Research"]);
    let account = section(k, "Your account", "You use these details to sign in.")
        .child(pair(
            field("Name", "", shown(all.name), name, k),
            field("Email", "We send a link to confirm it.", shown(all.email), email, k),
        ))
        .child(pair(
            field("Password", "At least 8 characters.", shown(all.password), password, k),
            field("Role", "", shown(all.role), role, k),
        ));

    let plan = s.picked("form-plan", "team");
    let plans = [
        ("solo", "Solo", "One person, three projects."),
        ("team", "Team", "Shared projects for up to 50 people."),
        ("company", "Company", "Single sign-on and an audit log."),
    ]
    .into_iter()
    .fold(RadioGroup::new().label("Plan"), |group, (value, label, description)| {
        group.item(RadioItem::new(label, plan == value).description(description).on_select(move |s: &mut G| {
            s.pick.insert("form-plan".into(), value.into());
        }))
    });
    let seats = NumberField::new(&f.seats)
        .label("Seats")
        .range(1.0..=50.0)
        .integer()
        .stepper(true)
        .on_edit(|s: &mut G| &mut s.screens.seats)
        .build(k)
        .key("form-seats");
    let start = DateField::new(&f.start).label("Start date").on_edit(|s: &mut G| &mut s.screens.start).build(k, layer);
    let budget = s.value("form-budget", 40.0);
    let budget_text = format!("{budget:.0} € each month");
    let slider = Slider::new("form-budget", budget)
        .range(0.0..=200.0)
        .step(5.0)
        .label("Budget")
        .hide_label()
        .value_text(budget_text.clone())
        .fill()
        .on_change(|s: &mut G, value, _| s.set_value("form-budget", value))
        .build(k);
    let plan = section(k, "Your plan", "You can change it at any time.")
        .child(plans.build(k))
        .child(pair(field("Seats", "From 1 to 50.", None, seats, k), field("Start date", "", None, start, k)))
        .child(field("Budget", &budget_text, None, slider, k));

    let about = TextArea::new(&f.about)
        .label("What do you want to do?")
        .placeholder("A few words help us to set up your first project.")
        .rows(4)
        .width(None)
        .on_edit(|s: &mut G| &mut s.screens.about)
        .build(k)
        .key("form-about");
    let toggle_key = |key: &'static str| move |s: &mut G| s.flip(key);
    let mut agree = col().gap(8.0).child(
        Checkbox::new(s.is("form-terms"))
            .label("I agree to the terms of use")
            .on_toggle(toggle_key("form-terms"))
            .build(k)
            .key("form-terms"),
    );
    if let Some(error) = shown(all.terms) {
        agree = agree.child(text(error).font(k.ty.small).color(k.c.danger.fg));
    }
    let more = section(k, "Anything else?", "Everything here is optional, except the terms.")
        .child(field("What do you want to do?", "", None, about, k))
        .child(
            Switch::new(s.is("form-news"))
                .label("Send me news once a month")
                .on_toggle(toggle_key("form-news"))
                .build(k)
                .key("form-news"),
        )
        .child(agree);

    let actions = row()
        .w_full()
        .gap(12.0)
        .center_y()
        .child(
            Button::new("Create account")
                .variant(ButtonVariant::Submit)
                .control_size(ControlSize::Large)
                .on_press(|s: &mut G| {
                    s.screens.checked = true;
                    s.screens.sent = errors(s).count() == 0;
                })
                .build(k)
                .key("form-send"),
        )
        .child(
            Button::new("Reset")
                .control_size(ControlSize::Large)
                .on_press(|s: &mut G| {
                    s.screens = Screens::default();
                    s.pick.retain(|key, _| !key.starts_with("form-"));
                    s.on.retain(|key| !key.starts_with("form-"));
                    s.values.remove("form-budget");
                })
                .build(k)
                .key("form-reset"),
        );

    let mut page = col().w_full().gap(24.0);
    if f.sent {
        page = page.child(
            Callout::success()
                .title("Your account is ready")
                .description(format!("Welcome, {}. This is an example, so nothing was sent.", f.name.text.trim()))
                .build(k),
        );
    } else if f.checked && all.count() > 0 {
        let title = match all.count() {
            1 => "One entry needs your attention".to_owned(),
            n => format!("{n} entries need your attention"),
        };
        page = page.child(Callout::danger().title(title).description("They are marked below.").build(k));
    }
    page.child(account).child(plan).child(more).child(actions)
}

/// A settings page: rows with a title, a sentence and a control.
pub(super) fn settings(s: &G, k: &Kit, layer: &mut Vec<El>) -> El {
    let switch = |key: &'static str, label: &str, default: bool| {
        // The set holds the keys that differ from their default.
        Switch::new(s.is(key) != default)
            .label(label)
            .hide_label()
            .on_toggle(move |s: &mut G| s.flip(key))
            .build(k)
            .key(key)
    };
    let line = |icon: &'static rune::Icon, key: &str, title: &str, description: &str, control: El| {
        ListRow::new(title)
            .key(key.to_owned())
            .leading(rune::icon(icon, 20.0).color(k.c.icon_muted))
            .description(description)
            .trailing(control)
            .build(k)
    };
    let segments = |key: &'static str, label: &str, names: &'static [&'static str]| {
        let picked = s.picked(key, "0").parse().unwrap_or(0);
        SegmentedControl::new(names, Some(picked))
            .label(label)
            .fit()
            .on_pick(move |s: &mut G, i: usize, _: &mut Tx| {
                s.pick.insert(key.to_owned(), i.to_string());
            })
            .build(k)
            .key(key)
    };
    let volume = s.value("set-volume", 60.0);
    let slider = Slider::new("set-volume", volume)
        .range(0.0..=100.0)
        .label("Volume")
        .hide_label()
        .value_text(format!("{volume:.0}%"))
        .width(180.0)
        .on_change(|s: &mut G, value, _| s.set_value("set-volume", value))
        .build(k);
    let language =
        col().w(200.0).child(choice(s, k, layer, "set-language", "Language", &["Deutsch", "English", "Français"]));

    let general = section(k, "General", "Language and density of this workspace.")
        .child(line(&t::WORLD, "row-language", "Language", "Also changes dates and numbers.", language))
        .child(line(
            &t::LAYOUT_DASHBOARD,
            "row-density",
            "Density",
            "How much space rows take.",
            segments("set-density", "Density", &["Roomy", "Regular", "Compact"]),
        ));
    let messages = section(k, "Notifications", "Decide what may interrupt you.")
        .child(line(
            &t::BELL,
            "row-mentions",
            "Mentions",
            "Someone writes your name.",
            switch("set-mentions", "Mentions", true),
        ))
        .child(line(
            &t::MAIL,
            "row-digest",
            "Weekly summary",
            "One message on Monday.",
            switch("set-digest", "Weekly summary", false),
        ))
        .child(line(&t::MUSIC, "row-volume", "Volume", "For sounds of this application.", slider));
    Dialog::new("set-delete-dialog", "Delete workspace?")
        .description("All projects and files go. This is an example, so nothing is deleted.")
        .width(440.0)
        .fit()
        .open(is_open(s, "set-delete-dialog"))
        .on_close(close)
        .footer(
            row()
                .gap(8.0)
                .child(Button::new("Cancel").variant(ButtonVariant::Ghost).on_press(close).build(k).key("set-delete-no"))
                .child(Button::new("Delete").variant(ButtonVariant::Danger).on_press(close).build(k).key("set-delete-yes")),
        )
        .build(k, layer);
    let danger = section(k, "Delete workspace", "Removes all projects and files. This cannot be undone.").child(
        row().child(
            Button::new("Delete workspace…")
                .variant(ButtonVariant::Danger)
                .on_press(toggle("set-delete-dialog"))
                .build(k)
                .key("set-delete"),
        ),
    );
    col().w_full().gap(24.0).child(general).child(messages).child(danger)
}

const PROJECTS: [(&str, &str, &str, f32, &str); 6] = [
    ("Website relaunch", "Mara Lind", "On track", 0.72, "14 Jan"),
    ("Mobile app", "Tom Berger", "At risk", 0.41, "2 Feb"),
    ("Data migration", "Ines Kaya", "Late", 0.88, "20 Dec"),
    ("Design system", "Paul Okoro", "On track", 0.55, "11 Mar"),
    ("Customer portal", "Mara Lind", "Done", 1.0, "1 Dec"),
    ("Accessibility review", "Jo Weber", "On track", 0.3, "28 Feb"),
];

/// Figures, charts, a table and a list, as a project tool shows them.
pub(super) fn dashboard(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let figure = |icon: &'static rune::Icon, name: &str, value: &str, change: &str, good: bool| {
        let tone = if good { &k.c.success } else { &k.c.warning };
        panel(k)
            .w(0.0)
            .grow(1.0)
            .min_w(172.0 * k.text_scale())
            .padding(20.0)
            .gap(8.0)
            .child(
                row()
                    .w_full()
                    .center_y()
                    .justify_between()
                    .child(text(name.to_owned()).font(k.ty.text_small).color(k.c.text_muted))
                    .child(rune::icon(icon, 20.0).color(k.c.icon_muted)),
            )
            .child(text(value.to_owned()).font(heading(k, 30.0, 700.0)).color(k.c.text_strong))
            .child(row().child(Badge::new(change.to_owned()).colors(tone.bg, tone.fg, None).build(k)))
    };
    // Two pairs: four beside each other, or two and two, but never three and one.
    let two = |left: El, right: El| {
        row().w(0.0).grow(1.0).min_w(360.0).gap(16.0).flex_wrap().items_stretch().child(left).child(right)
    };
    let figures = row()
        .w_full()
        .gap(16.0)
        .flex_wrap()
        .child(two(
            figure(&t::BRIEFCASE, "Open projects", "12", "2 more", true),
            figure(&t::CIRCLE_CHECK, "Finished tasks", "348", "18% more", true),
        ))
        .child(two(
            figure(&t::CLOCK, "Hours booked", "1,204", "4% more", true),
            figure(&t::ALERT_TRIANGLE, "Late", "1", "Data migration", false),
        ));

    let charts = looks::chart(s, k);
    let load = LineChart::new("dash-load")
        .label("Finished tasks per week")
        .labels(["W 46", "W 47", "W 48", "W 49", "W 50", "W 51"])
        .series("Planned", [40.0, 48.0, 52.0, 60.0, 64.0, 70.0])
        .series("Finished", [38.0, 45.0, 55.0, 58.0, 71.0, 81.0])
        .format(|value| format!("{value:.0}"))
        .hovered(s.screens.hovered)
        .on_hover(|s: &mut G, i| s.screens.hovered = i)
        .build(&charts);
    let teams = BarChart::new("dash-teams")
        .label("Hours by team")
        .bar("Development", 540.0)
        .bar("Design", 310.0)
        .bar("Research", 204.0)
        .bar("Management", 150.0)
        .horizontal()
        .build(&charts);
    let half = |child: El| child.w(0.0).grow(1.0).min_w(320.0);
    let charts = row()
        .w_full()
        .gap(16.0)
        .flex_wrap()
        .child(half(section(k, "Finished tasks", "Per week, planned and real.").child(load)))
        .child(half(section(k, "Hours by team", "December so far.").child(teams)));

    let (good, risk, late, muted) = (k.c.success.fg, k.c.warning.fg, k.c.danger.fg, k.c.text_muted);
    let table = Table::new(
        |s: &G| &s.screens.projects,
        |s: &mut G| &mut s.screens.projects,
        |_: &G| PROJECTS.len(),
        |_: &G, i| Cow::Borrowed(PROJECTS[i].0),
    ).selectable_cells(true)
    .selectable_cells(true)
    .name("Projects")
    .column(TableColumn::new("project", "Project").flex(2.0).min(160.0))
    .column(TableColumn::new("owner", "Owner").flex(1.0).min(110.0))
    .column(TableColumn::new("state", "State").width(100.0))
    .column(TableColumn::new("progress", "Progress").width(90.0).align(Align::End))
    .column(TableColumn::new("due", "Due").width(80.0).align(Align::End))
    .cell(move |_: &G, i, column| {
        let (project, owner, state, progress, due) = PROJECTS[i];
        match column {
            "project" => Cell::text(project),
            "owner" => Cell::text(owner).muted(),
            "state" => Cell::text(state).color(match state {
                "On track" => good,
                "At risk" => risk,
                "Late" => late,
                _ => muted,
            }),
            "progress" => Cell::text(format!("{:.0}%", progress * 100.0)),
            _ => Cell::text(due),
        }
    })
    .build(s, k);
    let projects =
        section(k, "Projects", "Select a row with the pointer or the arrow keys.").child(col().w_full().h(208.0).child(table.grow(1.0).min_h(0.0)));

    let entry = |icon: &'static rune::Icon, title: &str, when: &str| {
        row()
            .w_full()
            .gap(12.0)
            .center_y()
            .child(row().size(36.0, 36.0).center().radius(18.0).fill(k.c.layer_02).child(rune::icon(icon, 18.0).color(k.c.icon_base)))
            .child(
                col()
                    .w(0.0)
                    .grow(1.0)
                    .child(text(title.to_owned()).font(k.ty.body).color(k.c.text_base).wrap())
                    .child(text(when.to_owned()).font(k.ty.text_xsmall).color(k.c.text_muted)),
            )
    };
    let activity = section(k, "Activity", "The latest changes.")
        .child(entry(&t::CIRCLE_CHECK, "Mara Lind finished the customer portal", "20 minutes ago"))
        .child(entry(&t::MESSAGE, "Tom Berger commented on the mobile app", "2 hours ago"))
        .child(entry(&t::FILE_TEXT, "Ines Kaya uploaded a migration plan", "Yesterday"));
    col().w_full().gap(16.0).child(figures).child(charts).child(projects).child(activity)
}

const ARTICLE: &str = r#"# Good tools step back

Software for projects should answer three questions at a glance: *What is next? Who does it? What is in the way?* Everything else can wait until somebody asks for it.

This page shows how the theme sets a long text: **Plus Jakarta Sans** for headings, **Source Sans 3** for running text and `IBM Plex Mono` for code. A line has about 70 characters, because longer ones are hard to follow.

## Start with the smallest useful step

A plan is a guess that gets better while you work. Three habits help:

1. Write down the result, not the activity.
2. Cut the work until one step fits into a day.
3. Look at the plan together, once a week.

> A deadline does not create time. It only shows how it was spent.

### What belongs in a plan

- the goal, in one sentence
- the people who decide
- the risks, with the date when you look at them again

## Compare before you decide

| Way of working | Good for | Watch out for |
|:---------------|:---------|:--------------|
| Fixed plan | known work, fixed dates | late surprises |
| Short cycles | open questions | missing the big picture |
| Flow | many small requests | work that never ends |

## A little code

```rust
fn next_step(plan: &Plan) -> Option<&Step> {
    plan.steps.iter().find(|step| !step.done)
}
```

Read more in the [brand guidelines](https://projectious.work).
"#;

/// The brand's type for long texts.
pub(super) fn article(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let body = TextStyle { size: 16.0, line_height: 27.0, ..k.ty.body };
    let style = MarkdownStyle::from_kit(k)
        .body_font(body)
        .heading_font(1, heading(k, 38.0, 700.0))
        .heading_font(2, heading(k, 25.0, 700.0))
        .heading_font(3, heading(k, 19.0, 600.0))
        .heading_margin(1, 0.0, 18.0)
        .heading_margin(2, 40.0, 12.0)
        .heading_margin(3, 28.0, 8.0)
        .paragraph_margin(0.0, 16.0)
        .list_margin(0.0, 16.0)
        .list_item_line_height(29.0)
        .quote_margin(20.0, 24.0)
        .quote(k.c.bg_accent, 3.0, 20.0, k.c.text_muted)
        .code_block_font(TextStyle { size: 14.0, line_height: 22.0, ..k.ty.mono })
        .code_block_padding(20.0, 16.0)
        .code_margin(8.0, 24.0)
        .table_full_width(true);
    col().w_full().max_w(680.0).child(Markdown::new(ARTICLE).selectable(true).style(style).on_link_tx(super::notes::link).build(k))
}

/// Drawings of this page. Rune compiles SVG itself: shapes, gradients, clips, masks and text.
pub(super) const DRAWINGS: [(&str, &str, &str); 3] = [
    ("Gradients and shapes", "Two gradients, circles and paths.", LANDSCAPE),
    ("Clip and transparency", "One shape cut by another, and layers that shine through.", LAYERS),
    ("Lines and markers", "Strokes with round ends, dashes and arrow heads.", ROUTE),
];

const LANDSCAPE: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 320 200">
<defs><linearGradient id="sky" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#1d3352"/><stop offset="0.6" stop-color="#546a82"/><stop offset="1" stop-color="#e05232"/></linearGradient>
<radialGradient id="sun"><stop offset="0" stop-color="#ffe3c2"/><stop offset="1" stop-color="#eda44a"/></radialGradient></defs>
<rect width="320" height="200" rx="12" fill="url(#sky)"/><circle cx="214" cy="112" r="34" fill="url(#sun)"/>
<path d="M0 150 60 96l46 40 48-60 70 74 40-30 56 46v22a12 12 0 0 1-12 12H12a12 12 0 0 1-12-12Z" fill="#132440"/>
<path d="M0 172c60-26 110-22 160-8s110 14 160-10v34a12 12 0 0 1-12 12H12a12 12 0 0 1-12-12Z" fill="#0e1720"/></svg>"##;

const LAYERS: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 320 200">
<defs><clipPath id="round"><circle cx="160" cy="100" r="84"/></clipPath></defs>
<g clip-path="url(#round)"><rect width="320" height="200" fill="#97a8b8"/><path d="M60 200 160 0l100 200Z" fill="#1d3352"/><path d="M0 120h320v80H0z" fill="#e05232" fill-opacity="0.75"/></g>
<circle cx="78" cy="52" r="34" fill="#cc4528" fill-opacity="0.6"/><circle cx="246" cy="150" r="40" fill="#546a82" fill-opacity="0.6"/></svg>"##;

const ROUTE: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 320 200">
<defs><marker id="tip" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="5" markerHeight="5" orient="auto"><path d="M0 0 10 5 0 10Z" fill="#e05232"/></marker></defs>
<path d="M30 160C80 40 130 40 160 100s90 60 122-52" fill="none" stroke="#e05232" stroke-width="6" stroke-linecap="round" marker-end="url(#tip)"/>
<path d="M30 160h250" fill="none" stroke="#97a8b8" stroke-width="3" stroke-dasharray="2 10" stroke-linecap="round"/>
<g fill="#ffffff" stroke="#546a82" stroke-width="4"><circle cx="30" cy="160" r="9"/><circle cx="160" cy="100" r="9"/></g></svg>"##;

pub(super) fn svg(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let picture = |i: usize, label: &str, w: f32| {
        let frame = el().w(w).h(w * 0.625).role("img").label(label.to_owned());
        match s.images.drawing(i) {
            Some(image) => frame.pixels_fit(image.pixels(), SurfaceFit::Fit),
            None => frame.fill(k.c.layer_02).radius(k.radius.md),
        }
    };
    let mut page = col().w_full().gap(24.0);
    for (i, (title, about, _)) in DRAWINGS.iter().enumerate() {
        page = page.child(
            section(k, title, about).child(
                flex(28.0).children([320.0, 160.0, 80.0, 40.0].map(|w| picture(i, title, w))),
            ),
        );
    }
    let sizes = [16.0, 20.0, 24.0, 32.0, 48.0, 72.0];
    let colours = [k.c.icon_base, k.c.icon_muted, k.c.text_accent, k.c.success.fg, k.c.warning.fg, k.c.danger.fg];
    page.child(
        section(k, "Icons are SVG too", "An icon takes any size and the color of its text.")
            .child(flex(24.0).children(sizes.map(|size| rune::icon(&t::ROCKET, size).color(k.c.icon_base))))
            .child(flex(24.0).children(colours.map(|colour| rune::icon(&t::PALETTE, 32.0).color(colour)))),
    )
}

/// The brand's icon library.
pub(super) fn icons(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    row().w_full().flex_wrap().gap(8.0).children(t::all().iter().map(|icon| {
        col()
            .w(104.0)
            .h(88.0)
            .center()
            .gap(8.0)
            .radius(k.radius.md)
            .hover(k.c.hover)
            .child(rune::icon(icon, 24.0).color(k.c.icon_base))
            .child(text(icon.name).font(k.ty.small).color(k.c.text_muted).single_line())
    }))
}
