//! The commands that TeX knows without a definition.

/// A command of TeX or e-TeX that is no parameter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Prim {
    Relax,
    EndCsName,
    CsName,
    ExpandAfter,
    NoExpand,
    Number,
    RomanNumeral,
    StringOf,
    MeaningOf,
    JobName,
    FontName,
    The,
    Input,
    EndInput,
    TopMark,
    FirstMark,
    BotMark,
    SplitFirstMark,
    SplitBotMark,
    If,
    IfCat,
    IfNum,
    IfDim,
    IfOdd,
    IfVMode,
    IfHMode,
    IfMMode,
    IfInner,
    IfVoid,
    IfHBox,
    IfVBox,
    IfX,
    IfEof,
    IfTrue,
    IfFalse,
    IfCase,
    IfDefined,
    IfCsName,
    IfFontChar,
    Unless,
    Fi,
    Else,
    Or,
    ETexRevision,
    Unexpanded,
    Detokenize,
    ScanTokens,
    Expanded,
    StrCmp,
    FileSize,
    PdfRevision,
    CreationDate,
    Def,
    GDef,
    EDef,
    XDef,
    Let,
    FutureLet,
    Long,
    Outer,
    Global,
    Protected,
    CharDef,
    MathCharDef,
    CountDef,
    DimenDef,
    SkipDef,
    MuSkipDef,
    ToksDef,
    Count,
    Dimen,
    Skip,
    MuSkip,
    Toks,
    Advance,
    Multiply,
    Divide,
    CatCode,
    LcCode,
    UcCode,
    SfCode,
    MathCode,
    DelCode,
    BeginGroup,
    EndGroup,
    AfterGroup,
    AfterAssignment,
    IgnoreSpaces,
    Message,
    ErrMessage,
    Write,
    Immediate,
    OpenOut,
    CloseOut,
    OpenIn,
    CloseIn,
    Read,
    ReadLine,
    Show,
    ShowThe,
    ShowTokens,
    Uppercase,
    Lowercase,
    BatchMode,
    NonstopMode,
    ScrollMode,
    ErrorStopMode,
    InteractionMode,
    End,
    Dump,
    Par,
    Char,
    FontOf,
    TextFont,
    ScriptFont,
    ScriptScriptFont,
    FontDimen,
    HyphenChar,
    SkewChar,
    FontCharWd,
    FontCharHt,
    FontCharDp,
    FontCharIc,
    Wd,
    Ht,
    Dp,
    SetBox,
    BoxOf,
    Copy,
    LastBox,
    HBox,
    VBox,
    VTop,
    UnHBox,
    UnHCopy,
    UnVBox,
    UnVCopy,
    Raise,
    Lower,
    MoveLeft,
    MoveRight,
    ShipOut,
    Leaders,
    CLeaders,
    XLeaders,
    HSkip,
    HFil,
    HFill,
    HSs,
    HFilNeg,
    VSkip,
    VFil,
    VFill,
    VSs,
    VFilNeg,
    KernOf,
    PenaltyOf,
    UnSkip,
    UnKern,
    UnPenalty,
    LastSkip,
    LastKern,
    LastPenalty,
    LastNodeType,
    HRule,
    VRule,
    Indent,
    NoIndent,
    Accent,
    Slash,
    Space,
    Hyphen,
    DiscretionaryOf,
    NoBoundary,
    VAdjust,
    InsertOf,
    MarkOf,
    Marks,
    Special,
    SetLanguage,
    ShowBox,
    ShowLists,
    Patterns,
    Hyphenation,
    PrevDepth,
    SpaceFactor,
    PrevGraf,
    ParShape,
    InterLinePenalties,
    ClubPenalties,
    WidowPenalties,
    DisplayWidowPenalties,
    ParShapeLength,
    ParShapeIndent,
    ParShapeDimen,
    NumExpr,
    DimExpr,
    GlueExpr,
    MuExpr,
    GlueStretch,
    GlueShrink,
    GlueStretchOrder,
    GlueShrinkOrder,
    GlueToMu,
    MuToGlue,
    InputLineNo,
    BadnessOf,
    ETexVersion,
    PdfVersion,
    ShellEscape,
    CurrentGroupLevel,
    CurrentGroupType,
    CurrentIfLevel,
    CurrentIfType,
    CurrentIfBranch,
    PageGoal,
    PageTotal,
    PageStretch,
    PageFilStretch,
    PageFillStretch,
    PageFilllStretch,
    PageShrink,
    PageDepth,
    DeadCycles,
    InsertPenalties,
    VSplit,
    PageDiscards,
    SplitDiscards,
    TopMarks,
    FirstMarks,
    BotMarks,
    SplitFirstMarks,
    SplitBotMarks,
    HAlign,
    VAlign,
    Span,
    Cr,
    CrCr,
    NoAlign,
    Omit,
    MathChar,
    Delimiter,
    MathOrd,
    MathOp,
    MathBin,
    MathRel,
    MathOpen,
    MathClose,
    MathPunct,
    MathInner,
    Underline,
    Overline,
    DisplayLimits,
    Limits,
    NoLimits,
    Radical,
    MathAccent,
    VCenter,
    DisplayStyle,
    TextStyle,
    ScriptStyle,
    ScriptScriptStyle,
    NonScript,
    MathChoice,
    Above,
    Over,
    Atop,
    AboveWithDelims,
    OverWithDelims,
    AtopWithDelims,
    Left,
    Middle,
    Right,
    MSkip,
    MKern,
    EqNo,
    LeqNo,
}

