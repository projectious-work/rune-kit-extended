//! `text-copying@v3`, tables, charts and notations: `TXC-005`, `TXC-006`, `TXC-008`, `TXC-012` to `TXC-016`, `TXC-018`, RJ4,
//! RJ6. What is the same in each view is tested in the gallery (`contract_documents_gallery`).

use rune_kit_extended::rune_kit::Kit;

use crate::common::light;

struct Host<T> {
    state: T,
    kit: Kit,
}

fn host<T>(state: T) -> Host<T> {
    Host {
        state,
        kit: light(),
    }
}

#[cfg(feature = "data-grid")]
mod tables {
    use rune_kit_extended::model::base::{Id, JointRows};
    use rune_kit_extended::model::grid::{CellValue, ColumnSpec};
    use rune_kit_extended::rune::{Cx, El, Runtime};
    use rune_kit_extended::view::grid::{DataGrid, DataGridState};

    use super::{Host, host};
    use crate::common::{
        copied, copy_across, copy_text, drawing, page, press_at, rest, root, window,
    };

    type Rows = JointRows<CellValue>;
    type State = (DataGridState, Rows);

    const LONG: &str = "Constantinople, which has another name today, and a long one in this list";

    fn view(s: &Host<State>, _: &mut Cx<Host<State>>) -> El {
        let grid = DataGrid::new(
            "Cities",
            |s: &Host<State>| &s.state.0,
            |s: &mut Host<State>| &mut s.state.0,
            |s: &Host<State>| &s.state.1,
        );
        root(page(vec![rest(grid.build(s, &s.kit))]), Vec::new())
    }

    fn open() -> Runtime<Host<State>> {
        let mut rows = Rows::default();
        for (id, city, country, number) in [
            ("a", "Rome", "Italy", 41),
            ("b", "Oslo", "Norway", 52),
            ("c", LONG, "Empire", 63),
        ] {
            let cells = [
                (Id::new("city"), CellValue::Text(city.into())),
                (Id::new("country"), CellValue::Text(country.into())),
                (Id::new("number"), CellValue::Integer(number)),
            ];
            rows.push(Id::new(id), cells).unwrap();
        }
        let column = |id: &str, title: &str| ColumnSpec::new(Id::new(id), title, 120.0);
        let columns = vec![
            column("city", "City"),
            column("country", "Country"),
            column("number", "Number"),
        ];
        window(host((DataGridState::new("grid", columns), rows)), view)
    }

    /// `TXC-014`, RJ6.1: a drag over four cells gives two rows of two, with a tab and a line break.
    #[test]
    fn txc014_cells_come_with_tabs_and_lines() {
        let mut rt = open();
        let copy = copy_across(&mut rt, "Rome", "Norway");
        assert_eq!(copy, "Rome\tItaly\nOslo\tNorway");
    }

    /// `TXC-014`: one row, with a number in the last column.
    #[test]
    fn txc014_cells_of_one_row() {
        let mut rt = open();
        assert_eq!(copy_across(&mut rt, "Oslo", "52"), "Oslo\tNorway\t52");
    }

    /// `TXC-013`, RJ6.2: a press on the words of a row still selects the row.
    #[test]
    fn txc013_a_press_on_a_cell_selects_the_row() {
        let mut rt = open();
        let _ = copy_across(&mut rt, "Rome", "Norway");
        let place = drawing(&rt, "Oslo")[0];
        press_at(&mut rt, place);
        assert_eq!(rt.state.state.0.selection(), [Id::new("b")]);
        assert!(!copied(&mut rt).contains("Rome"), "the old words are gone");
    }

    /// `TXC-005`, `TXC-012`: a cell that is too narrow gives its whole text.
    #[test]
    fn txc005_a_narrow_cell_is_copied_whole() {
        assert_eq!(copy_text(&mut open(), "Constantinople"), LONG);
    }
}

#[cfg(feature = "charts-core")]
mod charts {
    use rune_kit_extended::model::base::Id;
    use rune_kit_extended::model::chart::{AxisKind, AxisSpec, ChartSpec, Mark, Series};
    use rune_kit_extended::model::plot::{Sample, Samples};
    use rune_kit_extended::rune::{Cx, El, Runtime};
    use rune_kit_extended::view::charts::{ChartNote, ChartState, ChartView, NoteMode};

