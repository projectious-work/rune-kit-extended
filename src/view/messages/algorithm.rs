//! `AlgorithmMessages`: the words of pseudocode, and why a text is none.

use rune_kit::{Kit, KitExt};

use super::fill;
use crate::model::algorithm::{AlgorithmError, AlgorithmFault, StepKind};

/// Every text that algorithms supply, in English by default. The `Kit` carries it, as it does
/// [`Messages`](super::Messages), so a host that wants other words of its own sets them there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AlgorithmMessages {
    /// Before what the algorithm is given.
    pub input: String,
    /// Before what it gives.
    pub output: String,
    /// Before a result.
    pub hand_back: String,
    /// Before a condition.
    pub if_: String,
    /// After a condition.
    pub then: String,
    /// Before the condition of another branch.
    pub else_if: String,
    /// The last branch.
    pub else_: String,
    /// The end of the branches.
    pub end_if: String,
    /// Before a range.
    pub for_: String,
    /// Before the members of something.
    pub for_all: String,
    /// Between a range or a condition and what runs.
    pub do_: String,
    /// The end of a block with a range.
    pub end_for: String,
    /// Before the condition of a block that runs as long as it holds.
    pub while_: String,
    /// The end of such a block.
    pub end_while: String,
    /// Opens a block that runs until a condition holds.
    pub repeat: String,
    /// Before that condition.
    pub until: String,
    /// Opens a block that runs again and again.
    pub loop_: String,
    /// The end of such a block.
    pub end_loop: String,
    /// Before the name of a procedure.
    pub procedure: String,
    /// The end of a procedure.
    pub end_procedure: String,
    /// Before the name of a function.
    pub function: String,
    /// The end of a function.
    pub end_function: String,
    /// The name of an algorithm without a title.
    pub algorithm: String,
    /// What a voice says before a line with `{number}`.
    pub line: String,
    /// What a voice says for a line in blocks: how many they are, as `{depth}`.
    pub level: String,
    /// What a voice says before a remark.
    pub remark: String,
    /// What a voice says for the line that the host marked.
    pub current: String,
    /// The title of the column with the numbers of lines.
    pub column_line: String,
    /// The title of the column with the depth of lines.
    pub column_level: String,
    /// The title of the column with the lines.
    pub column_step: String,
    /// The title of the column with the remarks.
    pub column_remark: String,
    /// Before a fault, with `{line}` and `{fault}`.
    pub fault_on_line: String,
    /// There is no line.
    pub empty: String,
    /// The text is too long, or its blocks lie too deep in each other.
    pub too_much: String,
    /// The command `{command}` is not known.
    pub unknown_command: String,
    /// A brace or a dollar sign has no partner.
    pub missing_brace: String,
    /// A command stands without what it applies to.
    pub missing_argument: String,
    /// The words `{words}` close or go on with a block that is not open.
    pub not_open: String,
    /// The block that `{words}` opens is not closed.
    pub not_closed: String,
}

impl AlgorithmMessages {
    /// The same texts in German.
    pub fn german() -> AlgorithmMessages {
        AlgorithmMessages {
            input: "Eingabe:".into(),
            output: "Ausgabe:".into(),
            hand_back: "gib zurück".into(),
            if_: "falls".into(),
            then: "dann".into(),
            else_if: "sonst falls".into(),
            else_: "sonst".into(),
            end_if: "Ende falls".into(),
            for_: "für".into(),
            for_all: "für alle".into(),
            do_: "führe aus".into(),
            end_for: "Ende für".into(),
            while_: "solange".into(),
            end_while: "Ende solange".into(),
            repeat: "wiederhole".into(),
            until: "bis".into(),
            loop_: "wiederhole immer".into(),
            end_loop: "Ende wiederhole".into(),
            procedure: "Prozedur".into(),
            end_procedure: "Ende Prozedur".into(),
            function: "Funktion".into(),
            end_function: "Ende Funktion".into(),
            algorithm: "Algorithmus".into(),
            line: "Zeile {number}".into(),
            level: "Ebene {depth}".into(),
            remark: "Anmerkung:".into(),
            current: "aktuelle Zeile".into(),
            column_line: "Zeile".into(),
            column_level: "Ebene".into(),
            column_step: "Schritt".into(),
            column_remark: "Anmerkung".into(),
            fault_on_line: "Zeile {line}: {fault}".into(),
            empty: "Hier steht noch kein Algorithmus.".into(),
            too_much: "Der Algorithmus ist zu lang oder zu tief verschachtelt.".into(),
            unknown_command: "Den Befehl {command} gibt es hier nicht.".into(),
            missing_brace: "Zu einer Klammer oder einem Dollarzeichen fehlt das andere.".into(),
            missing_argument: "Hier fehlt, worauf sich der Befehl bezieht.".into(),
            not_open: "„{words}“ gehört zu keinem offenen Block.".into(),
            not_closed: "Der Block „{words}“ hat kein Ende.".into(),
        }
    }

