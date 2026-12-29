// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! "Copy as MusicXML": which bars a selection means, that they stand on
//! their own, and that a paste is a code block with nothing to add.

use oxiguitar_model::{Bar, Beat, Dynamic, NotePlace, Ratio, Score, ScoreInfo, TempoChange, wire};
use oxiguitar_musicxml_plugin::{Bars, COPY, Hidden, Imported, MusicXml, read_score, write};
use oxiguitar_plugin::{Host, Level, LogEntry, Plugin, Position, Selection};

fn song() -> Score {
    read_score(include_bytes!("../fixtures/oxiguitar-test.musicxml"))
        .unwrap()
        .score
}

fn bars(tracks: (usize, usize), bars: (usize, usize)) -> Bars {
    Bars {
        tracks: tracks.0..=tracks.1,
        bars: bars.0..=bars.1,
    }
}

/// The XML inside a copied block.
fn xml(score: &Score, bars: &Bars) -> String {
    let copied = bars.block(score).unwrap();
    assert!(copied.losses.is_empty(), "{:#?}", copied.losses);
    let inside = copied.text.strip_prefix("```musicxml\n").unwrap();
    inside.strip_suffix("\n```\n").unwrap().to_owned()
}

fn copy(score: &Score, bars: &Bars) -> Imported {
    read_score(xml(score, bars).as_bytes()).unwrap()
}

fn beats_of(bar: &mut Bar) -> impl Iterator<Item = &mut Beat> {
    bar.voices.iter_mut().flat_map(|v| &mut v.beats)
}

fn beats(score: &Score, bar: usize) -> &[Beat] {
    &score.tracks[0].staves[0].bars[bar].voices[0].beats
}

#[test]
fn a_selection_is_whole_bars() {
    let caret = Selection::Caret {
        track: 1,
        staff: 0,
        voice: 0,
        bar: 3,
        beat: 2,
        string: 0,
    };
    assert_eq!(Bars::of(&caret), bars((1, 1), (3, 3)));
    let beats = Selection::Beats {
        track: 0,
        staff: 0,
        voice: 0,
        from: Position { bar: 1, beat: 3 },
        to: Position { bar: 2, beat: 0 },
    };
    assert_eq!(Bars::of(&beats), bars((0, 0), (1, 2)));
    let whole = Selection::Bars {
        first_track: 0,
        last_track: 2,
        first_bar: 2,
        last_bar: 4,
    };
    assert_eq!(Bars::of(&whole), bars((0, 2), (2, 4)));
}

/// Every stretch of the song, from every bar to every later one: the same
/// music as in the song, whatever reaches into it from outside.
#[test]
fn copied_bars_are_the_song_s() {
    let song = song();
    let last = song.master_bars.len() - 1;
    for (from, to) in (0..=last).flat_map(|a| (a..=last).map(move |b| (a, b))) {
        let copy = copy(&song, &bars((0, 2), (from, to))).score;
        assert_eq!(copy.info, ScoreInfo::default(), "nothing of the file's");
        assert_eq!(copy.master_bars, song.master_bars[from..=to]);
        assert_eq!(copy.initial_tempo, song.initial_tempo);
        for (a, b) in copy.tracks.iter().zip(&song.tracks) {
            assert_eq!(a.name, b.name);
            assert_eq!(a.instrument, b.instrument);
            for (a, b) in a.staves.iter().zip(&b.staves) {
                assert_eq!((&a.tuning, a.capo), (&b.tuning, b.capo));
                let mut there: Vec<Bar> = b.bars[from..=to].to_vec();
                if from == 1 && !b.tuning.is_empty() && a.show_tablature {
                    // Tied to the bar before.
                    there[0].voices[0].beats[1].notes[0].tie = false;
                }
                let mut here = a.bars.clone();
                for beat in there.iter_mut().chain(&mut here).flat_map(beats_of) {
                    // Which of its own chords it is, and how loud a mark that
                    // isn't on these bars makes it, may differ.
                    beat.chord = beat.chord.map(|_| 0);
                    for note in &mut beat.notes {
                        note.dynamic = Dynamic::default();
                    }
                }
                assert_eq!(here, there, "bars {from} to {to}");
            }
        }
    }
}

