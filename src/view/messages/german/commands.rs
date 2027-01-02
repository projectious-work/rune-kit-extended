//! The German texts of [`CommandMessages`].

use crate::view::messages::CommandMessages;

german_texts! {
    CommandMessages {
        title: "Befehle anderer Programme",
        reach: "Was Programme dürfen",
        off: "Aus",
        read: "Lesen",
        change: "Lesen und ändern",
        about_off: "Kein Programm kann sich verbinden.",
        about_read: "Programme auf diesem Gerät können lesen. Sie ändern nichts.",
        about_change: "Programme auf diesem Gerät können lesen und ändern. Bei manchen Befehlen werden Sie vorher gefragt.",
        wait: "Befehle, die auf Sie warten: {count}",
        read_next: "Nächsten lesen",
        offered: "Angebotene Befehle",
        none_offered: "Diese Anwendung bietet keine Befehle an",
        reads: "Liest",
        changes: "Ändert",
        asks: "Fragt Sie jedes Mal",
        open: "offen",
        shut: "gesperrt",
        facts: "{effect}, {state}",
        programs: "Verbundene Programme",
        program: "Programm",
        unnamed: "Programm ohne Namen",
        no_program: "Kein Programm ist verbunden",
        last: "Letzte Befehle",
        unknown: "Unbekannter Befehl",
        record: "{program}: {outcome}",
        running: "läuft",
        waiting: "wartet auf Sie",
        done: "erledigt",
        failed: "fehlgeschlagen",
        rejected: "abgelehnt",
        withdrawn: "zurückgenommen",
        refused: "nicht erlaubt",
        on_read: "Programme können lesen",
        on_change: "Programme können lesen und ändern",
        connected: "Verbunden: {programs}",
        show: "Zugriff zeigen",
    }
}
