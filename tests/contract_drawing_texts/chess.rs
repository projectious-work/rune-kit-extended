//! `chess-diagrams@v1`: positions, rules and games.

use rune_kit_extended::model::chess::{
    ChessEnd, ChessFault, ChessGame, ChessKind, ChessLimits, ChessMark, ChessMove, ChessPosition,
    ChessResult, ChessSide, ChessTint, ChessWord, Ply, Square,
};

const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

pub fn at(name: &str) -> Square {
    Square::named(name).unwrap()
}

pub fn position(fen: &str) -> ChessPosition {
    ChessPosition::parse(fen).unwrap_or_else(|e| panic!("{e:?} in {fen}"))
}

pub fn games(text: &str) -> Vec<ChessGame> {
    ChessGame::parse(text, &ChessLimits::default())
        .unwrap_or_else(|e| panic!("{e:?} in {}", &text[..text.len().min(300)]))
}

pub fn game(text: &str) -> ChessGame {
    let mut all = games(text);
    assert_eq!(all.len(), 1);
    all.remove(0)
}

fn sans(game: &ChessGame, line: &[Ply]) -> Vec<String> {
    line.iter()
        .filter(|at| **at != Ply::START)
        .map(|at| game.san(*at).to_owned())
        .collect()
}

pub fn main_sans(game: &ChessGame) -> Vec<String> {
    sans(game, &game.main_line())
}

// --- Positions ---

/// `CHD-001`: a position is read and written in the form of FEN.
#[test]
fn chd001_positions_are_read_and_written() {
    assert_eq!(ChessPosition::start().fen(), START);
    assert_eq!(position(START), ChessPosition::start());
    for fen in [
        "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
        "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 b - - 3 41",
        "rnbqkbnr/ppp1p1pp/8/3pPp2/8/8/PPPP1PPP/RNBQKBNR w KQkq f6 0 3",
        "r3k2r/8/8/8/8/8/8/R3K2R b Kq - 12 30",
    ] {
        assert_eq!(position(fen).fen(), fen);
    }
    let read = position("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 b - - 3 41");
    assert_eq!(
        (read.turn(), read.number(), read.count(ChessSide::White)),
        (ChessSide::Black, 41, 5)
    );
    let rook = read.piece(at("h5")).unwrap();
    assert_eq!((rook.side, rook.kind), (ChessSide::Black, ChessKind::Rook));
    assert_eq!((read.piece(at("a1")), read.pieces().count()), (None, 10));
    // The board alone is enough, and a diagram needs no kings.
    let alone = position("8/8/8/3q4/8/2N5/8/8");
    assert_eq!(
        (alone.pieces().count(), alone.turn()),
        (2, ChessSide::White)
    );
    assert_eq!(ChessPosition::empty().pieces().count(), 0);
}

/// `CHD-002`: other text is refused with its place and kind, and nothing of the text.
#[test]
fn chd002_other_text_is_refused() {
    for (fen, column) in [
        ("", None),
        ("rnbqkbnr/ppppXppp/8/8/8/8/8/8 w - - 0 1", Some(14)),
        ("rnbqkbnr/pppppppp/9/8/8/8/8/8 w - - 0 1", Some(19)),
        ("rnbqkbnr/ppppppppp/8/8/8/8/8/8 w - - 0 1", Some(18)),
        ("rnbqkbnr/pppp/8/8/8/8/8/8 w - - 0 1", None),
        ("8/8/8/8/8/8/8 w - - 0 1", None),
        ("8/8/8/8/8/8/8/8 Xavier - - 0 1", Some(17)),
        ("8/8/8/8/8/8/8/8 w Xavier - 0 1", None),
        ("8/8/8/8/8/8/8/8 w - Xavier 0 1", None),
        ("8/8/8/8/8/8/8/8 w - - Xavier 1", None),
    ] {
        let error = ChessPosition::parse(fen).expect_err(fen);
        assert_eq!(
            (error.fault, error.line),
            (ChessFault::Position, 1),
            "{fen}"
        );
        if let Some(column) = column {
            // At the sign itself or at the row that it makes too long.
            assert!(
                error.column.abs_diff(column) <= 1,
                "{fen}: {}, not {column}",
                error.column
            );
        }
        assert!(!format!("{error} {error:?}").contains("Xavier"));
    }
    assert_eq!(
        position("4k3/8/8/8/8/8/8/4K3 w KQkq - 0 1").fen(),
        "4k3/8/8/8/8/8/8/4K3 w - - 0 1"
    );
    assert_eq!(
        position("4k2r/8/8/8/8/8/8/R3K3 w KQkq - 0 1").fen(),
        "4k2r/8/8/8/8/8/8/R3K3 w Qk - 0 1"
    );
}

