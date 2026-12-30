//! The pictures of this module for the catalogue of stories.

use rune::{El, row};
use rune_kit::Kit;

use super::{ChordDiagram, SongState, SongView, TabState, tab};
use crate::model::chords::{Chord, Fingering, Naming, Song, Tab, Tuning};
use crate::view::tokens::measures;

pub(in crate::view) fn story_diagrams(kit: &Kit) -> El {
    let tuning = Tuning::guitar();
    let names = ["C", "Am", "D7", "F", "B♭m7"].iter().enumerate();
    let pictures = names.filter_map(|(at, name)| {
        let chord = Chord::parse(name, Naming::English).ok()?;
        let fingering = Fingering::known(&chord, &tuning)?;
        let view = ChordDiagram::new(&fingering).chord(&chord).strings(&tuning);
        Some(view.build(format!("story-chord-{at}"), kit))
    });
    row()
        .flex_wrap()
        .gap(measures(kit).space.group)
        .children(pictures.collect::<Vec<_>>())
}

const RIFF: &str = "
  Am               G
e|--------5h8p5----|---3-----3--|
B|-----5--------8--|-----3-3----|
G|--5/7------7b9r7-|-0--0--0-:--|
D|--7~-------------|---------:--|
A|-----------------|--x--x------|
E|--5--------------|--3---------|";

pub(in crate::view) fn story_tab(kit: &Kit) -> El {
    match Tab::parse(RIFF) {
        Ok(riff) => {
            let mut state = TabState::new("story-tab", "Riff", riff);
            state.set_current(Some(1));
            tab::element(&state, kit)
        }
        Err(_) => rune::el(),
    }
}

const SONG: &str = "{title: Shenandoah}
{subtitle: Folk song}
{key: C}
{time: 4/4}
{start_of_verse}
Oh Shenandoah, I [F]long to [C]hear you
Away, you [F]rolling [C]river
{end_of_verse}
{start_of_chorus}
A[Am]way, I'm [F]bound a[C/G]way
Across the [G7]wide Mis[C]souri
{end_of_chorus}
{start_of_grid}
| F . C . | F . C . | C/G . G7 . | C . . . |
{end_of_grid}";

pub(in crate::view) fn story_song(kit: &Kit) -> El {
    match Song::parse(SONG, Naming::English) {
        Ok(song) => {
            let state = SongState::new("story-song", song);
            SongView::new(|s: &SongState| s, |s| s).element(&state, kit, false)
        }
        Err(_) => rune::el(),
    }
}
