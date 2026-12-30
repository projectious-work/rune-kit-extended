//! The German texts of [`CanvasNoteMessages`].

use crate::view::messages::CanvasNoteMessages;

german_texts! {
    CanvasNoteMessages {
        note_text: "Text der Haftnotiz",
        note_empty: "Notiz schreiben",
        author: "Geschrieben von {name}",
        title: "Titel",
        text: "Beschreibung",
        person: "Person",
        due: "Fällig am",
        due_wrong: "Datum so schreiben: {example}",
        overdue: "{day}, überfällig",
        progress: "Status",
        open: "Offen",
        doing: "In Arbeit",
        blocked: "Blockiert",
        done: "Erledigt",
        task: "Schritt",
        task_add: "Schritt hinzufügen",
        task_remove: "Schritt {text} entfernen",
        tasks_done: "{done} von {count} Schritten erledigt",
        tags: "Etiketten: {names}",
        tag: "Etikett",
        tag_add: "Etikett hinzufügen",
        tag_remove: "Etikett {name} entfernen",
        agree: "Zustimmung",
        love: "Gefällt mir sehr",
        idea: "Gute Idee",
        question: "Unklar",
        reaction: "{sign}: {count}",
    }
}
