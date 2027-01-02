//! The parameters of TeX and e-TeX: registers that have a name and a meaning for the engine.
//!
//! Each table of registers holds the 32768 numbered ones first and the named ones after them.

/// How many numbered registers a kind has.
pub(crate) const REGISTERS: u32 = 32_768;

/// Names of whole numbers.
pub(crate) const INT_NAMES: &[&str] = &[
    "pretolerance",
    "tolerance",
    "linepenalty",
    "hyphenpenalty",
    "exhyphenpenalty",
    "clubpenalty",
    "widowpenalty",
    "displaywidowpenalty",
    "brokenpenalty",
    "binoppenalty",
    "relpenalty",
    "predisplaypenalty",
    "postdisplaypenalty",
    "interlinepenalty",
    "doublehyphendemerits",
    "finalhyphendemerits",
    "adjdemerits",
    "mag",
    "delimiterfactor",
    "looseness",
    "time",
    "day",
    "month",
    "year",
    "showboxbreadth",
    "showboxdepth",
    "hbadness",
    "vbadness",
    "pausing",
    "tracingonline",
    "tracingmacros",
    "tracingstats",
    "tracingparagraphs",
    "tracingpages",
    "tracingoutput",
    "tracinglostchars",
    "tracingcommands",
    "tracingrestores",
    "uchyph",
    "outputpenalty",
    "maxdeadcycles",
    "hangafter",
    "floatingpenalty",
    "globaldefs",
    "fam",
    "escapechar",
    "defaulthyphenchar",
    "defaultskewchar",
    "endlinechar",
    "newlinechar",
    "language",
    "lefthyphenmin",
    "righthyphenmin",
    "holdinginserts",
    "errorcontextlines",
    "tracingassigns",
    "tracinggroups",
    "tracingifs",
    "tracingscantokens",
    "tracingnesting",
    "predisplaydirection",
    "lastlinefit",
    "savingvdiscards",
    "savinghyphcodes",
];

/// Names of sizes.
pub(crate) const DIMEN_NAMES: &[&str] = &[
    "parindent",
    "mathsurround",
    "lineskiplimit",
    "hsize",
    "vsize",
    "maxdepth",
    "splitmaxdepth",
    "boxmaxdepth",
    "hfuzz",
    "vfuzz",
    "delimitershortfall",
    "nulldelimiterspace",
    "scriptspace",
    "predisplaysize",
    "displaywidth",
    "displayindent",
    "overfullrule",
    "hangindent",
    "hoffset",
    "voffset",
    "emergencystretch",
];

/// Names of spaces.
pub(crate) const GLUE_NAMES: &[&str] = &[
    "lineskip",
    "baselineskip",
    "parskip",
    "abovedisplayskip",
    "belowdisplayskip",
    "abovedisplayshortskip",
    "belowdisplayshortskip",
    "leftskip",
    "rightskip",
    "topskip",
    "splittopskip",
    "tabskip",
    "spaceskip",
    "xspaceskip",
    "parfillskip",
];

/// Names of spaces in formulas.
pub(crate) const MU_NAMES: &[&str] = &["thinmuskip", "medmuskip", "thickmuskip"];

/// Names of lists of tokens.
pub(crate) const TOKS_NAMES: &[&str] = &[
    "output",
    "everypar",
    "everymath",
    "everydisplay",
    "everyhbox",
    "everyvbox",
    "everyjob",
    "everycr",
    "errhelp",
    "everyeof",
];

/// The places of the parameters that the engine reads itself.
pub(crate) mod at {
    use super::REGISTERS;
    pub const MAG: u32 = REGISTERS + 17;
    pub const TIME: u32 = REGISTERS + 20;
    pub const DAY: u32 = REGISTERS + 21;
    pub const MONTH: u32 = REGISTERS + 22;
    pub const YEAR: u32 = REGISTERS + 23;
    pub const TOLERANCE: u32 = REGISTERS + 1;
    pub const MAXDEADCYCLES: u32 = REGISTERS + 40;
    pub const HANGAFTER: u32 = REGISTERS + 41;
    pub const GLOBALDEFS: u32 = REGISTERS + 43;
    pub const ESCAPECHAR: u32 = REGISTERS + 45;
    pub const ENDLINECHAR: u32 = REGISTERS + 48;
    pub const NEWLINECHAR: u32 = REGISTERS + 49;
    pub const EVERY_EOF: u32 = REGISTERS + 9;
}