// --- Rules ---

fn count(position: &ChessPosition, depth: usize) -> usize {
    let moves = position.moves();
    if depth == 1 {
        return moves.len();
    }
    moves
        .iter()
        .map(|mv| count(&position.play(mv).unwrap(), depth - 1))
        .sum()
}

/// `CHD-010`, quality (correctness): six positions have as many ways to go on as published.
#[test]
fn chd010_six_positions_have_the_published_counts() {
    // The "Perft Results" of the Chess Programming Wiki.
    for (fen, counts) in [
        (START, &[20, 400, 8_902][..]),
        (
            "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
            &[48, 2_039],
        ),
        (
            "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
            &[14, 191, 2_812, 43_238],
        ),
        (
            "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1",
            &[6, 264, 9_467],
        ),
        (
            "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8",
            &[44, 1_486],
        ),
        (
            "r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10",
            &[46, 2_079],
        ),
    ] {
        for (depth, want) in counts.iter().enumerate() {
            assert_eq!(
                count(&position(fen), depth + 1),
                *want,
                "{} deep from {fen}",
                depth + 1
            );
        }
    }
}

/// `CHD-010`: castling, taking in passing, what a pawn becomes, mate and stalemate.
#[test]
fn chd010_the_special_moves_and_ends() {
    let castle = position("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1");
    let after = castle.play(&ChessMove::new(at("e1"), at("g1"))).unwrap();
    assert_eq!(after.fen(), "r3k2r/8/8/8/8/8/8/R4RK1 b kq - 1 1");
    // A rook on f8 watches f1, over which the king would go.
    let watched = position("4kr2/8/8/8/8/8/8/R3K2R w KQ - 0 1");
    assert!(watched.play(&ChessMove::new(at("e1"), at("g1"))).is_none());
    assert!(watched.play(&ChessMove::new(at("e1"), at("c1"))).is_some());

    let passing = position("rnbqkbnr/ppp1p1pp/8/3pPp2/8/8/PPPP1PPP/RNBQKBNR w KQkq f6 0 3");
    let take = ChessMove::new(at("e5"), at("f6"));
    assert!(passing.captures(&take) && passing.play(&take).unwrap().piece(at("f5")).is_none());
    assert!(
        passing.play(&ChessMove::new(at("e5"), at("d6"))).is_none(),
        "only right after the double step"
    );

    let last = position("7k/P7/8/8/8/8/8/K7 w - - 0 1");
    let becomes: Vec<_> = last
        .moves_from(at("a7"))
        .iter()
        .map(|mv| mv.promotion)
        .collect();
    assert_eq!(becomes.len(), 4);
    assert!(
        ChessKind::PROMOTIONS
            .iter()
            .all(|kind| becomes.contains(&Some(*kind)))
    );

    let mate = position("rnb1kbnr/pppp1ppp/8/4p3/6Pq/5P2/PPPPP2P/RNBQKBNR w KQkq - 1 3");
    assert_eq!(
        (mate.end(), mate.check(), mate.moves().len()),
        (
            Some(ChessEnd::Checkmate(ChessSide::Black)),
            Some(at("e1")),
            0
        )
    );
    let stale = position("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1");
    assert_eq!(
        (stale.end(), stale.check()),
        (Some(ChessEnd::Stalemate), None)
    );
    assert_eq!(ChessPosition::start().end(), None);
    assert!(
        ChessPosition::start().attacks(ChessSide::White, at("f3"))
            && !ChessPosition::start().attacks(ChessSide::White, at("e5"))
    );
}

