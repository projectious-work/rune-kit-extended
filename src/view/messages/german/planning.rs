//! The German texts of [`GanttDetailMessages`], [`PortfolioMessages`], [`PlanEditMessages`],
//! [`PlanWorkMessages`], [`NetworkEditMessages`] and [`PortfolioEditMessages`].

use crate::view::messages::{
    GanttDetailMessages, NetworkEditMessages, PlanEditMessages, PlanWorkMessages,
    PortfolioEditMessages, PortfolioMessages,
};

german_texts! {
    GanttDetailMessages {
        critical: "Kritischer Pfad",
        no_critical: "Der kritische Pfad lässt sich für diesen Plan nicht berechnen",
        critical_count: "kritisch: {count}",
        deadline: "Stichtag {date}",
        late: "Stichtag {date} um {days} verfehlt",
        start_no_earlier: "Anfang frühestens am {date}",
        start_no_later: "Anfang spätestens am {date}",
        start_on: "Anfang am {date}",
        finish_no_earlier: "Ende frühestens am {date}",
        finish_no_later: "Ende spätestens am {date}",
        finish_on: "Ende am {date}",
        broken: "{constraint}, nicht eingehalten",
        parts: "in {count} Teile geteilt",
        split: "Teilen",
        join: "Verbinden",
        set_deadline: "Stichtag",
        set_constraint: "Einschränkung",
        shorter: "Kürzer",
        longer: "Länger",
        clear: "Entfernen",
        keys: "X teilt, J verbindet, D setzt den Stichtag, C die Einschränkung",
        preview_split: "{title}: Pause {when}",
        preview_join: "{title}: ohne die Pause {when}",
        preview: "{title}: {value}",
        preview_no_deadline: "{title}: kein Stichtag",
        preview_no_constraint: "{title}: keine Einschränkung",
        no_group: "{title} ist eine Gruppe dieser Ansicht und kein Vorgang des Plans",
        no_split: "{title} ist zu kurz, um geteilt zu werden",
        many_pauses: "{title} hat so viele Pausen, wie ein Vorgang haben kann",
        no_pauses: "{title} hat keine Pause, die sich entfernen lässt",
    }
}

german_texts! {
    PortfolioMessages {
        toolbar: "Projektübersicht",
        mode: "Ansicht",
        projects: "Projekte",
        scenarios: "Szenarien",
        scenario: "Szenario: {name}",
        capacity: "Gemeinsame Kapazität",
        open: "Projekt öffnen",
        project: "Projekt",
        resource: "Ressource",
        all: "Alle Projekte",
        under: "{when}, {progress}\u{a0}% erledigt",
        later: "{days} später",
        earlier: "{days} früher",
        same: "gleiches Ende",
        over: "überlastete Tage: {count}",
        off: "nicht eingehaltene Termine: {count}",
        missing: "nicht enthalten",
        compared: "{scenario}: {value}",
        ends: "endet am {date}",
        used: "{percent}\u{a0}% ausgelastet",
        conflict: "{resource}, {when}: {amount} zu viel, durch {projects}",
        no_conflict: "Keine überlasteten Tage",
        choose: "Wählen Sie eine Zeile, um zu sehen, wo die Projekte eine Ressource überlasten",
        no_projects: "Keine Projekte",
        no_resources: "Keine Ressourcen",
    }
}

german_texts! {
    PlanEditMessages {
        new_task: "Neuer Vorgang",
        new_milestone: "Neuer Meilenstein",
        rename: "Umbenennen",
        delete: "Vorgang löschen",
        deeper: "Einrücken",
        higher: "Ausrücken",
        earlier: "Nach oben",
        later: "Nach unten",
        milestone_key: "Umschalt+N",
        arrange_key: "Alt+Umschalt+",
        keys: "N neuer Vorgang, R benennt um, Entf löscht den Vorgang, Alt und Umschalt mit einem Pfeil ordnen ihn ein, M verschiebt, S ändert den Anfang, E das Ende, P den Fortschritt, L verknüpft, U löscht eine Verknüpfung",
        title: "Titel des Vorgangs",
        naming_new: "Titel des neuen Vorgangs",
        naming: "Neuer Titel für {title}",
        renamed: "{before} heißt {after}",
        created: "{title} ist neu",
        deleted: "{title} ist gelöscht",
        deleted_parts: "{title} ist gelöscht, mit Teilen: {count}",
        placed_in: "{title} in {parent}",
        placed_top: "{title} auf der obersten Ebene",
        placed_before: "{place}, vor {next}",
        placing: "{title}: auf oder zwischen Vorgängen ablegen",
        no_place: "{title} kann in dieser Richtung nicht weiter",
        no_tree: "Die Vorgänge stehen in Gruppen. Zum Anlegen und Einordnen den Plan selbst anzeigen",
        to_lane: "{title} nach {lane}",
        lane_before: "Spur darüber",
        lane_after: "Spur darunter",
        roadmap_keys: "M verschiebt, S ändert den Anfang, E das Ende; dann ändern Links und Rechts die Tage, Hoch und Runter die Zeile, die Eingabetaste schlägt vor, Escape bricht ab",
        calendar_keys: "V verschiebt, S ändert den Anfang, E das Ende; dann ändern die Pfeile die Tage, die Eingabetaste schlägt vor, Escape bricht ab",
    }
}

german_texts! {
    PlanWorkMessages {
        amount: "Aufwand",
        join: "Person hinzufügen",
        leave: "Person entfernen",
        less: "Weniger",
        more: "Mehr",
        above: "Person darüber",
        below: "Person darunter",
        given: "{title} geht von {from} an {to}",
        joined: "{name} arbeitet an {title}",
        takes: "{name} an {title}: {amount}",
        left: "{name} arbeitet nicht mehr an {title}",
        already: "{name} arbeitet schon an {title}",
        no_work: "An {title} arbeitet niemand",
        all_work: "An {title} arbeiten schon alle",
        resource_keys: "M verschiebt, S ändert den Anfang, E das Ende, A den Aufwand, G fügt eine Person hinzu, Entf entfernt eine; dann ändern die Pfeile Tage, Aufwand oder Person, die Eingabetaste schlägt vor, Escape bricht ab",
        capacity_keys: "V verschiebt, S ändert den Anfang, E das Ende, A den Aufwand, G fügt eine Person hinzu, Entf entfernt eine; dann ändern die Pfeile Tage, Aufwand oder Person, die Eingabetaste schlägt vor, Escape bricht ab",
    }
}

german_texts! {
    NetworkEditMessages {
        choose: "Einen Vorgang oder eine Verknüpfung wählen, um sie zu ändern",
        keys: "C verknüpft den gewählten Vorgang: Die Pfeile wählen den anderen, T die Art, die Eingabetaste schlägt vor, Escape bricht ab. Entf löscht die gewählte Verknüpfung",
        task_keys: "C verknüpft den gewählten Vorgang: Die Pfeile wählen den anderen, T die Art, die Eingabetaste schlägt vor, Escape bricht ab. A legt danach einen Vorgang an, R benennt ihn um, Entf löscht den gewählten Vorgang oder die Verknüpfung",
    }
}

german_texts! {
    PortfolioEditMessages {
        choose: "Ein Projekt wählen, um es zu verschieben",
        stays: "{title}: {when}",
        later: "{title}: {when}, {days} später",
        earlier: "{title}: {when}, {days} früher",
        over: "überlastete Tage: {after}, vorher: {before}",
    }
}
