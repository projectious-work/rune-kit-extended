use super::*;

type Checked = Result<(), Box<dyn std::error::Error>>;

/// All ways to go on for some half moves.
fn count(position: &ChessPosition, depth: u32) -> u64 {
    let moves = position.moves();
    if depth == 1 {
        return moves.len() as u64;
    }
    let next = moves.iter().filter_map(|mv| position.play(mv));
    next.map(|p| count(&p, depth - 1)).sum()
}

fn square(name: &str) -> Square {
    Square::named(name).unwrap_or_else(|| panic!("no square {name}"))
}

fn one(text: &str) -> Result<ChessGame, Box<dyn std::error::Error>> {
    let mut games = ChessGame::parse(text, &ChessLimits::default())?;
    assert_eq!(games.len(), 1);
    games.pop().ok_or_else(|| "no game".into())
}

#[test]
fn chd010_the_moves_agree_with_the_published_counts() -> Checked {
    // The usual test positions for move generators, with counts that many programs agree on.
    let cases = [
        (
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
            3,
            8_902,
        ),
        (
            "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
            2,
            2_039,
        ),
        ("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1", 4, 43_238),
        (
            "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1",
            3,
            9_467,
        ),
        (
            "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8",
            2,
            1_486,
        ),
    ];
    for (fen, depth, moves) in cases {
        assert_eq!(count(&ChessPosition::parse(fen)?, depth), moves, "{fen}");
    }
    Ok(())
}

#[test]
fn chd001_a_position_is_read_and_written() -> Checked {
    for fen in [
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        "rnbqkbnr/pppp1ppp/8/8/3Pp3/8/PPP2PPP/RNBQKBNR b KQkq d3 0 3",
        "8/8/8/3k4/8/8/8/R3K3 w Q - 12 40",
    ] {
        assert_eq!(ChessPosition::parse(fen)?.fen(), fen);
    }
    // Rights and passed squares that cannot be are left out.
    let odd = ChessPosition::parse("4k3/8/8/8/8/8/8/4K3 w KQkq e6 0 0")?;
    assert_eq!(odd.fen(), "4k3/8/8/8/8/8/8/4K3 w - - 0 1");
    let problem = ChessPosition::parse("8/8/8/8/8/8/8/QQ5n")?;
    assert_eq!(problem.count(ChessSide::White), 2);
    assert_eq!(problem.count(ChessSide::Black), 1);
    Ok(())
}

#[test]
fn chd002_a_broken_position_gives_its_place() {
    for (fen, column) in [
        ("", 1),
        ("8/8/8/8/8/8/8", 14),
        ("9/8/8/8/8/8/8/8", 1),
        ("8/8/8/8/8/8/8/7x", 16),
        ("ppppppppp/8/8/8/8/8/8/8", 9),
        ("8/8/8/8/8/8/8/8 x", 17),
        ("8/8/8/8/8/8/8/8 w - - 0 1 more", 27),
        ("8/8/8/8/8/8/8/8 w - - -1 1", 23),
    ] {
        let error = ChessPosition::parse(fen).err();
        let wanted = ChessError::new(ChessFault::Position, 1, column);
        assert_eq!(error, Some(wanted), "{fen:?}");
    }
    let long = ChessPosition::parse(&"8/".repeat(1_000)).err();
    assert_eq!(long.map(|e| e.fault), Some(ChessFault::Limit("fen")));
}