/// Every command with its name.
pub(crate) const PRIMS: &[(&str, Prim)] = &[
    ("relax", Prim::Relax),
    ("endcsname", Prim::EndCsName),
    ("csname", Prim::CsName),
    ("expandafter", Prim::ExpandAfter),
    ("noexpand", Prim::NoExpand),
    ("number", Prim::Number),
    ("romannumeral", Prim::RomanNumeral),
    ("string", Prim::StringOf),
    ("meaning", Prim::MeaningOf),
    ("jobname", Prim::JobName),
    ("fontname", Prim::FontName),
    ("the", Prim::The),
    ("input", Prim::Input),
    ("endinput", Prim::EndInput),
    ("topmark", Prim::TopMark),
    ("firstmark", Prim::FirstMark),
    ("botmark", Prim::BotMark),
    ("splitfirstmark", Prim::SplitFirstMark),
    ("splitbotmark", Prim::SplitBotMark),
    ("if", Prim::If),
    ("ifcat", Prim::IfCat),
    ("ifnum", Prim::IfNum),
    ("ifdim", Prim::IfDim),
    ("ifodd", Prim::IfOdd),
    ("ifvmode", Prim::IfVMode),
    ("ifhmode", Prim::IfHMode),
    ("ifmmode", Prim::IfMMode),
    ("ifinner", Prim::IfInner),
    ("ifvoid", Prim::IfVoid),
    ("ifhbox", Prim::IfHBox),
    ("ifvbox", Prim::IfVBox),
    ("ifx", Prim::IfX),
    ("ifeof", Prim::IfEof),
    ("iftrue", Prim::IfTrue),
    ("iffalse", Prim::IfFalse),
    ("ifcase", Prim::IfCase),
    ("ifdefined", Prim::IfDefined),
    ("ifcsname", Prim::IfCsName),
    ("iffontchar", Prim::IfFontChar),
    ("unless", Prim::Unless),
    ("fi", Prim::Fi),
    ("else", Prim::Else),
    ("or", Prim::Or),
    ("eTeXrevision", Prim::ETexRevision),
    ("unexpanded", Prim::Unexpanded),
    ("detokenize", Prim::Detokenize),
    ("scantokens", Prim::ScanTokens),
    ("expanded", Prim::Expanded),
    ("pdfstrcmp", Prim::StrCmp),
    ("pdffilesize", Prim::FileSize),
    ("pdftexrevision", Prim::PdfRevision),
    ("pdfcreationdate", Prim::CreationDate),
    ("def", Prim::Def),
    ("gdef", Prim::GDef),
    ("edef", Prim::EDef),
    ("xdef", Prim::XDef),
    ("let", Prim::Let),
    ("futurelet", Prim::FutureLet),
    ("long", Prim::Long),
    ("outer", Prim::Outer),
    ("global", Prim::Global),
    ("protected", Prim::Protected),
    ("chardef", Prim::CharDef),
    ("mathchardef", Prim::MathCharDef),
    ("countdef", Prim::CountDef),
    ("dimendef", Prim::DimenDef),
    ("skipdef", Prim::SkipDef),
    ("muskipdef", Prim::MuSkipDef),
    ("toksdef", Prim::ToksDef),
    ("count", Prim::Count),
    ("dimen", Prim::Dimen),
    ("skip", Prim::Skip),
    ("muskip", Prim::MuSkip),
    ("toks", Prim::Toks),
    ("advance", Prim::Advance),
    ("multiply", Prim::Multiply),
    ("divide", Prim::Divide),
    ("catcode", Prim::CatCode),
    ("lccode", Prim::LcCode),
    ("uccode", Prim::UcCode),
    ("sfcode", Prim::SfCode),
    ("mathcode", Prim::MathCode),
    ("delcode", Prim::DelCode),
    ("begingroup", Prim::BeginGroup),
    ("endgroup", Prim::EndGroup),
    ("aftergroup", Prim::AfterGroup),
    ("afterassignment", Prim::AfterAssignment),
    ("ignorespaces", Prim::IgnoreSpaces),
    ("message", Prim::Message),
    ("errmessage", Prim::ErrMessage),
    ("write", Prim::Write),
    ("immediate", Prim::Immediate),
    ("openout", Prim::OpenOut),
    ("closeout", Prim::CloseOut),
    ("openin", Prim::OpenIn),
    ("closein", Prim::CloseIn),
    ("read", Prim::Read),
    ("readline", Prim::ReadLine),
    ("show", Prim::Show),
    ("showthe", Prim::ShowThe),
    ("showtokens", Prim::ShowTokens),
    ("uppercase", Prim::Uppercase),
    ("lowercase", Prim::Lowercase),
    ("batchmode", Prim::BatchMode),
    ("nonstopmode", Prim::NonstopMode),
    ("scrollmode", Prim::ScrollMode),
    ("errorstopmode", Prim::ErrorStopMode),
    ("interactionmode", Prim::InteractionMode),
    ("end", Prim::End),
    ("dump", Prim::Dump),
    ("par", Prim::Par),
    ("char", Prim::Char),
    ("font", Prim::FontOf),
    ("textfont", Prim::TextFont),
    ("scriptfont", Prim::ScriptFont),
    ("scriptscriptfont", Prim::ScriptScriptFont),
    ("fontdimen", Prim::FontDimen),
    ("hyphenchar", Prim::HyphenChar),
    ("skewchar", Prim::SkewChar),
    ("fontcharwd", Prim::FontCharWd),
    ("fontcharht", Prim::FontCharHt),
    ("fontchardp", Prim::FontCharDp),
    ("fontcharic", Prim::FontCharIc),
    ("wd", Prim::Wd),
    ("ht", Prim::Ht),
    ("dp", Prim::Dp),
    ("setbox", Prim::SetBox),
    ("box", Prim::BoxOf),
    ("copy", Prim::Copy),
    ("lastbox", Prim::LastBox),
    ("hbox", Prim::HBox),
    ("vbox", Prim::VBox),
    ("vtop", Prim::VTop),
    ("unhbox", Prim::UnHBox),
    ("unhcopy", Prim::UnHCopy),
    ("unvbox", Prim::UnVBox),
    ("unvcopy", Prim::UnVCopy),
    ("raise", Prim::Raise),
    ("lower", Prim::Lower),
    ("moveleft", Prim::MoveLeft),
    ("moveright", Prim::MoveRight),
    ("shipout", Prim::ShipOut),
    ("leaders", Prim::Leaders),
    ("cleaders", Prim::CLeaders),
    ("xleaders", Prim::XLeaders),
    ("hskip", Prim::HSkip),
    ("hfil", Prim::HFil),
    ("hfill", Prim::HFill),
    ("hss", Prim::HSs),
    ("hfilneg", Prim::HFilNeg),
    ("vskip", Prim::VSkip),
    ("vfil", Prim::VFil),
    ("vfill", Prim::VFill),
    ("vss", Prim::VSs),
    ("vfilneg", Prim::VFilNeg),
    ("kern", Prim::KernOf),
    ("penalty", Prim::PenaltyOf),
    ("unskip", Prim::UnSkip),
    ("unkern", Prim::UnKern),
    ("unpenalty", Prim::UnPenalty),
    ("lastskip", Prim::LastSkip),
    ("lastkern", Prim::LastKern),
    ("lastpenalty", Prim::LastPenalty),
    ("lastnodetype", Prim::LastNodeType),
    ("hrule", Prim::HRule),
    ("vrule", Prim::VRule),
    ("indent", Prim::Indent),
    ("noindent", Prim::NoIndent),
    ("accent", Prim::Accent),
    ("/", Prim::Slash),
    (" ", Prim::Space),
    ("-", Prim::Hyphen),
    ("discretionary", Prim::DiscretionaryOf),
    ("noboundary", Prim::NoBoundary),
    ("vadjust", Prim::VAdjust),
    ("insert", Prim::InsertOf),
    ("mark", Prim::MarkOf),
    ("marks", Prim::Marks),
    ("special", Prim::Special),
    ("setlanguage", Prim::SetLanguage),
    ("showbox", Prim::ShowBox),
    ("showlists", Prim::ShowLists),
    ("patterns", Prim::Patterns),
    ("hyphenation", Prim::Hyphenation),
    ("prevdepth", Prim::PrevDepth),
    ("spacefactor", Prim::SpaceFactor),
    ("prevgraf", Prim::PrevGraf),
    ("parshape", Prim::ParShape),
    ("interlinepenalties", Prim::InterLinePenalties),
    ("clubpenalties", Prim::ClubPenalties),
    ("widowpenalties", Prim::WidowPenalties),
    ("displaywidowpenalties", Prim::DisplayWidowPenalties),
    ("parshapelength", Prim::ParShapeLength),
    ("parshapeindent", Prim::ParShapeIndent),
    ("parshapedimen", Prim::ParShapeDimen),
    ("numexpr", Prim::NumExpr),
    ("dimexpr", Prim::DimExpr),
    ("glueexpr", Prim::GlueExpr),
    ("muexpr", Prim::MuExpr),
    ("gluestretch", Prim::GlueStretch),
    ("glueshrink", Prim::GlueShrink),
    ("gluestretchorder", Prim::GlueStretchOrder),
    ("glueshrinkorder", Prim::GlueShrinkOrder),
    ("gluetomu", Prim::GlueToMu),
    ("mutoglue", Prim::MuToGlue),
    ("inputlineno", Prim::InputLineNo),
    ("badness", Prim::BadnessOf),
    ("eTeXversion", Prim::ETexVersion),
    ("pdftexversion", Prim::PdfVersion),
    ("pdfshellescape", Prim::ShellEscape),
    ("currentgrouplevel", Prim::CurrentGroupLevel),
    ("currentgrouptype", Prim::CurrentGroupType),
    ("currentiflevel", Prim::CurrentIfLevel),
    ("currentiftype", Prim::CurrentIfType),
    ("currentifbranch", Prim::CurrentIfBranch),
    ("pagegoal", Prim::PageGoal),
    ("pagetotal", Prim::PageTotal),
    ("pagestretch", Prim::PageStretch),
    ("pagefilstretch", Prim::PageFilStretch),
    ("pagefillstretch", Prim::PageFillStretch),
    ("pagefilllstretch", Prim::PageFilllStretch),
    ("pageshrink", Prim::PageShrink),
    ("pagedepth", Prim::PageDepth),
    ("deadcycles", Prim::DeadCycles),
    ("insertpenalties", Prim::InsertPenalties),
    ("vsplit", Prim::VSplit),
    ("pagediscards", Prim::PageDiscards),
    ("splitdiscards", Prim::SplitDiscards),
    ("topmarks", Prim::TopMarks),
    ("firstmarks", Prim::FirstMarks),
    ("botmarks", Prim::BotMarks),
    ("splitfirstmarks", Prim::SplitFirstMarks),
    ("splitbotmarks", Prim::SplitBotMarks),
    ("halign", Prim::HAlign),
    ("valign", Prim::VAlign),
    ("span", Prim::Span),
    ("cr", Prim::Cr),
    ("crcr", Prim::CrCr),
    ("noalign", Prim::NoAlign),
    ("omit", Prim::Omit),
    ("mathchar", Prim::MathChar),
    ("delimiter", Prim::Delimiter),
    ("mathord", Prim::MathOrd),
    ("mathop", Prim::MathOp),
    ("mathbin", Prim::MathBin),
    ("mathrel", Prim::MathRel),
    ("mathopen", Prim::MathOpen),
    ("mathclose", Prim::MathClose),
    ("mathpunct", Prim::MathPunct),
    ("mathinner", Prim::MathInner),
    ("underline", Prim::Underline),
    ("overline", Prim::Overline),
    ("displaylimits", Prim::DisplayLimits),
    ("limits", Prim::Limits),
    ("nolimits", Prim::NoLimits),
    ("radical", Prim::Radical),
    ("mathaccent", Prim::MathAccent),
    ("vcenter", Prim::VCenter),
    ("displaystyle", Prim::DisplayStyle),
    ("textstyle", Prim::TextStyle),
    ("scriptstyle", Prim::ScriptStyle),
    ("scriptscriptstyle", Prim::ScriptScriptStyle),
    ("nonscript", Prim::NonScript),
    ("mathchoice", Prim::MathChoice),
    ("above", Prim::Above),
    ("over", Prim::Over),
    ("atop", Prim::Atop),
    ("abovewithdelims", Prim::AboveWithDelims),
    ("overwithdelims", Prim::OverWithDelims),
    ("atopwithdelims", Prim::AtopWithDelims),
    ("left", Prim::Left),
    ("middle", Prim::Middle),
    ("right", Prim::Right),
    ("mskip", Prim::MSkip),
    ("mkern", Prim::MKern),
    ("eqno", Prim::EqNo),
    ("leqno", Prim::LeqNo),
];