    use super::{Host, host};
    use crate::common::{copy_text, page, rest, shows, window};
    use crate::support;

    fn open() -> Runtime<Host<ChartState>> {
        fn view(s: &Host<ChartState>, _: &mut Cx<Host<ChartState>>) -> El {
            let chart = ChartView::new(
                |s: &Host<ChartState>| &s.state,
                |s: &mut Host<ChartState>| &mut s.state,
            );
            let chart = chart.notes(NoteMode::Read).tooltip(true).build(s, &s.kit);
            page(vec![rest(chart)])
        }
        let samples: Samples = [(10.0, 150.0), (20.0, 317.0), (30.0, 150.0)]
            .into_iter()
            .map(|(x, y)| Sample { x, y: Some(y) })
            .collect();
        let linear = |title: &str| AxisSpec::new(title, AxisKind::Linear);
        let spec = ChartSpec::new("Growth of trees", linear("Age in years"), linear("Height"))
            .series(Series::new(Id::new("oak"), "Old oak", Mark::Line, samples));
        let mut state = ChartState::new("chart", spec).unwrap();
        let note = ChartNote::new(Id::new("n"), Id::new("oak"), 20.0, "Here it rained");
        state.set_notes(vec![note]).unwrap();
        window(host(state), view)
    }

    /// `TXC-012`, RJ4.2: the title of a chart, the label at its axis and the text of a note.
    #[test]
    fn txc012_labels_of_a_chart_are_copied() {
        for words in ["Growth of trees", "Age in years", "Here it rained"] {
            let copy = copy_text(&mut open(), words);
            assert!(copy.contains(words), "{words}: {copy}");
        }
    }

    /// `TXC-013`: the number of the note stands over the chart; a pointer on it still tells the value below it.
    #[test]
    fn txc013_a_text_over_a_chart_does_not_keep_the_pointer() {
        let mut rt = open();
        assert!(!shows(&rt, "317"), "the value shows only under the pointer");
        let all = rt.elements();
        // No place and no value of this chart is 1, so this is the sign of the note, inside the plot and above the list.
        let signs = all
            .iter()
            .filter(|e| e.text.as_deref() == Some("1") && e.visible[2] > 0.0);
        let sign = signs.min_by(|a, b| a.visible[1].total_cmp(&b.visible[1]));
        let [left, top, width, height] = sign.expect("the sign has its number").visible;
        rt.pointer_move(left + width / 2.0, top + height / 2.0);
        support::settle(&mut rt);
        assert!(shows(&rt, "317"), "the chart tells its value");
    }
}

#[cfg(feature = "drawings")]
mod drawings {
    use rune_kit_extended::model::drawing::{Automaton, State, Transition};
    use rune_kit_extended::rune::{Cx, El, Runtime};
    use rune_kit_extended::view::graph::{DrawingState, DrawingView};

    use super::{Host, host};
    use crate::common::{
        WIDE, copy_text, drawing, page, picture, press_at, rest, root, select_text, window,
    };
    use crate::support;

    fn open() -> Runtime<Host<DrawingState>> {
        fn view(s: &Host<DrawingState>, _: &mut Cx<Host<DrawingState>>) -> El {
            let drawing = DrawingView::new(
                "Machine",
                |s: &Host<DrawingState>| &s.state,
                |s: &mut Host<DrawingState>| &mut s.state,
            );
            root(page(vec![rest(drawing.build(s, &s.kit))]), Vec::new())
        }
        let states = vec![
            State::new("idle", "Waiting").start(),
            State::new("run", "Running"),
        ];
        let machine = Automaton::new(states, &[Transition::new("idle", "run", "begin")]).unwrap();
        window(host(DrawingState::new("machine", machine)), view)
    }

    /// `TXC-012`, RJ4.2: the name of a state and the word at an arrow.
    #[test]
    fn txc012_words_of_a_drawing_are_copied() {
        for words in ["Running", "begin"] {
            assert_eq!(copy_text(&mut open(), words), words);
        }
    }

    /// `TXC-013`: a press on the name still selects the part.
    #[test]
    fn txc013_a_press_on_a_name_selects_the_part() {
        let mut rt = open();
        let place = drawing(&rt, "Running")[0];
        press_at(&mut rt, place);
        let chosen = rt.state.state.selected().map(ToString::to_string);
        assert_eq!(chosen.as_deref(), Some("run"));
    }