/// `CHD-011`: moves have the shortest name that tells them apart, and longer ones are read too.
#[test]
fn chd011_moves_have_the_shortest_name() {
    for (fen, from, to, becomes, san, longer) in [
        (
            START,
            "g1",
            "f3",
            None,
            "Nf3",
            vec!["Ng1f3", "Ngf3", "N1f3"],
        ),
        (START, "e2", "e4", None, "e4", vec![]),
        (
            "4k3/8/8/8/8/5N2/8/1N2K3 w - - 0 1",
            "b1",
            "d2",
            None,
            "Nbd2",
            vec!["Nb1d2"],
        ),
        (
            "4k3/8/8/R7/8/8/8/R3K3 w - - 0 1",
            "a1",
            "a3",
            None,
            "R1a3",
            vec!["Ra1a3"],
        ),
        // Three queens: neither the file nor the rank alone is enough.
        (
            "1k6/8/8/8/4Q2Q/8/8/K6Q w - - 0 1",
            "h4",
            "e1",
            None,
            "Qh4e1",
            vec![],
        ),
        // The other knight is bound to its king.
        (
            "4k3/4r3/8/8/4N3/8/8/1N2K3 w - - 0 1",
            "b1",
            "c3",
            None,
            "Nc3",
            vec!["Nb1c3"],
        ),
        (
            "4k3/8/8/8/8/8/8/4K2R w K - 0 1",
            "e1",
            "g1",
            None,
            "O-O",
            vec![],
        ),
        (
            "r3k3/8/8/8/8/8/8/4K3 b q - 0 1",
            "e8",
            "c8",
            None,
            "O-O-O",
            vec![],
        ),
        (
            "7k/P7/8/8/8/8/8/K7 w - - 0 1",
            "a7",
            "a8",
            Some(ChessKind::Queen),
            "a8=Q+",
            vec!["a7a8=Q+", "a8=Q"],
        ),
        (
            "7k/P7/8/8/8/8/8/K7 w - - 0 1",
            "a7",
            "a8",
            Some(ChessKind::Knight),
            "a8=N",
            vec![],
        ),
        (
            "rnbqkbnr/ppp1p1pp/8/3pPp2/8/8/PPPP1PPP/RNBQKBNR w KQkq f6 0 3",
            "e5",
            "f6",
            None,
            "exf6",
            vec!["e5xf6"],
        ),
        (
            "rnbqkbnr/pppp1ppp/8/4p3/6P1/5P2/PPPPP2P/RNBQKBNR b KQkq - 0 2",
            "d8",
            "h4",
            None,
            "Qh4#",
            vec!["Qd8h4#", "Qh4"],
        ),
    ] {
        let here = position(fen);
        let mv = ChessMove {
            promotion: becomes,
            ..ChessMove::new(at(from), at(to))
        };
        assert_eq!(here.san(&mv), san);
        for name in longer.into_iter().chain([san]) {
            assert_eq!(here.read_san(name), Some(mv), "{name} in {fen}");
        }
    }
}

/// `CHD-011`: a name that means no move, or more than one, is not read.
#[test]
fn chd011_an_open_name_is_not_read() {
    let start = ChessPosition::start();
    assert!(
        ["Nf4", "e5", "O-O", "", "xx"]
            .iter()
            .all(|name| start.read_san(name).is_none())
    );
    let two = position("4k3/8/8/8/8/5N2/8/1N2K3 w - - 0 1");
    assert_eq!(two.read_san("Nd2"), None, "two knights can go there");
}

// --- Games ---

pub const SAMPLE: &str = "[Event \"Sample\"]\n[White \"Ann \\\"A\\\"\"]\n[Result \"1-0\"]\n\n\
    {Before it begins} 1. e4 $1 {A good start [%csl Ge4,Rd5][%cal Gg1f3] [%clk 0:10:00]} e5 (1... c5 2. Nf3 (2. c3 d5) 2... d6) \
    (1... e6) 2. Nf3! ; to the end of the line\n2... Nc6 3. Bb5 a6?! 1-0\n";