#[test]
fn chd011_moves_are_written_and_read() -> Checked {
    let cases = [
        // Two knights, two rooks on a file, three queens.
        ("4k3/8/8/8/8/2N3N1/8/4K3 w", "c3", "e4", "Nce4"),
        ("4k3/8/8/R7/8/8/8/R3K3 w", "a1", "a3", "R1a3"),
        ("7k/8/8/8/4Q2Q/8/8/K6Q w", "h4", "e1", "Qh4e1+"),
        ("4k3/8/8/8/3p4/4P3/8/4K3 w", "e3", "d4", "exd4"),
        ("4k3/8/8/8/8/8/8/4K2R w K", "e1", "g1", "O-O"),
        ("4k3/8/8/8/8/8/8/R3K3 w Q", "e1", "c1", "O-O-O"),
        ("4k3/R7/8/8/8/8/8/1R2K3 w", "b1", "b8", "Rb8#"),
        ("4k3/8/8/8/8/8/8/R3K3 w", "a1", "a8", "Ra8+"),
    ];
    for (fen, from, to, san) in cases {
        let position = ChessPosition::parse(fen)?;
        let mv = ChessMove::new(square(from), square(to));
        assert!(position.moves().contains(&mv), "{san}");
        assert_eq!(position.san(&mv), san);
        assert_eq!(position.read_san(san), Some(mv), "{san}");
    }
    let promotes = ChessPosition::parse("3r1k2/4P3/8/8/8/8/8/4K3 w - - 0 1")?;
    let mv = promotes.read_san("exd8Q").ok_or("no move")?;
    assert_eq!(mv.promotion, Some(ChessKind::Queen));
    assert_eq!(promotes.san(&mv), "exd8=Q+");
    assert_eq!(promotes.read_san("exd8"), None);
    let start = ChessPosition::start();
    for text in ["Nf3", "♘f3", "♞f3!", "Ng1f3", "Ng1-f3"] {
        let mv = start.read_san(text).ok_or(text)?;
        assert_eq!(start.san(&mv), "Nf3");
    }
    for text in [
        "",
        "f",
        "Nf6",
        "O-O",
        "e5",
        "Ke2",
        "é4",
        "♔",
        "NNNNNNNNNNNNNNNNNNNNNNNN",
    ] {
        assert_eq!(start.read_san(text), None, "{text}");
    }
    Ok(())
}

#[test]
fn chd010_the_end_of_a_game_is_known() -> Checked {
    let mate = one("1. f3 e5 2. g4 Qh4# 0-1")?;
    assert_eq!(mate.end(), Some(ChessEnd::Checkmate(ChessSide::Black)));
    let last = mate.last(Ply::START);
    assert_eq!(mate.position(last).check(), Some(square("e1")));
    let stuck = ChessPosition::parse("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1")?;
    assert_eq!(stuck.end(), Some(ChessEnd::Stalemate));
    assert_eq!(ChessPosition::empty().end(), None);
    Ok(())
}

const STUDY: &str = r#"[Event "Club \"A\" final"]
[White "Ada"]
[Black "Ben"]
[Round "?"]
[Result "1/2-1/2"]
[ECO "C50"]

{A quiet opening.} 1. e4! e5 2. Nf3 $14 {[%clk 0:05:00][%csl Ge5,Rf7][%cal Gf3e5] Attacks e5.}
(2. f4 {the gambit} 2... exf4 (2... d5 3. exd5) 3. Nf3) ({Or simply} 2. Bc4) 2... Nc6 ; to the end
3. Bc4 Bc5 1/2-1/2
"#;

#[test]
fn chd020_a_game_is_read_with_all_that_is_in_it() -> Checked {
    let game = one(STUDY)?;
    assert_eq!(game.tag("Event"), Some("Club \"A\" final"));
    assert_eq!(game.tag("Round"), None);
    assert_eq!(game.result(), ChessResult::Drawn);
    let line = game.main_line();
    let san: Vec<&str> = line.iter().map(|at| game.san(*at)).collect();
    assert_eq!(san, ["e4", "e5", "Nf3", "Nc6", "Bc4", "Bc5"]);
    assert_eq!(game.comment(Ply::START), "A quiet opening.");
    assert_eq!(game.signs(line[0]), [1]);
    assert_eq!(game.signs(line[2]), [14]);
    assert_eq!(game.comment(line[2]), "Attacks e5.");
    assert_eq!(
        game.marks(line[2]),
        [
            ChessMark::Square(square("e5"), ChessTint::Green),
            ChessMark::Square(square("f7"), ChessTint::Red),
            ChessMark::Arrow(square("f3"), square("e5"), ChessTint::Green),
        ]
    );
    let sides = &game.after(line[1])[1..];
    assert_eq!(sides.len(), 2);
    assert_eq!(game.lead(sides[1]), "Or simply");
    assert_eq!(game.comment(line[3]), "to the end");
    Ok(())
}

