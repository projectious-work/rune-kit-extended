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
    CurrentGroupLevel,
    CurrentGroupType,
    CurrentIfLevel,
    CurrentIfType,
    CurrentIfBranch,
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
    ("currentgrouplevel", Prim::CurrentGroupLevel),
    ("currentgrouptype", Prim::CurrentGroupType),
    ("currentiflevel", Prim::CurrentIfLevel),
    ("currentiftype", Prim::CurrentIfType),
    ("currentifbranch", Prim::CurrentIfBranch),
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
            )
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