/// `CHD-020`, CJ1: tags, comments, signs, side lines, results and marks are read.
#[test]
fn chd020_a_game_is_read_with_all_it_holds() {
    let read = game(SAMPLE);
    assert_eq!(
        (read.tag("Event"), read.tag("White"), read.tag("Black")),
        (Some("Sample"), Some("Ann \"A\""), None)
    );
    assert_eq!(read.result(), ChessResult::Won(ChessSide::White));
    assert_eq!(main_sans(&read), ["e4", "e5", "Nf3", "Nc6", "Bb5", "a6"]);
    let line: Vec<Ply> = read
        .main_line()
        .into_iter()
        .filter(|p| *p != Ply::START)
        .collect();
    assert!(
        read.comment(line[0]).contains("A good start")
            && read.comment(line[2]).contains("to the end of the line")
    );
    assert!(!read.comment(line[0]).contains("%csl"));
    assert!(
        read.comment(Ply::START).contains("Before it begins")
            || read.lead(line[0]).contains("Before it begins")
    );
    let marks = read.marks(line[0]);
    for mark in [
        ChessMark::Square(at("e4"), ChessTint::Green),
        ChessMark::Square(at("d5"), ChessTint::Red),
        ChessMark::Arrow(at("g1"), at("f3"), ChessTint::Green),
    ] {
        assert!(marks.contains(&mark), "{mark:?} in {marks:?}");
    }
    // `!` is $1 and `?!` is $6.
    assert_eq!(
        (
            read.signs(line[0]),
            read.signs(line[2]),
            read.signs(line[5])
        ),
        (&[1_u8][..], &[1_u8][..], &[6_u8][..])
    );
    let ways: Vec<&str> = read.after(line[0]).iter().map(|p| read.san(*p)).collect();
    assert_eq!(ways, ["e5", "c5", "e6"]);
    let sicilian = read.after(line[0])[1];
    assert_eq!(sans(&read, &[read.last(sicilian)]), ["d6"]);
    assert!(!read.is_main(sicilian) && read.is_main(line[3]));
    assert!(
        read.pgn().contains("[%clk 0:10:00]"),
        "other commands are kept"
    );
    for (text, result) in [
        ("1. e4 1/2-1/2", ChessResult::Drawn),
        ("1. e4 0-1", ChessResult::Won(ChessSide::Black)),
        ("1. e4 *", ChessResult::Open),
    ] {
        assert_eq!(game(text).result(), result);
    }
    let set = game("[FEN \"7k/P7/8/8/8/8/8/K7 w - - 0 1\"]\n[SetUp \"1\"]\n\n1. a8=Q+ *");
    assert_eq!(main_sans(&set), ["a8=Q+"]);
}

/// The move, its depth, its comment and the words before it, its signs and its marks.
type Held = (String, usize, String, String, Vec<u8>, Vec<ChessMark>);

/// All that a game holds, for a comparison.
fn whole(game: &ChessGame) -> Vec<Held> {
    fn walk(game: &ChessGame, at: Ply, deep: usize, all: &mut Vec<Held>) {
        let text = |t: &str| t.split_whitespace().collect::<Vec<_>>().join(" ");
        let san = if at == Ply::START {
            String::new()
        } else {
            game.san(at).to_owned()
        };
        all.push((
            san,
            deep,
            text(game.comment(at)),
            text(game.lead(at)),
            game.signs(at).to_vec(),
            game.marks(at).to_vec(),
        ));
        for next in game.after(at) {
            walk(game, *next, deep + 1, all);
        }
    }
    let mut all = Vec::new();
    walk(game, Ply::START, 0, &mut all);
    all
}

/// `CHD-021`, CJ4.2: a game that is written is read as the same game, in lines of up to 80 signs.
#[test]
fn chd021_a_written_game_is_the_same_game() {
    let long = "word ".repeat(60);
    for text in [
        SAMPLE.to_owned(),
        format!(
            "1. e4 {{{long}}} e5 2. Nf3 Nc6 3. Bb5 a6 4. Ba4 Nf6 5. O-O Be7 6. Re1 b5 7. Bb3 d6 8. c3 O-O 9. h3 Nb8 10. d4 Nbd7 *"
        ),
        // A side line that begins with the move beside which it stands.
        "1. e4 (1. e4 c5) 1... e5 2. Nf3 *".to_owned(),
        "{one} 1. d4 {two} (1. c4 $2 $14 {three}) 1... d5 $10 1/2-1/2".to_owned(),
    ] {
        let read = game(&text);
        let written = read.pgn();
        let again = game(&written);
        assert_eq!(whole(&read), whole(&again), "{written}");
        assert_eq!((read.tags(), read.result()), (again.tags(), again.result()));
        for line in written.lines() {
            assert!(line.chars().count() <= 80, "{line}");
        }
    }
    let twice = game("1. e4 (1. e4 c5) 1... e5 2. Nf3 *");
    assert_eq!(
        twice.after(Ply::START).len(),
        2,
        "a side line stays a side line"
    );
    let word = "x".repeat(120);
    let mut read = game("1. e4 *");
    read.set_comment(read.main_line().pop().unwrap(), &word);
    assert!(read.pgn().contains(&word));
}