#[test]
fn one_track_of_several() {
    let song = song();
    let copy = copy(&song, &bars((2, 2), (1, 1))).score;
    assert_eq!(copy.tracks.len(), 1);
    assert_eq!(copy.tracks[0].name, "Drumset");
    assert_eq!(
        copy.master_bars,
        song.master_bars[1..=1],
        "repeats and tempos belong to every track"
    );
}

/// What the song doesn't show on these bars is there, and hidden.
#[test]
fn a_copy_hides_what_its_bars_do_not_show() {
    let mut song = song();
    song.master_bars[2].tempo_changes.push(TempoChange {
        position: Ratio::ZERO,
        bpm: 140.0,
        label: "Faster".to_owned(),
        linear: false,
    });
    let hidden = |bar| {
        let copy = copy(&song, &bars((0, 0), (bar, bar)));
        assert!(copy.hidden.bar_numbers);
        (copy.score.initial_tempo, copy.hidden.tempo)
    };
    assert_eq!(hidden(0), (96.0, false), "the song shows it here");
    assert_eq!(hidden(1), (96.0, true));
    assert_eq!(hidden(2), (140.0, false), "and where it changes");
    assert_eq!(hidden(3), (140.0, true));
    // A chord keeps its name, and leaves its shape in the song's header.
    let chord = &copy(&song, &bars((0, 0), (0, 0))).score.tracks[0].chords[0];
    assert_eq!((chord.name.as_str(), chord.frets.len()), ("Dm", 0));
    // A song that is saved hides nothing.
    let saved = write(&wire::to_wire(&song), false).unwrap().data;
    assert_eq!(read_score(&saved).unwrap().hidden, Hidden::default());
}

