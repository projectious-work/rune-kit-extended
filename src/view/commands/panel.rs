//! `CommandPanel`: the switch, what is offered, who is connected and what happened.

use std::rc::Rc;

use rune::{El, Tx, TxHandler, col, icon, row, text};
use rune_kit::{Button, Kit, SegmentedControl, glyphs};

use crate::model::base::Id;
use crate::model::base::effort::{Room, name};
use crate::model::command::{
    CommandDesk, CommandEffect, CommandOutcome, CommandReach, CommandRecord, ProgramId,
    RemoteCommand,
};
use crate::view::messages::{CommandMessages, fill};
use crate::view::patterns::{Access, AccessList, AccessState};
use crate::view::tokens::{caption, measures, scrolling, segments, text_roles};

/// What a person wants.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CommandEvent {
    /// Programs may go this far. The host calls [`CommandDesk::set_reach`].
    Reach(CommandReach),
    /// The next command that waits is to be read. The host calls [`CommandDesk::show_next`] and shows the list
    /// that it gives at another place than this button.
    ShowNext,
    /// The connection with this program ends. The host calls [`CommandDesk::leave`].
    End(ProgramId),
}

const REACHES: [(CommandReach, &str); 3] = [
    (CommandReach::Off, "off"),
    (CommandReach::Read, "read"),
    (CommandReach::Change, "change"),
];

/// The settings of the access for programs: the switch with its three steps, the commands on offer, the
/// programs that are connected and the last commands.
///
/// ```
/// # use rune_kit_extended::model::command::{CommandDesk, CommandEffect, DeskOutput, RemoteCommand};
/// # use rune_kit_extended::model::form::ActionSpec;
/// # use rune_kit_extended::view::commands::{CommandEvent, CommandPanel};
/// # use rune_kit_extended::rune_kit::Kit;
/// struct App {
///     desk: CommandDesk,
/// }
/// # fn carry_out(_: Vec<DeskOutput>) {}
/// let list = RemoteCommand::new(ActionSpec::new("list", "List orders"), CommandEffect::Reads, "");
/// let app = App { desk: CommandDesk::new("Orders", "1.0", vec![list])? };
/// let element = CommandPanel::new("commands", &app.desk)
///     .on_event(|app: &mut App, event, _| {
///         carry_out(match event {
///             CommandEvent::Reach(reach) => app.desk.set_reach(reach),
///             CommandEvent::ShowNext => app.desk.show_next(),
///             CommandEvent::End(program) => app.desk.leave(program),
///             _ => Vec::new(),
///         });
///     })
///     .build(&Kit::neutral(false));
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[must_use = "build gives the element"]
pub struct CommandPanel<'a, S> {
    key: String,
    desk: &'a CommandDesk,
    emit: Option<Handler<S>>,
}

type Handler<S> = Rc<dyn Fn(&mut S, CommandEvent, &mut Tx)>;

