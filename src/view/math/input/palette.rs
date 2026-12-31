//! What the toolbar of the formula input offers.

use crate::view::messages::MathInputMessages;

/// The groups of the toolbar, of which one shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Group {
    #[default]
    Structures,
    Greek,
    Operators,
    Arrows,
}

/// Reads the name of a structure from the texts.
type Name = fn(&MathInputMessages) -> &String;

/// One button.
pub(super) struct Entry {
    /// The last part of its key.
    pub(super) id: &'static str,
    /// What it inserts; `#` stands for what is selected.
    pub(super) template: &'static str,
    /// The formula on it.
    pub(super) shown: &'static str,
    /// Its name; without one the button is called as the sign is read out.
    pub(super) name: Option<Name>,
}

macro_rules! structures {
    ($($field:ident: $template:literal, $shown:literal;)+) => {
        &[$(Entry {
            id: stringify!($field),
            template: $template,
            shown: $shown,
            name: Some(|m| &m.$field),
        },)+]
    };
}

macro_rules! signs {
    ($($id:ident)+) => {
        &[$(Entry {
            id: stringify!($id),
            template: concat!("\\", stringify!($id)),
            shown: concat!("\\", stringify!($id)),
            name: None,
        },)+]
    };
}

const STRUCTURES: &[Entry] = structures! {
    fraction: r"\frac{#}{}", r"\frac{a}{b}";
    root: r"\sqrt{#}", r"\sqrt{x}";
    nth_root: r"\sqrt[]{#}", r"\sqrt[n]{x}";
    power: "#^{}", "x^{n}";
    index: "#_{}", "x_{n}";
    sum: r"\sum_{}^{} #", r"\sum";
    product: r"\prod_{}^{} #", r"\prod";
    integral: r"\int_{}^{} #", r"\int";
    limit: r"\lim_{} #", r"\lim";
    parentheses: r"\left( # \right)", r"(\,\cdot\,)";
    absolute: r"\left| # \right|", r"|x|";
    matrix: r"\begin{pmatrix} {#} & {} \\ {} & {} \end{pmatrix}", r"\left(\begin{smallmatrix} a & b \\ c & d \end{smallmatrix}\right)";
    cases: r"\begin{cases} {#} & {} \\ {} & {} \end{cases}", r"\left\{\begin{smallmatrix} a \\ b \end{smallmatrix}\right.";
    vector: r"\vec{#}", r"\vec{v}";
    overline: r"\overline{#}", r"\overline{x}";
    words: r"\text{#}", r"\text{Ab}";
};

const GREEK: &[Entry] = signs! {
    alpha beta gamma delta varepsilon zeta eta theta iota kappa lambda mu nu xi pi rho sigma tau
    upsilon varphi chi psi omega
    Gamma Delta Theta Lambda Xi Pi Sigma Phi Psi Omega
};

const OPERATORS: &[Entry] = signs! {
    pm cdot times div leq geq neq approx equiv sim propto infty partial nabla
    in notin subset subseteq cup cap emptyset
};

const ARROWS: &[Entry] = signs! {
    to leftarrow leftrightarrow uparrow downarrow mapsto
    Rightarrow Leftarrow Leftrightarrow forall exists neg land lor
};

impl Group {
    pub(super) const ALL: [Group; 4] = [
        Group::Structures,
        Group::Greek,
        Group::Operators,
        Group::Arrows,
    ];

    pub(super) fn name(self, messages: &MathInputMessages) -> &String {
        match self {
            Group::Structures => &messages.structures,
            Group::Greek => &messages.greek,
            Group::Operators => &messages.operators,
            Group::Arrows => &messages.arrows,
        }
    }

    pub(super) fn entries(self) -> &'static [Entry] {
        match self {
            Group::Structures => STRUCTURES,
            Group::Greek => GREEK,
            Group::Operators => OPERATORS,
            Group::Arrows => ARROWS,
        }
    }
}
