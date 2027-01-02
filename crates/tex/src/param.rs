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
    // Of pdfTeX; most are only kept so far.
    "pdfoutput",
    "pdfminorversion",
    "pdfmajorversion",
    "pdfcompresslevel",
    "pdfobjcompresslevel",
    "pdfdecimaldigits",
    "pdfprotrudechars",
    "pdfadjustspacing",
    "pdftracingfonts",
    "pdfgentounicode",
    "pdfdraftmode",
    "pdfinclusioncopyfonts",
    "pdfpkresolution",
    "pdfsuppressptexinfo",
    "pdfimageresolution",
    "pdfforcepagebox",
    "pdfpagebox",
    "pdfoptionalwaysusepdfpagebox",
    "pdfoptionpdfinclusionerrorlevel",
    "pdfinclusionerrorlevel",
    "pdfimagegamma",
    "pdfimagehicolor",
    "pdfimageapplygamma",
    "pdfgamma",
    "pdfadjustinterwordglue",
    "pdfprependkern",
    "pdfappendkern",
    "pdfignoreunknownimages",
    "pdfinfoomitdate",
    "pdfsuppresswarningdupdest",
    "pdfsuppresswarningdupmap",
    "pdfsuppresswarningpagegroup",
    "pdfuniqueresname",
    "pdfmovechars",
    "pdfnobuiltintounicodelevel",
    "pdfomitcharset",
    // Asks an editor's helper for a file; kept so that documents may set it.
    "synctex",
    "TeXXeTstate",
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
    // Of pdfTeX; only kept so far.
    "pdfhorigin",
    "pdfvorigin",
    "pdfpagewidth",
    "pdfpageheight",
    "pdflinkmargin",
    "pdfdestmargin",
    "pdfthreadmargin",
    "pdfpxdimen",
    "pdffirstlineheight",
    "pdflastlinedepth",
    "pdfeachlineheight",
    "pdfeachlinedepth",
    "pdfignoreddimen",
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
    // Of pdfTeX
    "pdfpagesattr",
    "pdfpageattr",
    "pdfpageresources",
    "pdfpkmode",
];