/// `CHD-022`: one text holds several games, and comments between them belong to the right one.
#[test]
fn chd022_a_text_holds_several_games() {
    let all = games(
        "[Event \"One\"]\n\n1. e4 e5 1-0 {behind the first}\n\n{above the second}\n[Event \"Two\"]\n\n1. d4 d5 0-1\n\n1. c4 *\n",
    );
    assert_eq!(all.len(), 3);
    assert_eq!(
        (
            all[0].tag("Event"),
            all[1].tag("Event"),
            all[2].tag("Event")
        ),
        (Some("One"), Some("Two"), None)
    );
    let (one, two) = (all[0].pgn(), all[1].pgn());
    assert!(
        one.contains("behind the first") && !one.contains("above the second"),
        "{one}"
    );
    assert!(
        two.contains("above the second") && !two.contains("behind the first"),
        "{two}"
    );
    assert_eq!(main_sans(&all[2]), ["c4"]);
}

/// `CHD-023`: the first fault is named with its line, its column and its kind, and nothing of the text.
#[test]
fn chd023_a_broken_game_is_refused() {
    let refused = |text: &str| {
        let error = ChessGame::parse(text, &ChessLimits::default()).expect_err(text);
        assert!(!format!("{error} {error:?}").contains("Zorro"), "{error:?}");
        error
    };
    for (text, fault, line, column) in [
        ("1. e4 e5\n2. Ke3 Nc6 *", ChessFault::Move, 2, 4),
        ("1. e4 Zorro *", ChessFault::Move, 1, 7),
        ("[Event \"Zorro]\n\n1. e4 *", ChessFault::Tag, 1, 0),
        ("1. e4 {Zorro and no end", ChessFault::Comment, 1, 7),
        ("1. e4 (1. d4 d5", ChessFault::Line, 1, 0),
        ("1. e4 e5) 2. Nf3 *", ChessFault::Line, 1, 9),
        ("[FEN \"Zorro\"]\n\n1. e4 *", ChessFault::Position, 1, 0),
    ] {
        let error = refused(text);
        assert_eq!((error.fault, error.line), (fault, line), "{text}");
        assert!(
            column == 0 || error.column.abs_diff(column) <= 1,
            "{text}: {}, not {column}",
            error.column
        );
    }
}

/// `CHD-023`, `[limits]`: each limit is reached, one more is refused, and deep side lines do not stop the reader.
#[test]
fn chd023_there_is_a_most_of_everything() {
    let limits = ChessLimits::default();
    assert_eq!(
        (limits.bytes, limits.games, limits.moves, limits.depth),
        (4_194_304, 1_000, 50_000, 32)
    );
    let small = ChessLimits {
        bytes: 60,
        games: 2,
        moves: 4,
        depth: 2,
    };
    let is_limit = |text: &str| {
        matches!(
            ChessGame::parse(text, &small).map_err(|e| e.fault),
            Err(ChessFault::Limit(_))
        )
    };
    let is_good = |text: &str| ChessGame::parse(text, &small).is_ok();
    assert!(is_good("1. e4 * 1. e4 *") && is_limit("1. e4 * 1. e4 * 1. e4 *"));
    assert!(is_good("1. e4 e5 2. Nf3 Nc6 *") && is_limit("1. e4 e5 2. Nf3 Nc6 3. Bb5 *"));
    let padded = |bytes: usize| format!("1. e4 *{}", " ".repeat(bytes - 7));
    assert!(is_good(&padded(60)) && is_limit(&padded(61)));
    let deep =
        |levels: usize| format!("1. e4 {}{} *", "(1. d4 ".repeat(levels), ")".repeat(levels));
    let read = |text: &str| ChessGame::parse(text, &limits);
    // Whether the game itself is the first level is open.
    assert!(read(&deep(31)).is_ok(), "{:?}", read(&deep(31)).err());
    assert!(matches!(
        read(&deep(33)).map_err(|e| e.fault),
        Err(ChessFault::Limit(_))
    ));
    let wide = ChessLimits {
        depth: usize::MAX,
        ..limits
    };
    let _ = ChessGame::parse(&"(".repeat(200_000), &wide);
    let _ = ChessGame::parse(&deep(20_000), &wide);
    for text in [
        "[",
        "]",
        "{",
        "}",
        "(",
        ")",
        "$",
        "$999",
        "%",
        ";",
        "1.",
        "1. e4 $300 *",
        "\u{0}",
        "[a \"b\"",
        "1. e4 {[%csl",
        "é",
    ] {
        let _ = read(text);
    }
}

