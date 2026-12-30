//! The German texts of [`TourMessages`].

use crate::view::messages::TourMessages;

german_texts! {
    TourMessages {
        step: "Schritt {step} von {count}",
        back: "Zurück",
        next: "Weiter",
        done: "Fertig",
        skip: "Führung überspringen",
        tasks_done: "{done} von {count} erledigt",
        task_done: "Erledigt: {title}",
        all_done: "Alles ist eingerichtet.",
        hide: "Ausblenden: {title}",
    }
}
