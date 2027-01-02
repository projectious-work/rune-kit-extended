//! Texts of the scene views.

use rune_kit::{Kit, KitExt};

/// Makes [`SceneMessages`] with a default in English and a constructor in German.
macro_rules! messages {
    ($($(#[$doc:meta])* $name:ident: $english:literal, $german:literal;)*) => {
        /// The texts of the scene views, in English by default. Words in braces are filled in.
        #[derive(Clone, Debug, PartialEq, Eq)]
        #[non_exhaustive]
        pub struct SceneMessages {
            $($(#[$doc])* pub $name: String,)*
        }

        impl Default for SceneMessages {
            fn default() -> SceneMessages {
                SceneMessages { $($name: $english.to_owned(),)* }
            }
        }

        impl SceneMessages {
            /// The texts in German.
            pub fn german() -> SceneMessages {
                SceneMessages { $($name: $german.to_owned(),)* }
            }
        }
    };
}

messages! {
    /// The toolbar.
    tools: "Tools of the scene", "Werkzeuge der Szene";
    /// Closer.
    zoom_in: "Zoom in", "Vergrößern";
    /// Farther away.
    zoom_out: "Zoom out", "Verkleinern";
    /// Shows everything.
    fit: "Show all", "Alles zeigen";
    /// The button for the list.
    objects: "Objects", "Objekte";
    /// The name of the list.
    list: "Objects of the scene", "Objekte der Szene";
    /// The button for the list of a chart.
    values: "Values", "Werte";
    /// The name of the list of a chart.
    values_list: "Values of the chart", "Werte des Diagramms";
    /// The colors of a chart.
    legend: "Legend", "Legende";
    /// What the choice of the view is called.
    look_from: "Look from", "Blick von";
    /// From the front.
    front: "Front", "Vorne";
    /// From the right.
    right: "Right", "Rechts";
    /// From above.
    top: "Top", "Oben";
    /// From a corner above.
    corner: "Corner", "Schräg";
    /// What dragging does.
    dragging: "Dragging", "Ziehen";
    /// Dragging turns the scene.
    turn: "Turn", "Drehen";
    /// Dragging moves the look.
    pan: "Pan", "Schwenken";
    /// The tool that flies through the scene.
    fly: "Fly", "Fliegen";
    /// How to fly.
    fly_how: "Drag, or press Alt with an arrow key, to look around; W, A, S, D go, E and Q rise and sink", "Ziehen oder Alt mit einer Pfeiltaste zum Umsehen; W, A, S, D gehen, E und Q steigen und sinken";
    /// The tool that moves the selected object.
    move_tool: "Move", "Verschieben";
    /// The tool that measures.
    measure: "Measure", "Messen";
    /// The tool that cuts the scene open.
    section: "Section", "Schnitt";
    /// The place of the section plane.
    section_place: "Place of the section", "Lage des Schnitts";
    /// The axis of the section plane.
    section_axis: "Axis of the section", "Achse des Schnitts";
    /// Cuts away the other side.
    section_turn: "Other side", "Andere Seite";
    /// Before the first place of a measurement.
    measure_first: "Press the first place, or choose an object and press Enter", "Ersten Punkt anklicken oder ein Objekt wählen und Enter drücken";
    /// Before the second place.
    measure_second: "Press the second place, or choose an object and press Enter", "Zweiten Punkt anklicken oder ein Objekt wählen und Enter drücken";
    /// The result of a measurement.
    measured: "Distance {distance}; x {x}, y {y}, z {z}", "Abstand {distance}; x {x}, y {y}, z {z}";
    /// Before an object is chosen that can be moved.
    move_first: "Choose an object that can be moved", "Ein bewegliches Objekt wählen";
    /// How to move with the keyboard.
    move_how: "Drag an arrow, or press Alt with an arrow key", "Einen Pfeil ziehen oder Alt mit einer Pfeiltaste drücken";
    /// Nothing is selected any more.
    nothing: "Nothing selected", "Nichts ausgewählt";
    /// What is selected.
    selected: "{name} selected", "{name} ausgewählt";
    /// The number of selected objects.
    selected_count: "{count} objects selected", "{count} Objekte ausgewählt";
    /// The scene has no objects.
    empty: "The scene has no objects", "Die Szene hat keine Objekte";
    /// The GPU is on its way.
    preparing: "Preparing the graphics", "Grafik wird vorbereitet";
    /// The scene needs a GPU.
    no_gpu: "This scene needs a graphics processor", "Diese Szene braucht einen Grafikprozessor";
    /// What to do without a GPU.
    no_gpu_detail: "Rune draws without one here. The list shows all objects.", "Rune zeichnet hier ohne ihn. Die Liste zeigt alle Objekte.";
    /// The host did not register the painter.
    no_painter: "The scene cannot be drawn", "Die Szene kann nicht gezeichnet werden";
    /// What to do then.
    no_painter_detail: "The app did not install the painter of the scenes.", "Die Anwendung hat den Zeichner der Szenen nicht eingerichtet.";
}

impl KitExt for SceneMessages {
    fn derive(_: &Kit) -> SceneMessages {
        SceneMessages::default()
    }
}

/// Fills the words in braces.
pub(super) fn fill(text: &str, values: &[(&str, &str)]) -> String {
    let put =
        |text: String, (name, value): &(&str, &str)| text.replace(&format!("{{{name}}}"), value);
    values.iter().fold(text.to_owned(), put)
}