    /// `TXC-006`: what is selected in a drawing stands on a color that is nearer to the ground than to the letters.
    #[test]
    fn txc006_words_of_a_drawing_stand_on_a_pale_ground() {
        let mut rt = open();
        // The part is selected first, so that only the mark of the words differs between the pictures.
        let [left, top, width, height] = drawing(&rt, "Running")[0];
        press_at(&mut rt, [left, top, width, height]);
        rt.pointer_move(WIDE.0 - 2.0, WIDE.1 - 2.0);
        support::settle(&mut rt);
        let before = picture(&mut rt, WIDE);
        select_text(&mut rt, "Running");
        rt.pointer_move(WIDE.0 - 2.0, WIDE.1 - 2.0);
        support::settle(&mut rt);
        let after = picture(&mut rt, WIDE);
        let light = |picture: &[u8], x: usize, y: usize| {
            let at = (y * (WIDE.0 as usize * 2) + x) * 4;
            picture[at..at + 3]
                .iter()
                .map(|c| i32::from(*c))
                .sum::<i32>()
        };
        let (from, to) = ((left * 2.0) as usize, ((left + width) * 2.0) as usize);
        let y = ((top + height / 2.0) * 2.0) as usize;
        let ground = (from..to).map(|x| light(&before, x, y)).max().unwrap_or(0);
        let letters = (from..to).map(|x| light(&before, x, y)).min().unwrap_or(0);
        let marked = (from..to).map(|x| light(&after, x, y)).max().unwrap_or(0);
        assert!(marked < ground, "the ground changed: {marked} of {ground}");
        assert!(ground - marked < marked - letters, "the shade is pale");
    }
}

#[cfg(feature = "biology")]
mod biology {
    use rune_kit_extended::model::biology::Alignment;
    use rune_kit_extended::rune::{Cx, El, Runtime};
    use rune_kit_extended::view::biology::{AlignmentState, NotationView};

    use super::{Host, host};
    use crate::common::{copied, drag, page, rest, root, window};

    /// `TXC-015`: the letters of a sequence come as they are written, with its gap and with nothing between them.
    #[test]
    fn txc015_letters_come_without_anything_between() {
        fn view(s: &Host<AlignmentState>, _: &mut Cx<Host<AlignmentState>>) -> El {
            let alignment = NotationView::new(
                "Alignment",
                |s: &Host<AlignmentState>| &s.state,
                |s: &mut Host<AlignmentState>| &mut s.state,
            );
            root(page(vec![rest(alignment.build(s, &s.kit))]), Vec::new())
        }
        let text = ">one\nMKVLW-HRDE\n>two\nMKVLWFHRDE\n";
        let alignment = Alignment::parse(text).unwrap_or_else(|_| panic!("FASTA"));
        let state = AlignmentState::new("seq", alignment)
            .with_consensus(false)
            .with_logo(false);
        let mut rt: Runtime<Host<AlignmentState>> = window(host(state), view);
        let all = rt.elements();
        // The row of the first sequence: one text, or one for each letter or group of letters.
        let letters = all.iter().filter(|e| {
            let text = e.text.as_deref().unwrap_or_default().trim();
            !text.is_empty()
                && text.chars().all(|c| "MKVLW-HRDEF".contains(c))
                && e.visible[2] > 0.0
        });
        let mut places: Vec<[f32; 4]> = letters.map(|e| e.visible).collect();
        let first = places
            .iter()
            .map(|place| place[1])
            .min_by(f32::total_cmp)
            .expect("the letters are texts");
        places.retain(|place| (place[1] - first).abs() < 2.0);
        let left = places.iter().map(|p| p[0]).min_by(f32::total_cmp).unwrap();
        let right = places
            .iter()
            .map(|p| p[0] + p[2])
            .max_by(f32::total_cmp)
            .unwrap();
        let middle = first + places[0][3] / 2.0;
        drag(&mut rt, (left + 0.5, middle), (right - 0.5, middle));
        assert_eq!(copied(&mut rt), "MKVLW-HRDE");
    }
}

