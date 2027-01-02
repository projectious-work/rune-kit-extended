//! Boxes as text, as `\showbox` gives them.

use crate::arith::{Glue, Scaled, scaled_text};
use crate::engine::Machine;
use crate::font::Font;
use crate::noad::{Atom, Field, Limits, Noad};
use crate::node::{BoxNode, GlueKind, KernKind, LeaderKind, Node, RUNNING, Sign, Whatsit};
use crate::param::{GLUE_NAMES, MU_NAMES, REGISTERS, at};
use crate::scan::size_text;

fn rule_size(size: Scaled) -> String {
    if size == RUNNING {
        "*".to_string()
    } else {
        scaled_text(size)
    }
}

fn glue_text(g: &Glue) -> String {
    let mut out = scaled_text(g.width);
    if g.stretch != 0 {
        out.push_str(" plus ");
        out.push_str(&size_text(g.stretch, g.stretch_order, ""));
    }
    if g.shrink != 0 {
        out.push_str(" minus ");
        out.push_str(&size_text(g.shrink, g.shrink_order, ""));
    }
    out
}

/// What is shown: how deep and how many of each list.
struct View {
    depth: usize,
    breadth: usize,
    prefix: String,
    out: String,
}

impl Machine<'_> {
    /// The name of a font, with how much wider it was made.
    fn font_name(&self, font: &Font) -> String {
        let name = self.cs_text(font.cs);
        match font.wider {
            0 => name,
            n => format!("{name} ({n:+})"),
        }
    }

    fn font_sign(&self, font: u16, sign: char) -> String {
        let mut out = self
            .fonts
            .get(usize::from(font))
            .map_or_else(String::new, |f| self.font_name(f));
        out.push(' ');
        self.push_sign(sign, &mut out);
        out
    }

    /// The first line of a box, without what is in it.
    fn box_line(&self, b: &BoxNode) -> String {
        let mut out = format!(
            "\\{}box({}+{})x{}",
            if b.vertical { 'v' } else { 'h' },
            scaled_text(b.height),
            scaled_text(b.depth),
            scaled_text(b.width)
        );
        if b.ratio != 0.0 && b.sign != Sign::Normal {
            out.push_str(", glue set ");
            if b.sign == Sign::Shrinking {
                out.push_str("- ");
            }
            if b.ratio.abs() > 20_000.0 {
                out.push_str(if b.ratio > 0.0 { ">" } else { "< -" });
                out.push_str(&size_text(20_000 * 65_536, b.order, ""));
            } else {
                #[expect(clippy::cast_possible_truncation, reason = "at most 20000 times 65536")]
                let ratio = (b.ratio * 65_536.0).round() as i32;
                out.push_str(&size_text(ratio, b.order, ""));
            }
        }
        if b.shift != 0 {
            out.push_str(", shifted ");
            out.push_str(&scaled_text(b.shift));
        }
        if b.display {
            out.push_str(", display");
        }
        out
    }

    fn show_list(&self, list: &[Node], mark: char, view: &mut View) {
        view.prefix.push(mark);
        self.show_items(list, view);
        view.prefix.pop();
    }

    fn show_items(&self, list: &[Node], view: &mut View) {
        if view.prefix.len() > view.depth {
            if !list.is_empty() {
                view.out.push_str(" []");
            }
            return;
        }
        fn whole(n: &Node) -> &[Node] {
            match n {
                Node::Discretionary(d) => d.whole.as_slice(),
                _ => &[],
            }
        }
        let all = list.iter().flat_map(|n| std::iter::once(n).chain(whole(n)));
        for (i, node) in all.enumerate() {
            view.out.push('\n');
            view.out.push_str(&view.prefix);
            if i >= view.breadth {
                view.out.push_str("etc.");
                break;
            }
            self.show_node(node, view);
        }
    }

    fn show_node(&self, node: &Node, view: &mut View) {
        match node {
            Node::Char(f, c) => view.out.push_str(&self.font_sign(*f, *c)),
            Node::Ligature(l) => {
                view.out.push_str(&self.font_sign(l.font, l.sign));
                view.out.push_str(" (ligature ");
                if l.left {
                    view.out.push('|');
                }
                for c in &l.from {
                    self.push_sign(*c, &mut view.out);
                }
                if l.right {
                    view.out.push('|');
                }
                view.out.push(')');
            }
            Node::Box(b) => {
                view.out.push_str(&self.box_line(b));
                self.show_list(&b.list, '.', view);
            }
            Node::Unset(u) => {
                let b = &u.b;
                view.out.push_str(&format!(
                    "\\unsetbox({}+{})x{}",
                    scaled_text(b.height),
                    scaled_text(b.depth),
                    scaled_text(b.width)
                ));
                if u.more > 0 {
                    view.out.push_str(&format!(" ({} columns)", u.more + 1));
                }
                for (word, size, order) in [
                    ("stretch", u.stretch, u.stretch_order),
                    ("shrink", u.shrink, u.shrink_order),
                ] {
                    if size != 0 {
                        view.out
                            .push_str(&format!(", {word} {}", size_text(size, order, "")));
                    }
                }
                self.show_list(&b.list, '.', view);
            }
            Node::Rule(r) => view.out.push_str(&format!(
                "\\rule({}+{})x{}",
                rule_size(r.height),
                rule_size(r.depth),
                rule_size(r.width)
            )),
            Node::Mark(class, tokens) => {
                let class = if *class == 0 {
                    String::new()
                } else {
                    format!("s{class}")
                };
                let text = self.printed(&self.list_text(tokens));
                view.out.push_str(&format!("\\mark{class}{{{text}}}"));
            }
            Node::Adjust(list) => {
                view.out.push_str("\\vadjust");
                self.show_list(list, '.', view);
            }
            Node::Discretionary(d) => {
                view.out.push_str("\\discretionary");
                if !d.whole.is_empty() {
                    view.out.push_str(&format!(" replacing {}", d.whole.len()));
                }
                self.show_list(&d.before, '.', view);
                self.show_list(&d.after, '|', view);
            }
            Node::Pdf(p) => {
                let text = self.printed(&crate::pdf::node_text(p));
                view.out.push_str(&text);
            }
            Node::Whatsit(w) => view.out.push_str(&self.whatsit_text(w)),
            Node::Glue(glue, kind) => self.show_glue(glue, kind, view),
            Node::Kern(w, kind) => view.out.push_str(&match kind {
                KernKind::Font => format!("\\kern{}", scaled_text(*w)),
                KernKind::Explicit => format!("\\kern {}", scaled_text(*w)),
                KernKind::Mu => format!("\\mkern{}mu", scaled_text(*w)),
                KernKind::Margin(left) => format!(
                    "\\kern{} ({} margin)",
                    scaled_text(*w),
                    if *left { "left" } else { "right" }
                ),
                KernKind::Letter => {
                    format!(
                        "\\kern {} (for \\pdfprependkern/\\pdfappendkern)",
                        scaled_text(*w)
                    )
                }
                KernKind::Accent => format!("\\kern {} (for accent)", scaled_text(*w)),
            }),
            Node::Insert(i) => {
                view.out.push_str(&format!(
                    "\\insert{}, natural size {}; split({},{}); float cost {}",
                    i.class,
                    scaled_text(i.size),
                    glue_text(&i.split),
                    scaled_text(i.depth),
                    i.cost
                ));
                self.show_list(&i.list, '.', view);
            }
            Node::Penalty(n) => view.out.push_str(&format!("\\penalty {n}")),
            Node::Math(..) | Node::Style(_) | Node::Choice(_) => self.show_math(node, view),
            Node::Noad(noad) => self.show_noad(noad, view),
        }
    }

    fn show_math(&self, node: &Node, view: &mut View) {
        match node {
            Node::Math(w, end) => {
                view.out
                    .push_str(if *end { "\\mathoff" } else { "\\mathon" });
                if *w != 0 {
                    view.out
                        .push_str(&format!(", surrounded {}", scaled_text(*w)));
                }
            }
            Node::Style(n) => view.out.push_str(match n / 2 {
                0 => "\\displaystyle",
                1 => "\\textstyle",
                2 => "\\scriptstyle",
                _ => "\\scriptscriptstyle",
            }),
            Node::Choice(lists) => {
                view.out.push_str("\\mathchoice");
                for (list, mark) in lists.iter().zip(['D', 'T', 'S', 's']) {
                    self.show_list(list, mark, view);
                }
            }
            _ => {}
        }
    }

    fn show_noad(&self, noad: &Noad, view: &mut View) {
        let sign = |family: u8, c: char| {
            let mut text = format!("\\fam{family} ");
            self.push_sign(c, &mut text);
            text
        };
        let text = match &noad.atom {
            Atom::Ord => "\\mathord".to_string(),
            Atom::Op(limits) => match limits {
                Limits::ByStyle => "\\mathop".to_string(),
                Limits::Above => "\\mathop\\limits".to_string(),
                Limits::Beside => "\\mathop\\nolimits".to_string(),
            },
            Atom::Bin => "\\mathbin".to_string(),
            Atom::Rel => "\\mathrel".to_string(),
            Atom::Open => "\\mathopen".to_string(),
            Atom::Close => "\\mathclose".to_string(),
            Atom::Punct => "\\mathpunct".to_string(),
            Atom::Inner => "\\mathinner".to_string(),
            Atom::Over => "\\overline".to_string(),
            Atom::Under => "\\underline".to_string(),
            Atom::VCenter => "\\vcenter".to_string(),
            Atom::Radical(code) => format!("\\radical\"{code:X}"),
            Atom::Accent(family, c) => format!("\\accent{}", sign(*family, *c)),
            Atom::Left(code) => format!("\\left\"{code:X}"),
            Atom::Middle(code) => format!("\\middle\"{code:X}"),
            Atom::Right(code) => format!("\\right\"{code:X}"),
            Atom::Fraction(f) => {
                let line = f.line.map_or("= default".to_string(), scaled_text);
                let mut text = format!("\\fraction, thickness {line}");
                for (side, code) in [("left", f.left), ("right", f.right)] {
                    if code != 0 {
                        text.push_str(&format!(", {side}-delimiter \"{code:X}"));
                    }
                }
                view.out.push_str(&text);
                self.show_list_or_braces(&f.above, '\\', view);
                self.show_list_or_braces(&f.below, '/', view);
                return;
            }
        };
        view.out.push_str(&text);
        for (field, mark) in [(&noad.nucleus, '.'), (&noad.sup, '^'), (&noad.sub, '_')] {
            match field {
                Field::Empty => {}
                Field::Char(family, c) | Field::Text(family, c) => {
                    self.show_line(&sign(*family, *c), mark, view);
                }
                Field::Box(b) => {
                    self.show_list(&[Node::Box(b.clone())], mark, view);
                }
                Field::List(list) => self.show_list_or_braces(list, mark, view),
            }
        }
    }

    fn show_list_or_braces(&self, list: &[Node], mark: char, view: &mut View) {
        if list.is_empty() {
            self.show_line("{}", mark, view);
        } else {
            self.show_list(list, mark, view);
        }
    }

    /// One line that belongs to the node above it.
    fn show_line(&self, text: &str, mark: char, view: &mut View) {
        if view.prefix.len() >= view.depth {
            view.out.push_str(" []");
            return;
        }
        view.out.push('\n');
        view.out.push_str(&view.prefix);
        view.out.push(mark);
        view.out.push_str(text);
    }

    fn show_glue(&self, glue: &Glue, kind: &GlueKind, view: &mut View) {
        match kind {
            GlueKind::Plain | GlueKind::Nothing => {
                view.out.push_str(&format!("\\glue {}", glue_text(glue)))
            }
            GlueKind::Param(index) => {
                let index = index.saturating_sub(REGISTERS) as usize;
                let name = GLUE_NAMES.get(index).copied().unwrap_or("");
                view.out
                    .push_str(&format!("\\glue(\\{name}) {}", glue_text(glue)));
            }
            GlueKind::Mu => {
                let text = crate::scan::glue_text(*glue, "mu");
                view.out.push_str(&format!("\\glue(\\mskip) {text}"));
            }
            GlueKind::MuParam(index) => {
                let index = index.saturating_sub(REGISTERS) as usize;
                let name = MU_NAMES.get(index).copied().unwrap_or("");
                view.out
                    .push_str(&format!("\\glue(\\{name}) {}", glue_text(glue)));
            }
            GlueKind::NonScript => view.out.push_str("\\glue(\\nonscript)"),
            GlueKind::Leaders(leaders, inner) => {
                view.out.push_str(match leaders {
                    LeaderKind::Aligned => "\\leaders ",
                    LeaderKind::Centered => "\\cleaders ",
                    LeaderKind::Expanded => "\\xleaders ",
                });
                view.out.push_str(&glue_text(glue));
                self.show_list(std::slice::from_ref(&**inner), '.', view);
            }
        }
    }

    fn whatsit_text(&self, w: &Whatsit) -> String {
        match w {
            Whatsit::Open(n, name) => format!("\\openout{n}={name}"),
            Whatsit::Write(n, tokens) => {
                let to = match n {
                    0..=15 => n.to_string(),
                    i32::MIN..=-1 => "-".to_string(),
                    _ => "*".to_string(),
                };
                format!("\\write{to}{{{}}}", self.printed(&self.list_text(tokens)))
            }
            Whatsit::Close(n) => format!("\\closeout{n}"),
            Whatsit::Special(text) => format!("\\special{{{}}}", self.printed(text)),
            Whatsit::Later(place, tokens) => format!(
                "\\{} shipout{}{{{}}}",
                if place.is_some() {
                    "pdfliteral"
                } else {
                    "special"
                },
                place.map_or("", crate::pdf::Literal::word),
                self.printed(&self.list_text(tokens))
            ),
            Whatsit::Language(l) => format!(
                "\\setlanguage{} (hyphenmin {},{})",
                l.number, l.left, l.right
            ),
        }
    }

    fn view(&self) -> View {
        let size = |n| usize::try_from(self.values.int(n)).unwrap_or(0);
        let breadth = size(at::SHOWBOXBREADTH);
        View {
            // More would use up the stack of the program.
            depth: size(at::SHOWBOXDEPTH).min(900),
            breadth: if breadth == 0 { 5 } else { breadth },
            prefix: String::new(),
            out: String::new(),
        }
    }

    /// A box with everything in it, one thing a line.
    pub fn box_text(&self, node: &Node) -> String {
        self.nodes_text(std::slice::from_ref(node))
    }

    /// A list, one thing a line, each after the end of a line.
    pub fn nodes_text(&self, list: &[Node]) -> String {
        let mut view = self.view();
        self.show_items(list, &mut view);
        view.out
    }

    /// The letters of a list and a hint at the rest, for messages about a full box.
    pub fn short_text(&self, list: &[Node], font: &mut u16, out: &mut String) {
        for node in list {
            match node {
                Node::Char(f, c) => {
                    self.short_font(*f, font, out);
                    self.push_sign(*c, out);
                }
                Node::Ligature(l) => {
                    self.short_font(l.font, font, out);
                    out.extend(&l.from);
                }
                Node::Box(_)
                | Node::Unset(_)
                | Node::Insert(_)
                | Node::Mark(..)
                | Node::Adjust(_)
                | Node::Whatsit(_)
                | Node::Pdf(_) => {
                    out.push_str("[]");
                }
                Node::Rule(_) => out.push('|'),
                Node::Glue(g, _) if *g != Glue::default() => out.push(' '),
                Node::Discretionary(d) => {
                    self.short_text(&d.before, font, out);
                    self.short_text(&d.after, font, out);
                }
                Node::Math(..) => out.push('$'),
                _ => {}
            }
        }
    }

    fn short_font(&self, now: u16, font: &mut u16, out: &mut String) {
        if now != *font {
            *font = now;
            if let Some(f) = self.fonts.get(usize::from(now)) {
                out.push_str(&self.font_name(f));
                out.push(' ');
            }
        }
    }
}