impl Prim {
    pub fn name(self) -> &'static str {
        PRIMS
            .iter()
            .find(|(_, p)| *p == self)
            .map_or("", |(n, _)| n)
    }

    /// Whether TeX replaces it by other tokens while it reads, as it does with macros.
    pub fn is_expandable(self) -> bool {
        use Prim as P;
        self.is_condition()
            || matches!(
                self,
                P::CsName
                    | P::ExpandAfter
                    | P::NoExpand
                    | P::Number
                    | P::RomanNumeral
                    | P::StringOf
                    | P::MeaningOf
                    | P::JobName
                    | P::FontName
                    | P::The
                    | P::Input
                    | P::EndInput
                    | P::TopMark
                    | P::FirstMark
                    | P::BotMark
                    | P::SplitFirstMark
                    | P::SplitBotMark
                    | P::TopMarks
                    | P::FirstMarks
                    | P::BotMarks
                    | P::SplitFirstMarks
                    | P::SplitBotMarks
                    | P::Unless
                    | P::Fi
                    | P::Else
                    | P::Or
                    | P::ETexRevision
                    | P::Unexpanded
                    | P::Detokenize
                    | P::ScanTokens
                    | P::Expanded
                    | P::StrCmp
                    | P::FileSize
                    | P::PdfRevision
                    | P::CreationDate
            )
    }

    /// Whether it gives a box.
    pub fn is_box(self) -> bool {
        use Prim as P;
        matches!(
            self,
            P::BoxOf | P::Copy | P::LastBox | P::HBox | P::VBox | P::VTop | P::VSplit
        )
    }

    /// Whether it gives a space in this direction.
    pub fn is_skip(self, vertical: bool) -> bool {
        use Prim as P;
        if vertical {
            matches!(self, P::VSkip | P::VFil | P::VFill | P::VSs | P::VFilNeg)
        } else {
            matches!(self, P::HSkip | P::HFil | P::HFill | P::HSs | P::HFilNeg)
        }
    }

    /// Whether it begins a paragraph when it stands between paragraphs.
    pub fn begins_paragraph(self) -> bool {
        use Prim as P;
        self.is_skip(false)
            || matches!(
                self,
                P::Char
                    | P::VAlign
                    | P::UnHBox
                    | P::UnHCopy
                    | P::VRule
                    | P::Accent
                    | P::DiscretionaryOf
                    | P::Hyphen
                    | P::Space
                    | P::NoBoundary
            )
    }

    /// Whether only a formula can hold it.
    pub fn needs_math(self) -> bool {
        use Prim as P;
        matches!(
            self,
            P::MathChar
                | P::Delimiter
                | P::MathOrd
                | P::MathOp
                | P::MathBin
                | P::MathRel
                | P::MathOpen
                | P::MathClose
                | P::MathPunct
                | P::MathInner
                | P::Underline
                | P::Overline
                | P::DisplayLimits
                | P::Limits
                | P::NoLimits
                | P::Radical
                | P::MathAccent
                | P::VCenter
                | P::DisplayStyle
                | P::TextStyle
                | P::ScriptStyle
                | P::ScriptScriptStyle
                | P::NonScript
                | P::MathChoice
                | P::Above
                | P::Over
                | P::Atop
                | P::AboveWithDelims
                | P::OverWithDelims
                | P::AtopWithDelims
                | P::Left
                | P::Middle
                | P::Right
                | P::MSkip
                | P::MKern
        )
    }

    /// Whether it ends a paragraph.
    pub fn needs_vertical(self) -> bool {
        use Prim as P;
        self.is_skip(true)
            || matches!(
                self,
                P::End
                    | P::Dump
                    | P::HRule
                    | P::HAlign
                    | P::UnVBox
                    | P::UnVCopy
                    | P::PageDiscards
                    | P::SplitDiscards
            )
    }

    /// The place of a list such as `\parshape`, and how many numbers each line has.
    pub fn shape(self) -> Option<(u32, usize)> {
        Some(match self {
            Prim::ParShape => (0, 2),
            Prim::InterLinePenalties => (1, 1),
            Prim::ClubPenalties => (2, 1),
            Prim::WidowPenalties => (3, 1),
            Prim::DisplayWidowPenalties => (4, 1),
            _ => return None,
        })
    }

    /// Whether it begins a condition.
    pub fn is_condition(self) -> bool {
        self.condition_number().is_some()
    }

    /// The number that `\currentiftype` gives for it.
    pub fn condition_number(self) -> Option<i32> {
        use Prim as P;
        const ORDER: [Prim; 20] = [
            P::If,
            P::IfCat,
            P::IfNum,
            P::IfDim,
            P::IfOdd,
            P::IfVMode,
            P::IfHMode,
            P::IfMMode,
            P::IfInner,
            P::IfVoid,
            P::IfHBox,
            P::IfVBox,
            P::IfX,
            P::IfEof,
            P::IfTrue,
            P::IfFalse,
            P::IfCase,
            P::IfDefined,
            P::IfCsName,
            P::IfFontChar,
        ];
        let at = ORDER.iter().position(|p| *p == self)?;
        i32::try_from(at + 1).ok()
    }
}