#[test]
fn a_tie_to_a_note_left_behind_is_struck() {
    let mut song = song();
    let place = beats(&song, 0).last().unwrap().notes[0].place;
    let first = &mut song.tracks[0].staves[0].bars[2].voices[0].beats[0].notes[0];
    (first.place, first.tie) = (place, true);
    let last = &mut song.tracks[0].staves[0].bars[1].voices[0].beats;
    let last = last.iter_mut().rev().find(|b| !b.notes.is_empty()).unwrap();
    last.notes[0].place = place;
    let tie = |from, bar| {
        let copy = copy(&song, &bars((0, 0), (from, 2))).score;
        beats(&copy, bar)[0].notes[0].tie
    };
    assert!(tie(1, 1), "the note it goes on from is there");
    assert!(!tie(2, 0));
    // And a note doesn't reach for one that is not copied.
    let xml = xml(&song, &bars((0, 0), (1, 1)));
    let (starts, stops) = (r#"<tie type="start""#, r#"<tie type="stop""#);
    assert_eq!(xml.matches(starts).count(), xml.matches(stops).count());
}

#[test]
fn only_the_words_of_those_bars() {
    let song = song();
    let words = |bar| {
        let copy = copy(&song, &bars((0, 0), (bar, bar))).score;
        let lyrics = &copy.tracks[0].lyrics;
        lyrics.iter().map(|l| l.text.clone()).collect::<Vec<_>>()
    };
    assert_eq!(words(0), ["Gui-tar song"]);
    assert_eq!(words(3), [""; 0]);
}

/// A bar line that ends a song is the song's, and an ending that goes on is
/// closed where the copy stops.
#[test]
fn bar_lines_are_where_the_song_has_them() {
    let mut song = song();
    song.master_bars[1].alternate_endings = 1;
    let line = "<bar-style>light-heavy</bar-style>";
    assert!(!xml(&song, &bars((0, 0), (0, 1))).contains(line));
    assert!(xml(&song, &bars((0, 0), (3, 3))).contains(line));
    let ending = xml(&song, &bars((0, 0), (1, 1)));
    assert!(ending.contains(r#"type="start""#) && ending.contains(r#"type="discontinue""#));
}

/// Pasted as it is, it is one whole code block: nothing in it ends the block
/// early, and what stands after it in the note stays out.
#[test]
fn a_copy_is_one_code_block() {
    let mut song = song();
    song.tracks[0].name = "Lead ``` rhythm".to_owned();
    song.tracks[0].staves[0].bars[0].voices[0].beats[0].text = "```".to_owned();
    let bars = bars((0, 0), (0, 0));
    let text = bars.block(&song).unwrap().text;
    assert!(text.starts_with("```musicxml\n<?xml "), "{text}");
    assert!(text.ends_with("</score-partwise>\n```\n"), "{text}");
    assert_eq!(text.matches("```").count(), 2);
    let copy = copy(&song, &bars).score;
    assert_eq!(copy.tracks[0].name, song.tracks[0].name);
    assert_eq!(beats(&copy, 0)[0].text, "```");
}

#[test]
fn bars_past_the_end_are_left_out() {
    let song = song();
    let part = copy(&song, &bars((1, 99), (3, usize::MAX))).score;
    assert_eq!((part.tracks.len(), part.master_bars.len()), (2, 1));
    let nothing = bars((50, 60), (70, 80)).block(&song).unwrap();
    assert!(nothing.text.starts_with("```musicxml\n"));
}

#[test]
fn strings_and_frets_are_kept() {
    let place = |s: &Score| s.tracks[0].staves[0].bars[0].voices[0].beats[2].notes[1].place;
    let copy = copy(&song(), &bars((0, 0), (0, 0))).score;
    assert_eq!(place(&copy), NotePlace::Fretted { string: 4, fret: 3 });
}

/// What a file by any program asks not to be shown.
#[test]
fn a_file_says_what_to_hide() {
    let hidden = |start: &str| {
        let xml = format!(
            r#"<score-partwise version="4.0">
  <part-list><score-part id="P1"><part-name>Guitar</part-name></score-part></part-list>
  <part id="P1"><measure number="1">{start}
    <note><rest/><duration>4</duration><type>whole</type></note>
  </measure></part>
</score-partwise>"#
        );
        let read = read_score(xml.as_bytes()).unwrap();
        (
            read.score.initial_tempo,
            read.hidden.tempo,
            read.hidden.bar_numbers,
        )
    };
    let sound = r#"<sound tempo="90"/>"#;
    let mark = "<direction><direction-type><metronome><beat-unit>quarter</beat-unit><per-minute>90</per-minute></metronome></direction-type></direction>";
    let words = r#"<direction><direction-type><words>Slow</words></direction-type><sound tempo="90"/></direction>"#;
    assert_eq!(hidden(""), (120.0, true, false), "no tempo to show");
    assert_eq!(hidden(sound), (90.0, true, false));
    assert_eq!(hidden(mark), (90.0, false, false));
    assert_eq!(hidden(words), (90.0, false, false));
    // Some programs write both, to be played and to be shown.
    assert_eq!(hidden(&format!("{sound}{mark}")), (90.0, false, false));
    let numbering = |n| format!("<print><measure-numbering>{n}</measure-numbering></print>");
    assert_eq!(hidden(&numbering("none")), (120.0, true, true));
    assert_eq!(hidden(&numbering("system")), (120.0, true, false));
}

#[test]
fn the_footer_says_what_was_copied() {
    assert_eq!(bars((0, 0), (2, 2)).report(&[]), "Copied bar 3.");
    let entry = |level, message: &str| LogEntry {
        level,
        message: message.to_owned(),
        place: String::new(),
        count: 1,
    };
    let losses = [
        entry(Level::Warning, "palm mutes are left out"),
        entry(Level::Info, "something is written another way"),
    ];
    assert_eq!(
        bars((0, 0), (2, 4)).report(&losses),
        "Copied bars 3 to 5. Not everything fits: palm mutes are left out."
    );
}

#[test]
fn the_plugin_has_the_tool() {
    let plugin = MusicXml::start(Host::detached()).unwrap();
    assert!(plugin.tool(COPY).is_some());
    assert!(plugin.tool("paste").is_none());
}
