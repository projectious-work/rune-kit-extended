//! The German texts of [`SwimlaneMessages`].

use crate::view::messages::SwimlaneMessages;

german_texts! {
    SwimlaneMessages {
        summary: "Bahnen: {lanes}",
        lane_up: "Eine Bahn nach oben",
        lane_down: "Eine Bahn nach unten",
        place: "{title}: {column} in {lane}, Position {at} von {count}",
        cell: "{column} in {lane}",
        closed: "Nimmt keine Karten",
        is_closed: "Nicht verschoben, {title}: {column} nimmt keine Karten",
    }
}
