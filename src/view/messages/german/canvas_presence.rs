//! The German texts of [`CanvasPresenceMessages`].

use crate::view::messages::CanvasPresenceMessages;

impl CanvasPresenceMessages {
    /// The same texts in German.
    pub fn german() -> CanvasPresenceMessages {
        CanvasPresenceMessages {
            show: "Zeiger der anderen zeigen".into(),
            gather: "Alle zu mir holen".into(),
            gathered: "Alle kommen zu deinem Ausschnitt".into(),
            following: "Du folgst {name}".into(),
            called: "{name} holt dich zum eigenen Ausschnitt".into(),
            stop: "Nicht mehr folgen".into(),
            missed:
                "Jemand anders hat dasselbe geändert. Deine letzte Änderung wurde nicht übernommen."
                    .into(),
            close: "Schließen".into(),
        }
    }
}