#[test]
fn chd021_a_written_game_reads_as_the_same() -> Checked {
    for text in [
        STUDY,
        "[SetUp \"1\"]\n[FEN \"4k3/8/8/8/8/8/4P3/4K3 b - - 0 7\"]\n\n7... Ke7 8. e4 (8. e3 Kd6) *",
        "*",
    ] {
        let game = one(text)?;
        let written = game.pgn();
        assert!(written.lines().all(|line| line.chars().count() <= 80));
        let again = one(&written)?;
        assert_eq!(again.pgn(), written);
        assert_eq!(again.lines(), game.lines());
        assert_eq!(again.position(Ply::START), game.position(Ply::START));
    }
    assert!(one(STUDY)?.pgn().contains("[%clk 0:05:00]"));
    Ok(())
}

#[test]
fn chd022_several_games_stand_in_one_text() -> Checked {
    let text = "[White \"A\"]\n\n1. e4 1-0\n\n[White \"B\"]\n\n1. d4\n\n[White \"C\"]\n\n*\n";
    let games = ChessGame::parse(text, &ChessLimits::default())?;
    let white: Vec<_> = games.iter().filter_map(|g| g.tag("White")).collect();
    assert_eq!(white, ["A", "B", "C"]);
    assert!(ChessGame::parse(" \n", &ChessLimits::default())?.is_empty());
    Ok(())
}

#[test]
fn chd022_a_comment_behind_a_result_makes_no_game() -> Checked {
    let read = |text: &str| ChessGame::parse(text, &ChessLimits::default());
    for text in ["1. e4 1-0 {end}", "1. e4 1-0 ; end", "1. e4 {end} 1-0"] {
        let games = read(text)?;
        assert_eq!(games.len(), 1, "{text}");
        assert_eq!(games[0].comment(Ply(1)), "end", "{text}");
    }
    let games = read("{top}\n[White \"A\"]\n\n1. e4 1-0\n{between}\n[White \"B\"]\n\n1. d4 *")?;
    assert_eq!(games.len(), 2);
    assert_eq!(games[0].comment(Ply::START), "top");
    assert_eq!(games[0].comment(Ply(1)), "between");
    assert_eq!(games[1].tag("White"), Some("B"));
    let games = read("[White \"A\"]\n\n{not played}\n\n[White \"B\"]\n\n{nor this}")?;
    assert_eq!(games.len(), 2);
    Ok(())
}

#[test]
fn chd021_a_side_line_that_repeats_a_move_leaves_the_main_line() -> Checked {
    for (text, main) in [
        ("1. e4 e5 (1... e5 2. Nf3) 2. Nc3 *", "e4 e5 Nc3"),
        ("1. e4 (1. e4 e5) 1... c5 *", "e4 c5"),
        ("1. e4 e5 (1... e5 2. Nf3) *", "e4 e5"),
    ] {
        let game = one(text)?;
        let moves: Vec<&str> = game.main_line().iter().map(|at| game.san(*at)).collect();
        assert_eq!(moves.join(" "), main);
        assert!(game.pgn().ends_with(&format!("{text}\n")), "{}", game.pgn());
    }
    Ok(())
}

#[test]
fn chd021_words_and_marks_before_a_side_line_are_kept() -> Checked {
    let text = "1. e4 e5 ({[%csl Gd4] Better is} 1... c5 2. Nf3) 2. Nc3 *";
    let mut game = one(text)?;
    let side = game.after(Ply(1))[1];
    assert_eq!(game.lead(side), "Better is");
    assert_eq!((game.marks(Ply(1)).len(), game.marks(side).len()), (0, 1));
    assert_eq!(one(&game.pgn())?.pgn(), game.pgn());
    let mut without = game.clone();
    game.promote(side);
    without.remove(Ply(2));
    for game in [game, without] {
        assert_eq!((game.lead(side), game.comment(Ply(1))), ("", "Better is"));
        assert!(game.pgn().contains("Better is"));
    }
    Ok(())
}