#[cfg(feature = "chess")]
mod chess {
    use rune_kit_extended::model::chess::{ChessGame, ChessLimits};
    use rune_kit_extended::rune::{Cx, El, Runtime};
    use rune_kit_extended::view::chess::{ChessMoves, ChessState};

    use super::{Host, host};
    use crate::common::{copy_across, copy_text, page, rest, window};

    type State = (ChessState, bool);

    fn open(letters: bool) -> Runtime<Host<State>> {
        fn view(s: &Host<State>, _: &mut Cx<Host<State>>) -> El {
            let moves = ChessMoves::new(
                |s: &Host<State>| &s.state.0,
                |s: &mut Host<State>| &mut s.state.0,
            );
            page(vec![rest(moves.letters(s.state.1).build(s, &s.kit))])
        }
        let games = ChessGame::parse("1. e4 e5 2. Nf3 Nc6 3. Bb5 a6 *", &ChessLimits::default());
        let mut games = games.unwrap_or_else(|_| panic!("a game of six moves"));
        window(
            host((ChessState::new("moves", games.remove(0)), letters)),
            view,
        )
    }

    /// `TXC-016`: the letters of PGN, whether figures or letters are drawn.
    #[test]
    fn txc016_moves_come_with_the_letters_of_pgn() {
        for letters in [false, true] {
            let mut rt = open(letters);
            let one = copy_text(&mut rt, "f3");
            assert!(one.contains("Nf3"), "{one}");
            assert!(one.is_ascii(), "no drawn figure: {one}");
            let some = copy_across(&mut rt, "f3", "b5");
            let words: Vec<&str> = some.split_whitespace().collect();
            for san in ["Nf3", "Nc6", "Bb5"] {
                assert!(words.contains(&san), "{san} in {some}");
            }
        }
    }
}

#[cfg(feature = "chords")]
mod chords {
    use rune_kit_extended::model::chords::{Naming, Song};
    use rune_kit_extended::rune::{Cx, El, Runtime};
    use rune_kit_extended::view::chords::{SongState, SongView};

    use super::{Host, host};
    use crate::common::{copy_all, page, rest, window};

    /// `TXC-018`: the lines of a song with the chords in brackets where they begin, also within a word.
    #[test]
    fn txc018_a_song_comes_with_its_chords() {
        fn view(s: &Host<SongState>, _: &mut Cx<Host<SongState>>) -> El {
            let song = SongView::new(
                |s: &Host<SongState>| &s.state,
                |s: &mut Host<SongState>| &mut s.state,
            );
            page(vec![rest(song.build(s, &s.kit))])
        }
        let (one, two) = ("[G]Some words of a [D7]song", "and won[C]derful ones");
        let text = format!("{{title: The song}}\n{one}\n{two}\n");
        let song = Song::parse(&text, Naming::English).unwrap_or_else(|_| panic!("a song"));
        let mut rt: Runtime<Host<SongState>> = window(host(SongState::new("song", song)), view);
        let copy = copy_all(&mut rt, "Some");
        let lines: Vec<&str> = copy.lines().map(str::trim).collect();
        let place = |line: &str| lines.iter().position(|l| *l == line);
        let (first, second) = (place(one), place(two));
        assert!(first.is_some() && first < second, "{copy}");
    }
}

#[cfg(feature = "chemistry")]
mod chemistry {
    use rune_kit_extended::model::chemistry::Equation;
    use rune_kit_extended::rune::{Cx, El, Runtime};
    use rune_kit_extended::view::chemistry::{ChemicalDrawing, ChemicalNotation};

    use super::{Host, host};
    use crate::common::{copy_all, page, rest, window};

    /// `TXC-018`: a whole chemical formula comes as its plain text.
    #[test]
    fn txc018_a_chemical_formula_comes_as_text() {
        fn view(s: &Host<Equation>, _: &mut Cx<Host<Equation>>) -> El {
            page(vec![rest(
                ChemicalNotation::new(s.state.clone()).build(&s.kit),
            )])
        }
        let equation = Equation::parse("2H2 + O2 -> 2H2O").unwrap_or_else(|_| panic!("it is one"));
        let plain = ChemicalDrawing::from(equation.clone()).text();
        let mut rt: Runtime<Host<Equation>> = window(host(equation), view);
        assert_eq!(Some(copy_all(&mut rt, "O")), plain);
    }
}