impl<'a, S: 'static> CommandPanel<'a, S> {
    /// The settings of this desk.
    pub fn new(key: impl Into<String>, desk: &'a CommandDesk) -> CommandPanel<'a, S> {
        CommandPanel {
            key: key.into(),
            desk,
            emit: None,
        }
    }

    /// Reports what the person wants. Without it nothing can be changed.
    pub fn on_event(
        mut self,
        f: impl Fn(&mut S, CommandEvent, &mut Tx) + 'static,
    ) -> CommandPanel<'a, S> {
        self.emit = Some(Rc::new(f));
        self
    }

    /// The element.
    pub fn build(self, kit: &Kit) -> El {
        let texts = kit.ext::<CommandMessages>();
        let room = Room::new();
        let commands = self.desk.commands().iter();
        let commands = commands.map(|c| self.command(kit, &texts, &room, c));
        let mut parts = vec![self.switch(kit, &texts)];
        parts.extend(self.waiting(kit, &texts));
        parts.push(self.part(
            kit,
            "offered",
            &texts.offered,
            commands.collect(),
            &texts.none_offered,
        ));
        if self.desk.reach() != CommandReach::Off {
            parts.push(self.programs(kit, &texts));
        }
        let records: Vec<El> = self
            .desk
            .records()
            .map(|r| record(kit, &texts, r))
            .collect();
        if !records.is_empty() {
            parts.push(self.part(kit, "last", &texts.last, records, ""));
        }
        col()
            .key(self.key.clone())
            .role("region")
            .label(texts.title.clone())
            .self_stretch()
            .gap(measures(kit).space.section)
            .children(parts)
    }

    /// The three steps, and what the chosen one means.
    fn switch(&self, kit: &Kit, texts: &CommandMessages) -> El {
        let now = self.desk.reach();
        let (about, sign) = match now {
            CommandReach::Off => (&texts.about_off, lock(kit, false)),
            CommandReach::Read => (&texts.about_read, lock(kit, true)),
            CommandReach::Change => (&texts.about_change, lock(kit, true)),
        };
        let space = measures(kit).space;
        let labels = [&texts.off, &texts.read, &texts.change].map(String::as_str);
        let picked = REACHES.iter().position(|(reach, _)| *reach == now);
        let mut control = SegmentedControl::new(&labels, picked)
            .key(format!("{}/reach", self.key))
            .label(texts.reach.clone())
            .fit();
        for (at, (_, id)) in REACHES.iter().enumerate() {
            control = control.segment_key(at, format!("{}/reach/{id}", self.key));
        }
        if let Some(emit) = &self.emit {
            let emit = Rc::clone(emit);
            control = control.on_pick(move |s: &mut S, at, tx| {
                if let Some((reach, _)) = REACHES.get(at) {
                    emit(s, CommandEvent::Reach(*reach), tx);
                }
            });
        }
        let line = row()
            .self_stretch()
            .items_start()
            .gap(space.control)
            .child(beside(kit, sign))
            .child(words(kit, about.clone()).grow(1.0).min_w(0.0));
        col()
            .self_stretch()
            .items_start()
            .gap(space.related)
            .child(
                row()
                    .max_w_full()
                    .child(scrolling(kit, control).build(&segments(kit))),
            )
            .child(line)
    }

    /// How many commands wait, and the button to read the next one. A command never comes by itself, or a
    /// press could meet one that nobody has read.
    fn waiting(&self, kit: &Kit, texts: &CommandMessages) -> Option<El> {
        let count = self.desk.waiting();
        if count == 0 {
            return None;
        }
        let words = fill(&texts.wait, &[("count", &count.to_string())]);
        let button = Button::new(texts.read_next.clone()).press_on_return(true);
        let button = match &self.emit {
            // One is before the person already.
            Some(emit) if self.desk.asking().is_none() => {
                let emit = Rc::clone(emit);
                button.on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                    emit(s, CommandEvent::ShowNext, tx);
                }))
            }
            _ => button.disabled(true),
        };
        let space = measures(kit).space;
        let line = text(words.clone())
            .key(format!("{}/waiting", self.key))
            .role("status")
            .label(words)
            .font(kit.ty.body)
            .color(kit.c.text_base)
            .selectable(true)
            .selection_color(kit.selection());
        let all = row().flex_wrap().items_center().gap(space.related);
        let button = button.build(kit).key(format!("{}/next", self.key));
        Some(all.child(line).child(button))
    }

    /// A list under its title.
    fn part(&self, kit: &Kit, id: &str, title: &str, rows: Vec<El>, none: &str) -> El {
        let layout = measures(kit);
        let roles = text_roles(kit);
        let heading = text(title.to_owned())
            .role("heading")
            .font(roles.style(roles.h5))
            .color(kit.c.text_base)
            .selectable(true)
            .selection_color(kit.selection());
        let all = col()
            .key(format!("{}/{id}", self.key))
            .self_stretch()
            .gap(layout.space.related)
            .child(heading);
        if rows.is_empty() {
            return all.child(words(kit, none.to_owned()).color(kit.c.text_muted));
        }
        let mut lines = Vec::with_capacity(rows.len() * 2);
        for row in rows {
            if !lines.is_empty() {
                let line = col().self_stretch().h(layout.shape.line);
                lines.push(line.fill(kit.c.border_muted));
            }
            lines.push(row);
        }
        all.child(
            col()
                .role("list")
                .label(title.to_owned())
                .self_stretch()
                .radius(layout.shape.panel)
                .fill(kit.c.bg_base)
                .border(layout.shape.line, kit.c.border_base)
                .children(lines),
        )
    }

    fn command(
        &self,
        kit: &Kit,
        texts: &CommandMessages,
        room: &Room,
        command: &RemoteCommand,
    ) -> El {
        let open = self.desk.is_open(command);
        let effect = match command.effect() {
            CommandEffect::Reads => &texts.reads,
            CommandEffect::Changes => &texts.changes,
            CommandEffect::Asks => &texts.asks,
        };
        let state = if open { &texts.open } else { &texts.shut };
        let facts = fill(&texts.facts, &[("effect", effect), ("state", state)]);
        let title = name(command.spec().title()).into_owned();
        let about = (!command.about().is_empty()).then(|| room.text(command.about().to_owned()));
        entry(kit, lock(kit, open), &title, about, &facts)
    }

    fn programs(&self, kit: &Kit, texts: &CommandMessages) -> El {
        let programs = self.desk.programs();
        if programs.is_empty() {
            return self.part(
                kit,
                "no-programs",
                &texts.programs,
                Vec::new(),
                &texts.no_program,
            );
        }
        let allows = match self.desk.reach() {
            CommandReach::Change => &texts.change,
            _ => &texts.read,
        };
        let accesses = programs.iter().map(|p| Access {
            id: Id::new(p.id().0.to_string()),
            kind: texts.program.clone(),
            name: shown(texts, p.name()),
            allows: allows.clone(),
            state: AccessState::Active,
            detail: None,
        });
        let accesses: Vec<Access> = accesses.collect();
        let mut list = AccessList::new(format!("{}/programs", self.key), &accesses);
        if let Some(emit) = &self.emit {
            let emit = Rc::clone(emit);
            list = list.on_end(move |s: &mut S, id: Id, tx| {
                if let Ok(number) = id.as_str().parse() {
                    emit(s, CommandEvent::End(ProgramId(number)), tx);
                }
            });
        }
        list.build(kit)
    }
}