// --- Playing ---

/// `CHD-030`, CJ4.1: another move at a place becomes a side line, which can become the game and can be removed.
#[test]
fn chd030_side_lines_are_added_raised_and_removed() {
    let mut read = game("1. e4 e5 2. Nf3 Nc6 *");
    let line: Vec<Ply> = read
        .main_line()
        .into_iter()
        .filter(|p| *p != Ply::START)
        .collect();
    let version = read.version();
    assert_eq!(
        read.play(line[0], ChessMove::new(at("e7"), at("e5"))),
        Some(line[1]),
        "the same move is there"
    );
    assert_eq!(read.version(), version);
    let other = read
        .play(line[0], ChessMove::new(at("c7"), at("c5")))
        .unwrap();
    assert!(read.version() != version && !read.is_main(other));
    assert_eq!(read.after(line[0]), [line[1], other]);
    assert_eq!(
        read.play(other, ChessMove::new(at("e4"), at("e6"))),
        None,
        "no rule allows it"
    );
    let further = read
        .play(other, ChessMove::new(at("g1"), at("f3")))
        .unwrap();
    read.promote(further);
    assert!(read.is_main(other) && !read.is_main(line[1]));
    assert_eq!(main_sans(&read), ["e4", "c5", "Nf3"]);
    assert_eq!(read.before(other), Some(line[0]));
    assert!(read.remove(other).is_some());
    assert!(!read.contains(other) && !read.contains(further) && read.contains(line[3]));
    assert_eq!(main_sans(&read), ["e4", "e5", "Nf3", "Nc6"]);
    assert_eq!(Ply::named(&line[2].name()), Some(line[2]));
}

/// `CHD-040`: side lines stand below the move that they replace, one level further in.
#[test]
fn chd040_lines_of_a_game_have_their_depth() {
    let read = game(SAMPLE);
    let lines = read.lines();
    let text = |depth: usize| -> Vec<String> {
        let words = lines
            .iter()
            .filter(|line| line.depth == depth)
            .flat_map(|line| &line.words);
        words
            .filter_map(|word| match word {
                ChessWord::Move(at) => Some(read.san(*at).to_owned()),
                _ => None,
            })
            .collect()
    };
    assert_eq!(text(0), ["e4", "e5", "Nf3", "Nc6", "Bb5", "a6"]);
    assert_eq!(text(1), ["c5", "Nf3", "d6", "e6"]);
    assert_eq!(text(2), ["c3", "d5"]);
    // The side lines to 1... e5 come behind it and before 2. Nf3.
    let moves: Vec<(usize, &str)> = lines
        .iter()
        .flat_map(|line| {
            line.words.iter().filter_map(|word| match word {
                ChessWord::Move(at) => Some((line.depth, read.san(*at))),
                _ => None,
            })
        })
        .collect();
    assert_eq!(&moves[..3], [(0, "e4"), (0, "e5"), (1, "c5")]);
    let numbers = lines
        .iter()
        .flat_map(|l| &l.words)
        .filter(|w| matches!(w, ChessWord::Number(..)))
        .count();
    assert!(numbers >= 6, "each line begins with a number");
    assert!(
        lines
            .iter()
            .flat_map(|l| &l.words)
            .any(|w| *w == ChessWord::Result(ChessResult::Won(ChessSide::White)))
    );
}