/// The places of the parameters that the engine reads itself.
pub(crate) mod at {
    use super::REGISTERS;
    pub const PRETOLERANCE: u32 = REGISTERS;
    pub const TOLERANCE: u32 = REGISTERS + 1;
    pub const LINEPENALTY: u32 = REGISTERS + 2;
    pub const HYPHENPENALTY: u32 = REGISTERS + 3;
    pub const EXHYPHENPENALTY: u32 = REGISTERS + 4;
    pub const CLUBPENALTY: u32 = REGISTERS + 5;
    pub const WIDOWPENALTY: u32 = REGISTERS + 6;
    pub const BROKENPENALTY: u32 = REGISTERS + 8;
    pub const INTERLINEPENALTY: u32 = REGISTERS + 13;
    pub const DOUBLEHYPHENDEMERITS: u32 = REGISTERS + 14;
    pub const FINALHYPHENDEMERITS: u32 = REGISTERS + 15;
    pub const ADJDEMERITS: u32 = REGISTERS + 16;
    pub const MAG: u32 = REGISTERS + 17;
    pub const LOOSENESS: u32 = REGISTERS + 19;
    pub const TIME: u32 = REGISTERS + 20;
    pub const DAY: u32 = REGISTERS + 21;
    pub const MONTH: u32 = REGISTERS + 22;
    pub const YEAR: u32 = REGISTERS + 23;
    pub const SHOWBOXBREADTH: u32 = REGISTERS + 24;
    pub const SHOWBOXDEPTH: u32 = REGISTERS + 25;
    pub const HBADNESS: u32 = REGISTERS + 26;
    pub const VBADNESS: u32 = REGISTERS + 27;
    pub const TRACINGMACROS: u32 = REGISTERS + 30;
    pub const TRACINGPAGES: u32 = REGISTERS + 33;
    pub const TRACINGOUTPUT: u32 = REGISTERS + 34;
    pub const TRACINGLOSTCHARS: u32 = REGISTERS + 35;
    pub const TRACINGCOMMANDS: u32 = REGISTERS + 36;
    pub const UCHYPH: u32 = REGISTERS + 38;
    pub const OUTPUTPENALTY: u32 = REGISTERS + 39;
    pub const FLOATINGPENALTY: u32 = REGISTERS + 42;
    pub const MAXDEADCYCLES: u32 = REGISTERS + 40;
    pub const HANGAFTER: u32 = REGISTERS + 41;
    pub const GLOBALDEFS: u32 = REGISTERS + 43;
    pub const ESCAPECHAR: u32 = REGISTERS + 45;
    pub const DEFAULTHYPHENCHAR: u32 = REGISTERS + 46;
    pub const DEFAULTSKEWCHAR: u32 = REGISTERS + 47;
    pub const ENDLINECHAR: u32 = REGISTERS + 48;
    pub const NEWLINECHAR: u32 = REGISTERS + 49;
    pub const LANGUAGE: u32 = REGISTERS + 50;
    pub const LEFTHYPHENMIN: u32 = REGISTERS + 51;
    pub const RIGHTHYPHENMIN: u32 = REGISTERS + 52;
    pub const HOLDINGINSERTS: u32 = REGISTERS + 53;
    pub const SAVINGVDISCARDS: u32 = REGISTERS + 62;
    pub const PARINDENT: u32 = REGISTERS;
    pub const LINESKIPLIMIT: u32 = REGISTERS + 2;
    pub const HSIZE: u32 = REGISTERS + 3;
    pub const VSIZE: u32 = REGISTERS + 4;
    pub const MAXDEPTH: u32 = REGISTERS + 5;
    pub const SPLITMAXDEPTH: u32 = REGISTERS + 6;
    pub const BOXMAXDEPTH: u32 = REGISTERS + 7;
    pub const HFUZZ: u32 = REGISTERS + 8;
    pub const VFUZZ: u32 = REGISTERS + 9;
    pub const OVERFULLRULE: u32 = REGISTERS + 16;
    pub const HANGINDENT: u32 = REGISTERS + 17;
    pub const HOFFSET: u32 = REGISTERS + 18;
    pub const VOFFSET: u32 = REGISTERS + 19;
    pub const EMERGENCYSTRETCH: u32 = REGISTERS + 20;
    pub const LINESKIP: u32 = REGISTERS;
    pub const BASELINESKIP: u32 = REGISTERS + 1;
    pub const PARSKIP: u32 = REGISTERS + 2;
    pub const LEFTSKIP: u32 = REGISTERS + 7;
    pub const RIGHTSKIP: u32 = REGISTERS + 8;
    pub const TOPSKIP: u32 = REGISTERS + 9;
    pub const SPLITTOPSKIP: u32 = REGISTERS + 10;
    pub const TABSKIP: u32 = REGISTERS + 11;
    pub const SPACESKIP: u32 = REGISTERS + 12;
    pub const XSPACESKIP: u32 = REGISTERS + 13;
    pub const PARFILLSKIP: u32 = REGISTERS + 14;
    pub const OUTPUT: u32 = REGISTERS;
    pub const EVERYPAR: u32 = REGISTERS + 1;
    pub const EVERYHBOX: u32 = REGISTERS + 4;
    pub const EVERYVBOX: u32 = REGISTERS + 5;
    pub const EVERYJOB: u32 = REGISTERS + 6;
    pub const EVERYCR: u32 = REGISTERS + 7;
    pub const EVERY_EOF: u32 = REGISTERS + 9;
    pub const FAM: u32 = REGISTERS + 44;
    pub const BINOPPENALTY: u32 = REGISTERS + 9;
    pub const RELPENALTY: u32 = REGISTERS + 10;
    pub const PREDISPLAYPENALTY: u32 = REGISTERS + 11;
    pub const POSTDISPLAYPENALTY: u32 = REGISTERS + 12;
    pub const DELIMITERFACTOR: u32 = REGISTERS + 18;
    pub const PREDISPLAYDIRECTION: u32 = REGISTERS + 60;
    pub const DISPLAYWIDOWPENALTY: u32 = REGISTERS + 7;
    pub const MATHSURROUND: u32 = REGISTERS + 1;
    pub const NULLDELIMITERSPACE: u32 = REGISTERS + 11;
    pub const SCRIPTSPACE: u32 = REGISTERS + 12;
    pub const PREDISPLAYSIZE: u32 = REGISTERS + 13;
    pub const DISPLAYWIDTH: u32 = REGISTERS + 14;
    pub const DISPLAYINDENT: u32 = REGISTERS + 15;
    pub const DELIMITERSHORTFALL: u32 = REGISTERS + 10;
    pub const ABOVEDISPLAYSKIP: u32 = REGISTERS + 3;
    pub const BELOWDISPLAYSKIP: u32 = REGISTERS + 4;
    pub const ABOVEDISPLAYSHORTSKIP: u32 = REGISTERS + 5;
    pub const BELOWDISPLAYSHORTSKIP: u32 = REGISTERS + 6;
    pub const THINMUSKIP: u32 = REGISTERS;
    pub const MEDMUSKIP: u32 = REGISTERS + 1;
    pub const THICKMUSKIP: u32 = REGISTERS + 2;
    pub const EVERYMATH: u32 = REGISTERS + 2;
    pub const EVERYDISPLAY: u32 = REGISTERS + 3;
    pub const PDFMINORVERSION: u32 = REGISTERS + 65;
    pub const PDFMAJORVERSION: u32 = REGISTERS + 66;
    pub const PDFCOMPRESSLEVEL: u32 = REGISTERS + 67;
    pub const PDFDECIMALDIGITS: u32 = REGISTERS + 69;
    pub const PDFHORIGIN: u32 = REGISTERS + 21;
    pub const PDFVORIGIN: u32 = REGISTERS + 22;
    pub const PDFPXDIMEN: u32 = REGISTERS + 28;
    pub const PDFOUTPUT: u32 = REGISTERS + 64;
    pub const PDFIMAGERESOLUTION: u32 = REGISTERS + 78;
    pub const PDFADJUSTSPACING: u32 = REGISTERS + 71;
    pub const PDFPROTRUDECHARS: u32 = REGISTERS + 70;
    pub const PDFADJUSTINTERWORDGLUE: u32 = REGISTERS + 88;
    pub const PDFPREPENDKERN: u32 = REGISTERS + 89;
    pub const PDFAPPENDKERN: u32 = REGISTERS + 90;
    pub const PDFPAGEWIDTH: u32 = REGISTERS + 23;
    pub const PDFPAGEHEIGHT: u32 = REGISTERS + 24;
    pub const PDFFIRSTLINEHEIGHT: u32 = REGISTERS + 29;
    pub const PDFLASTLINEDEPTH: u32 = REGISTERS + 30;
    pub const PDFEACHLINEHEIGHT: u32 = REGISTERS + 31;
    pub const PDFEACHLINEDEPTH: u32 = REGISTERS + 32;
    pub const PDFIGNOREDDIMEN: u32 = REGISTERS + 33;
    pub const PDFLINKMARGIN: u32 = REGISTERS + 25;
    pub const PDFPAGERESOURCES: u32 = REGISTERS + 12;
    /// The font, which has no name as a parameter but belongs to a group like one.
    pub const FONT: u32 = REGISTERS + 190;
    /// The first of the 48 fonts of formulas: text, script and scriptscript.
    pub const FAMILIES: u32 = REGISTERS + 200;
    // Both must lie behind the parameters that have a name.
    const _: () = assert!(super::INT_NAMES.len() <= 190);
}