/// The name of a program, or words in its place.
pub(super) fn shown(texts: &CommandMessages, program: &str) -> String {
    if program.is_empty() {
        return texts.unnamed.clone();
    }
    name(program).into_owned()
}

fn record(kit: &Kit, texts: &CommandMessages, record: &CommandRecord) -> El {
    let (glyph, color, outcome) = match record.outcome() {
        CommandOutcome::Running => (&glyphs::CLOCK, kit.c.icon_muted, &texts.running),
        CommandOutcome::Waiting => (&glyphs::CLOCK, kit.c.warning.icon, &texts.waiting),
        CommandOutcome::Done => (&glyphs::CIRCLE_CHECK, kit.c.success.icon, &texts.done),
        CommandOutcome::Failed => (&glyphs::CIRCLE_X, kit.c.danger.icon, &texts.failed),
        CommandOutcome::Rejected => (&glyphs::CIRCLE_X, kit.c.icon_muted, &texts.rejected),
        CommandOutcome::Withdrawn => (&glyphs::CIRCLE_X, kit.c.icon_muted, &texts.withdrawn),
        CommandOutcome::Refused => (&glyphs::LOCK, kit.c.icon_muted, &texts.refused),
    };
    let title = record.title().unwrap_or(&texts.unknown);
    let program = shown(texts, record.program());
    let facts = fill(
        &texts.record,
        &[("program", &program), ("outcome", outcome)],
    );
    let sign = icon(glyph, measures(kit).icon.regular).color(color);
    entry(kit, sign, &name(title), None, &facts)
}

/// A sign, a title and the facts below it.
fn entry(kit: &Kit, sign: El, title: &str, about: Option<String>, facts: &str) -> El {
    let space = measures(kit).space;
    let small = |s: String, color| words(kit, s).font(caption(kit)).color(color);
    row()
        .role("listitem")
        .label(format!("{title}. {facts}"))
        .self_stretch()
        .items_start()
        .gap(space.related)
        .padding(space.panel)
        .child(beside(kit, sign))
        .child(
            col()
                .selection_group(true)
                .grow(1.0)
                .min_w(0.0)
                .gap(space.hairline)
                .child(words(kit, title.to_owned()))
                .children(about.map(|about| small(about, kit.c.text_base)))
                .child(small(facts.to_owned(), kit.c.text_muted)),
        )
}

/// A sign in the height of one line, so that it stands beside the first one.
fn beside(kit: &Kit, sign: El) -> El {
    let line = col().h(kit.ty.body.line_height).justify_center();
    line.child(sign)
}

fn words(kit: &Kit, s: String) -> El {
    text(s)
        .wrap()
        .self_stretch()
        .font(kit.ty.body)
        .color(kit.c.text_base)
        .selectable(true)
        .selection_color(kit.selection())
}

/// Whether something is open.
fn lock(kit: &Kit, open: bool) -> El {
    let size = measures(kit).icon.regular;
    if open {
        icon(&glyphs::CIRCLE_CHECK, size).color(kit.c.success.icon)
    } else {
        icon(&glyphs::LOCK, size).color(kit.c.icon_muted)
    }
}
