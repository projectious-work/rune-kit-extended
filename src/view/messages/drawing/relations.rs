//! The texts of `model.drawing.relations`.

/// The German texts by the English ones.
pub(super) const GERMAN: super::Texts = &[
    (
        "Entities: {entities}, relations: {relations}",
        "Entitäten: {entities}, Beziehungen: {relations}",
    ),
    ("weak entity", "schwache Entität"),
    ("key", "Schlüssel"),
    ("foreign key", "Fremdschlüssel"),
    ("several values", "mehrere Werte"),
    ("calculated", "berechnet"),
    ("exactly one", "genau eins"),
    ("none or one", "keins oder eins"),
    ("one or more", "eins oder mehr"),
    ("any number", "beliebig viele"),
    // What can stand at the caret, the help beside the text, and mistakes.
    (
        "Nothing closes this bracket.",
        "Diese Klammer wird nicht geschlossen.",
    ),
    (
        "Write an entity, such as: customer",
        "Schreiben Sie eine Entität, etwa: customer",
    ),
    (
        "Write a relation as: customer ||..o{ order : places",
        "Schreiben Sie eine Beziehung so: customer ||..o{ order : places",
    ),
    (
        "Behind this bracket begins a new line.",
        "Hinter dieser Klammer beginnt eine neue Zeile.",
    ),
    (
        "An attribute has a type and a name, and then PK, FK, many or derived.",
        "Ein Attribut hat einen Typ und einen Namen, danach PK, FK, many oder derived.",
    ),
    (
        "an entity; also one that only a relation names is drawn",
        "eine Entität; auch eine, die nur in einer Beziehung vorkommt, wird gezeichnet",
    ),
    (
        "an entity that shows another text",
        "eine Entität, die einen anderen Text zeigt",
    ),
    (
        "its attributes: a type, a name, and whether it is a key",
        "ihre Attribute: Typ, Name und ob es ein Schlüssel ist",
    ),
    (
        "one customer places any number of orders",
        "ein Kunde gibt beliebig viele Bestellungen auf",
    ),
    (
        "|| exactly one, o| none or one, |{ one or more, o{ any number",
        "|| genau eins, o| keins oder eins, |{ eins oder mehr, o{ beliebig viele",
    ),
    (
        "-- gives a weak entity a part of its key; .. does not",
        "-- gibt einer schwachen Entität einen Teil ihres Schlüssels, .. nicht",
    ),
    (
        "what each one is in the relation",
        "was jede in der Beziehung ist",
    ),
    (
        "from top to bottom; LR is from left to right",
        "von oben nach unten; LR ist von links nach rechts",
    ),
    (
        "diamonds and ellipses in place of tables",
        "Rauten und Ellipsen statt Tabellen",
    ),
    ("one to any number", "eins zu beliebig vielen"),
    ("one to one or more", "eins zu einem oder mehr"),
    ("one to none or one", "eins zu keinem oder einem"),
    ("one to exactly one", "eins zu genau einem"),
    (
        "any number to any number",
        "beliebig viele zu beliebig vielen",
    ),
    (
        "one to one or more, which need it for their key",
        "eins zu einem oder mehr, die es für ihren Schlüssel brauchen",
    ),
    (
        "These are too many attributes.",
        "Das sind zu viele Attribute.",
    ),
    (
        "Behind the name of a relation can stand only { for its attributes.",
        "Hinter dem Namen einer Beziehung kann nur { für ihre Attribute stehen.",
    ),
    (
        "an entity, and a relation from it",
        "eine Entität und eine Beziehung von ihr aus",
    ),
    ("a new entity", "eine neue Entität"),
    (
        "an entity that needs another one for its key",
        "eine Entität, die für ihren Schlüssel eine andere braucht",
    ),
    (
        "how related entities stand",
        "wie verbundene Entitäten stehen",
    ),
    ("tables or diamonds", "Tabellen oder Rauten"),
    ("from left to right", "von links nach rechts"),
    ("from top to bottom", "von oben nach unten"),
    ("diamonds and ellipses", "Rauten und Ellipsen"),
    ("tables with crow's feet", "Tabellen mit Krähenfüßen"),
    ("an entity", "eine Entität"),
    ("what the relation is called", "wie die Beziehung heißt"),
    (
        "what it is in this relation",
        "was sie in dieser Beziehung ist",
    ),
    ("one more entity", "noch eine Entität"),
    ("its attributes", "ihre Attribute"),
    ("a type", "ein Typ"),
    ("the end of the attributes", "das Ende der Attribute"),
    ("a part of the key", "ein Teil des Schlüssels"),
    (
        "the key of another entity",
        "der Schlüssel einer anderen Entität",
    ),
    (
        "one thing can have several values",
        "eine Sache kann mehrere Werte haben",
    ),
    ("calculated from others", "aus anderen berechnet"),
    ("Too many entities.", "Zu viele Entitäten."),
    ("The text says this already.", "Das steht schon im Text."),
    (
        "Write direction LR or direction TB.",
        "Schreiben Sie direction LR oder direction TB.",
    ),
    (
        "Write notation chen or notation crow.",
        "Schreiben Sie notation chen oder notation crow.",
    ),
    (
        "There is an entity with this name already.",
        "Eine Entität mit diesem Namen gibt es schon.",
    ),
    ("Too many relations.", "Zu viele Beziehungen."),
    (
        "This relation has too many ends.",
        "Diese Beziehung hat zu viele Enden.",
    ),
    (
        "Write one more entity as: , o{ product",
        "Schreiben Sie eine weitere Entität so: , o{ product",
    ),
    (
        "Write behind a colon what the relation is called, such as: : places",
        "Schreiben Sie hinter einen Doppelpunkt, wie die Beziehung heißt, etwa: : places",
    ),
    (
        "There is an entity or a relation with this name already.",
        "Eine Entität oder Beziehung mit diesem Namen gibt es schon.",
    ),
    (
        "Write the text that it shows as: customer[\"Our customers\"]",
        "Schreiben Sie den Text, den sie zeigt, so: customer[\"Our customers\"]",
    ),
];
