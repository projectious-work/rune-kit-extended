//! The words that Rune itself shows, in German.

use rune::Label;

/// The German name of a word that Rune shows, for `rune::set_labels`; `None` for the names of the
/// host and for a word that this version does not know.
pub fn german_label(label: Label<'_>) -> Option<String> {
    if let Some(text) = plain(&label).or_else(|| macos(&label)) {
        return Some(text.into());
    }
    Some(match label {
        Label::Menu("Edit") => "Bearbeiten".into(),
        Label::Menu("Window") => "Fenster".into(),
        Label::Key(word) => key(word)?.into(),
        Label::About(app) => format!("Über {app}"),
        Label::Hide(app) => format!("{app} ausblenden"),
        Label::Quit(app) => format!("{app} beenden"),
        Label::MoreNestedLines(1) => "1 weitere verschachtelte Zeile".into(),
        Label::MoreNestedLines(count) => format!("{count} weitere verschachtelte Zeilen"),
        Label::Search(Some(name)) if !name.is_empty() => format!("{name} durchsuchen"),
        Label::Search(_) => "Suchen".into(),
        Label::MatchCount(current, total) => format!("{current} von {total}"),
        Label::ExpandFold(line) => format!("Abschnitt in Zeile {line} ausklappen"),
        Label::CollapseFold(line) => format!("Abschnitt in Zeile {line} einklappen"),
        Label::ResizeColumn(column) => format!("Breite von {column} ändern"),
        _ => return None,
    })
}

/// The words of controls and menus on every platform.
fn plain(label: &Label<'_>) -> Option<&'static str> {
    Some(match label {
        Label::Cut => "Ausschneiden",
        Label::Copy => "Kopieren",
        Label::Paste => "Einfügen",
        Label::SelectAll => "Alles auswählen",
        Label::Undo => "Rückgängig",
        Label::Redo => "Wiederholen",
        Label::LearnSpelling => "Zum Wörterbuch hinzufügen",
        Label::NoGuesses => "Keine Vorschläge",
        Label::Spellcheck => "Rechtschreibprüfung",
        Label::SpellcheckLanguages => "Sprachen der Rechtschreibprüfung",
        Label::Minimize => "Minimieren",
        Label::Maximize => "Maximieren",
        Label::Restore => "Wiederherstellen",
        Label::Close => "Schließen",
        Label::OpenLink => "Link öffnen",
        Label::CopyLink => "Link kopieren",
        Label::SaveImageAs => "Bild speichern unter …",
        Label::CopyImage => "Bild kopieren",
        Label::CopyImageAddress => "Bildadresse kopieren",
        Label::Clear => "Leeren",
        Label::CloseTab => "Tab schließen",
        Label::Working => "In Arbeit",
        Label::NeedsAttention => "Braucht Aufmerksamkeit",
        Label::Unread => "Ungelesen",
        Label::Failed => "Fehlgeschlagen",
        Label::Saved => "Gespeichert",
        Label::Loading => "Wird geladen",
        Label::ZoomIn => "Vergrößern",
        Label::ZoomOut => "Verkleinern",
        Label::ZoomToFit => "Einpassen",
        Label::ContextMenu => "Kontextmenü",
        Label::MoveUp => "Nach oben",
        Label::MoveDown => "Nach unten",
        Label::PreviousMatch => "Voriger Treffer",
        Label::NextMatch => "Nächster Treffer",
        Label::NoMatches => "Keine Treffer",
        Label::TextInput => "Texteingabe",
        Label::PasswordInput => "Passworteingabe",
        Label::ResizeColumnHint => {
            "Ziehen oder die Pfeiltasten links und rechts benutzen; Eingabetaste passt an oder setzt zurück"
        }
        Label::Cancel => "Abbrechen",
        _ => return None,
    })
}

/// The words of the menu bar on macOS.
fn macos(label: &Label<'_>) -> Option<&'static str> {
    Some(match label {
        Label::Zoom => "Zoomen",
        Label::BringAllToFront => "Alle nach vorne bringen",
        Label::StartDictation => "Diktat starten …",
        Label::EmojiAndSymbols => "Emoji & Symbole",
        Label::SpellingAndGrammar => "Rechtschreibung und Grammatik",
        Label::CheckSpellingWhileTyping => "Während der Texteingabe prüfen",
        Label::Substitutions => "Ersetzungen",
        Label::SmartQuotes => "Intelligente Anführungszeichen",
        Label::SmartDashes => "Intelligente Bindestriche",
        Label::TextReplacement => "Textersetzung",
        Label::Services => "Dienste",
        Label::HideOthers => "Andere ausblenden",
        Label::ShowAll => "Alle einblenden",
        _ => return None,
    })
}

/// The words on the keys of a German keyboard; a key that is named the same stays.
fn key(word: &str) -> Option<&'static str> {
    Some(match word {
        "Ctrl" => "Strg",
        "Shift" => "Umschalt",
        "Enter" => "Eingabe",
        "Space" => "Leertaste",
        "Backspace" => "Rücktaste",
        "Delete" => "Entf",
        "Insert" => "Einfg",
        "Home" => "Pos1",
        "End" => "Ende",
        "Page Up" => "Bild auf",
        "Page Down" => "Bild ab",
        "Up" => "Pfeil auf",
        "Down" => "Pfeil ab",
        "Left" => "Pfeil links",
        "Right" => "Pfeil rechts",
        _ => return None,
    })
}