    /// The words before and after the text of a line of this kind; empty where there are none.
    pub fn words(&self, kind: StepKind) -> (&str, &str) {
        match kind {
            StepKind::Input => (&self.input, ""),
            StepKind::Output => (&self.output, ""),
            StepKind::State | StepKind::Note => ("", ""),
            StepKind::Return => (&self.hand_back, ""),
            StepKind::If => (&self.if_, &self.then),
            StepKind::ElseIf => (&self.else_if, &self.then),
            StepKind::Else => (&self.else_, ""),
            StepKind::EndIf => (&self.end_if, ""),
            StepKind::For => (&self.for_, &self.do_),
            StepKind::ForAll => (&self.for_all, &self.do_),
            StepKind::EndFor => (&self.end_for, ""),
            StepKind::While => (&self.while_, &self.do_),
            StepKind::EndWhile => (&self.end_while, ""),
            StepKind::Repeat => (&self.repeat, ""),
            StepKind::Until => (&self.until, ""),
            StepKind::Loop => (&self.loop_, ""),
            StepKind::EndLoop => (&self.end_loop, ""),
            StepKind::Procedure => (&self.procedure, ""),
            StepKind::EndProcedure => (&self.end_procedure, ""),
            StepKind::Function => (&self.function, ""),
            StepKind::EndFunction => (&self.end_function, ""),
        }
    }

    /// Why a text is no algorithm, for the user who writes it.
    pub fn fault(&self, error: &AlgorithmError) -> String {
        let fault = self.reason(error.fault());
        if *error.fault() == AlgorithmFault::Empty {
            return fault;
        }
        let line = error.line().to_string();
        fill(&self.fault_on_line, &[("line", &line), ("fault", &fault)])
    }

    /// The same without the line, where the place is shown in another way, such as by a
    /// [`SourceEditor`](crate::view::patterns::SourceEditor).
    pub fn reason(&self, fault: &AlgorithmFault) -> String {
        let block = |text: &str, kind| fill(text, &[("words", self.words(kind).0)]);
        match fault {
            AlgorithmFault::Empty => self.empty.clone(),
            AlgorithmFault::TooLong | AlgorithmFault::TooDeep => self.too_much.clone(),
            AlgorithmFault::UnknownCommand(command) => {
                fill(&self.unknown_command, &[("command", command)])
            }
            AlgorithmFault::MissingBrace => self.missing_brace.clone(),
            AlgorithmFault::MissingArgument => self.missing_argument.clone(),
            AlgorithmFault::NotOpen(kind) => block(&self.not_open, *kind),
            AlgorithmFault::NotClosed(kind) => block(&self.not_closed, *kind),
        }
    }
}

impl Default for AlgorithmMessages {
    fn default() -> AlgorithmMessages {
        AlgorithmMessages {
            input: "Input:".into(),
            output: "Output:".into(),
            hand_back: "return".into(),
            if_: "if".into(),
            then: "then".into(),
            else_if: "else if".into(),
            else_: "else".into(),
            end_if: "end if".into(),
            for_: "for".into(),
            for_all: "for all".into(),
            do_: "do".into(),
            end_for: "end for".into(),
            while_: "while".into(),
            end_while: "end while".into(),
            repeat: "repeat".into(),
            until: "until".into(),
            loop_: "loop".into(),
            end_loop: "end loop".into(),
            procedure: "procedure".into(),
            end_procedure: "end procedure".into(),
            function: "function".into(),
            end_function: "end function".into(),
            algorithm: "Algorithm".into(),
            line: "Line {number}".into(),
            level: "level {depth}".into(),
            remark: "Remark:".into(),
            current: "current line".into(),
            column_line: "Line".into(),
            column_level: "Level".into(),
            column_step: "Step".into(),
            column_remark: "Remark".into(),
            fault_on_line: "Line {line}: {fault}".into(),
            empty: "There is no algorithm yet.".into(),
            too_much: "The algorithm is too long, or its blocks lie too deep in each other.".into(),
            unknown_command: "There is no command {command} here.".into(),
            missing_brace: "A brace or a dollar sign has no partner.".into(),
            missing_argument: "What the command applies to is missing here.".into(),
            not_open: "“{words}” belongs to no open block.".into(),
            not_closed: "The block “{words}” has no end.".into(),
        }
    }
}

impl KitExt for AlgorithmMessages {
    fn derive(_: &Kit) -> AlgorithmMessages {
        AlgorithmMessages::default()
    }
}
