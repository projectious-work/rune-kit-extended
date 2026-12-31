//! The German texts of [`NoticeMessages`].

use crate::view::messages::NoticeMessages;

const MONTHS: [&str; 12] = [
    "Januar",
    "Februar",
    "März",
    "April",
    "Mai",
    "Juni",
    "Juli",
    "August",
    "September",
    "Oktober",
    "November",
    "Dezember",
];

impl NoticeMessages {
    /// The same texts in German.
    pub fn german() -> NoticeMessages {
        NoticeMessages {
            center: "Mitteilungen".into(),
            bell: "Mitteilungen".into(),
            bell_unread: "Mitteilungen, {count} ungelesen".into(),
            filter: "Welche Mitteilungen".into(),
            filter_all: "Alle".into(),
            filter_unread: "Ungelesen ({count})".into(),
            read_all: "Alle als gelesen markieren".into(),
            clear: "Alle entfernen".into(),
            mark_read: "Als gelesen markieren: {title}".into(),
            mark_unread: "Als ungelesen markieren: {title}".into(),
            remove: "Entfernen: {title}".into(),
            unread: "Ungelesen: {title}".into(),
            empty: "Keine Mitteilungen".into(),
            empty_unread: "Alles ist gelesen".into(),
            limited: "Die neuesten {shown} von {count} Mitteilungen".into(),
            level_info: "Hinweis".into(),
            level_success: "Erfolg".into(),
            level_warning: "Warnung".into(),
            level_error: "Fehler".into(),
            today: "Heute".into(),
            yesterday: "Gestern".into(),
            date: "{day}. {month} {year}".into(),
            months: MONTHS.map(String::from),
            time: "{hour}:{minute}".into(),
            activity: "Aktivitäten".into(),
            activity_filter: "Wessen Aktivitäten".into(),
            activity_everyone: "Alle".into(),
            activity_open: "{target} öffnen".into(),
            activity_more: "Frühere Aktivitäten anzeigen".into(),
            activity_loading: "Frühere Aktivitäten werden geladen".into(),
            activity_failed: "Die früheren Aktivitäten konnten nicht geladen werden".into(),
            activity_retry: "Erneut versuchen".into(),
            activity_empty: "Keine Aktivitäten".into(),
        }
    }
}