#[test]
fn chd023_a_broken_text_gives_its_place_and_nothing_of_itself() {
    let limits = ChessLimits {
        bytes: 200,
        games: 2,
        moves: 4,
        depth: 1,
    };
    let read = |text: &str| ChessGame::parse(text, &limits).err();
    let fault = |fault, line, column| Some(ChessError::new(fault, line, column));
    assert_eq!(read("1. e4\n1... Ke6"), fault(ChessFault::Move, 2, 6));
    assert_eq!(read("1. e4 {never"), fault(ChessFault::Comment, 1, 7));
    assert_eq!(read("[White Ada]"), fault(ChessFault::Tag, 1, 1));
    assert_eq!(read("[FEN \"8/8\"]"), fault(ChessFault::Position, 1, 7));
    for text in ["(1. e4)", "1. e4 )", "1. e4 ((1. d4))", "1. e4 (1. d4"] {
        assert_eq!(
            read(text).map(|e| e.fault),
            Some(ChessFault::Line),
            "{text}"
        );
    }
    for (text, limit) in [
        ("1. e4 (1. d4 d5 (1... e5)) *", "depth"),
        ("* * *", "games"),
        ("1. e4 e5 2. d4 d5 3. a3", "moves"),
        (" ".repeat(300).as_str(), "bytes"),
    ] {
        let found = read(text).map(|e| e.fault);
        assert_eq!(found, Some(ChessFault::Limit(limit)));
    }
    for text in [
        "]",
        "}",
        "$",
        "$999",
        "1. e4 ?!?!",
        "1. 😀",
        "[",
        "[%",
        "{[%",
        "\u{feff}",
    ] {
        // Nothing of this may stop the program or never end.
        let _ = read(text);
    }
}

#[test]
fn chd030_moves_are_played_removed_and_promoted() -> Checked {
    let mut game = ChessGame::default();
    let mv = |from, to| ChessMove::new(square(from), square(to));
    let first = game.play(Ply::START, mv("e2", "e4")).ok_or("e4")?;
    assert_eq!(game.play(Ply::START, mv("e2", "e4")), Some(first));
    assert_eq!(game.play(Ply::START, mv("e2", "e5")), None);
    let side = game.play(Ply::START, mv("d2", "d4")).ok_or("d4")?;
    let deep = game.play(side, mv("d7", "d5")).ok_or("d5")?;
    assert!(game.is_main(first) && !game.is_main(deep));
    game.promote(deep);
    assert_eq!(game.main_line(), [side, deep]);
    assert_eq!(game.remove(side), Some(Ply::START));
    assert_eq!(game.main_line(), [first]);
    assert!(!game.contains(deep) && !game.contains(side) && game.contains(first));
    assert_eq!(game.play(deep, mv("c2", "c4")), None);
    assert_eq!(game.remove(Ply::START), None);
    game.set_comment(first, "a } b [%csl Ga1]");
    assert_eq!(one(&game.pgn())?.comment(Ply(1)), "a ) b [ %csl Ga1]");
    Ok(())
}

#[test]
fn chd040_side_lines_stand_below_the_move_that_they_replace() -> Checked {
    let game = one(STUDY)?;
    let said = |line: &ChessLine| {
        let words = line.words.iter().map(|word| match word {
            ChessWord::Number(n, true) => format!("{n}…"),
            ChessWord::Number(n, false) => format!("{n}."),
            ChessWord::Move(at) => game.san(*at).to_owned(),
            ChessWord::Comment(at) => format!("{{{}}}", game.comment(*at)),
            ChessWord::Lead(at) => format!("{{{}}}", game.lead(*at)),
            ChessWord::Result(result) => result.text().to_owned(),
        });
        let words: Vec<String> = words.collect();
        format!("{} {}", line.depth, words.join(" "))
    };
    let lines: Vec<String> = game.lines().iter().map(said).collect();
    assert_eq!(
        lines,
        [
            "0 {A quiet opening.}",
            "0 1. e4 e5 2. Nf3 {Attacks e5.}",
            "1 2. f4 {the gambit} 2… exf4",
            "2 2… d5 3. exd5",
            "1 3. Nf3",
            "1 {Or simply} 2. Bc4",
            "0 2… Nc6 {to the end} 3. Bc4 Bc5 1/2-1/2",
        ]
    );
    Ok(())
}
