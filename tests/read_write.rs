// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! Reading the repository's own MusicXML file, writing it back, and
//! reading damaged files.

use oxiguitar_model::{
    BeatKind, Clef, Direction, Dynamic, GraceKind, Hairpin, NotePlace, Pitch, Score, Slide,
    StrokeDirection, Tuplet, wire,
};
use oxiguitar_musicxml_plugin::{read, write};

fn fixture() -> Vec<u8> {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/oxiguitar-test.musicxml");
    std::fs::read(path).unwrap()
}

fn score(data: &[u8]) -> Score {
    wire::from_wire(read(data).unwrap().score).unwrap()
}

#[test]
fn reads_the_header_parts_and_bars() {
    let read = read(&fixture()).unwrap();
    assert!(read.log.is_empty(), "{:#?}", read.log);
    let s = wire::from_wire(read.score).unwrap();
    assert_eq!(s.info.title, "OxiGuitar Test Song");
    assert_eq!(s.info.subtitle, "For the MusicXML reader");
    assert_eq!(s.info.music, "The OxiGuitar contributors");
    assert_eq!(s.info.words, "Nobody in particular");
    assert_eq!(s.info.notices, vec!["Arranger: A. Ranger"]);
    assert_eq!(s.info.copyright, "CC0");
    assert_eq!(s.initial_tempo, 96.0);
    assert_eq!(s.master_bars.len(), 4);
    let m = &s.master_bars;
    assert_eq!(
        (
            m[0].time_signature.numerator,
            m[0].time_signature.denominator
        ),
        (3, 4)
    );
    assert_eq!(m[0].key_signature.fifths, -1);
    assert_eq!(m[0].marker.as_ref().unwrap().letter, "A");
    assert!(m[0].double_bar);
    assert!(m[1].repeat_start);
    assert_eq!(m[2].repeat_end, Some(2));
    assert_eq!((m[2].alternate_endings, m[3].alternate_endings), (1, 2));
    assert_eq!(m[0].fermatas.len(), 1);
    assert_eq!(s.tracks.len(), 3);
    let names: Vec<&str> = s.tracks.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(names, ["Guitar", "Flute", "Drumset"]);
    // Bars add up everywhere.
    for t in &s.tracks {
        for st in &t.staves {
            for (b, (bar, master)) in st.bars.iter().zip(&s.master_bars).enumerate() {
                let len = bar.voices[0].length().unwrap();
                assert!(
                    len == master.expected_length().unwrap(),
                    "{} bar {}",
                    t.name,
                    b + 1
                );
            }
        }
    }
}

#[test]
fn tracks_borrow_no_chord_diagrams_and_have_no_chord_voice() {
    // MusicXML has neither: each track says "none", never "the first track".
    let s = score(&fixture());
    assert!(s.tracks.len() > 1);
    for t in &s.tracks {
        assert_eq!(t.chords_from, usize::MAX, "{}", t.name);
        assert_eq!(t.chords_voice_index, usize::MAX, "{}", t.name);
    }
}

#[test]
fn a_guitar_takes_its_strings_and_frets_from_its_tablature() {
    let s = score(&fixture());
    let g = &s.tracks[0];
    assert_eq!(g.instrument.midi_program, 24, "nylon, as the file says");
    assert_eq!(g.staves.len(), 1, "notation and tablature are one staff");
    let st = &g.staves[0];
    assert!(st.show_standard && st.show_tablature);
    let drop_d: Vec<Pitch> = [64, 59, 55, 50, 45, 38].map(Pitch).to_vec();
    assert_eq!(st.tuning, drop_d);
    assert_eq!(st.transposition, 0, "the 8vb clef carries the octave");
    assert_eq!(st.bars[0].clef, Clef::Treble8vb);
    let beats = &st.bars[0].voices[0].beats;
    // D3, written D4 an octave up: string 4, open.
    assert_eq!(
        beats[0].notes[0].place,
        NotePlace::Fretted { string: 4, fret: 0 }
    );
    assert_eq!(beats[0].duration.dots, 1);
    assert!(beats[0].slur, "slurred to the E");
    assert!(!beats[1].slur);
    assert!(beats[1].notes[0].effects.hammer_pull);
    assert_eq!(beats[0].effects.dynamic, Some(Dynamic::MP));
    let chord: Vec<NotePlace> = beats[2].notes.iter().map(|n| n.place).collect();
    assert_eq!(
        chord,
        [
            NotePlace::Fretted { string: 5, fret: 0 },
            NotePlace::Fretted { string: 4, fret: 3 }
        ]
    );
    assert_eq!(g.chords[0].name, "Dm");
    assert_eq!(
        g.chords[0].frets,
        vec![Some(1), Some(3), Some(2), Some(0), None, None]
    );
    assert_eq!(beats[0].chord, Some(0));
    assert_eq!(g.lyrics[0].text, "Gui-tar song");
    // Bar 2: a grace note, a triplet with a tie into it, a sharp kept as
    // written, and a second voice after a forward.
    let b2 = &st.bars[1];
    assert_eq!(b2.voices.len(), 2);
    let v1 = &b2.voices[0].beats;
    assert_eq!(v1[0].grace, Some(GraceKind::BeforeBeat));
    assert_eq!(v1[1].duration.tuplets, vec![Tuplet::TRIPLET]);
    assert!(v1[1].notes[0].tie);
    assert_eq!(v1[4].kind, BeatKind::Rest);
    let v2 = &b2.voices[1].beats;
    assert_eq!(v2[0].kind, BeatKind::Empty, "the forward");
    assert_eq!(v2[1].notes[0].place, NotePlace::Pitched(Pitch(38)));
    assert_eq!(
        st.bars[2].voices[0].beats[0].hairpin,
        Some(Hairpin::Crescendo)
    );
    assert_eq!(st.bars[3].voices[0].beats[0].text, "let ring");
}

#[test]
fn other_parts_get_a_guitars_strings_drums_none() {
    let s = score(&fixture());
    let flute = &s.tracks[1];
    assert_eq!(flute.instrument.midi_program, 73);
    let st = &flute.staves[0];
    assert_eq!(st.tuning.len(), 6, "fingered as it opens");
    assert!(st.show_standard && !st.show_tablature, "Mateus, 8 Nov 2026");
    let drums = &s.tracks[2];
    assert!(drums.instrument.percussion);
    assert!(drums.staves[0].tuning.is_empty());
    let keys: Vec<NotePlace> = drums.staves[0].bars[0].voices[0]
        .beats
        .iter()
        .map(|b| b.notes[0].place)
        .collect();
    assert_eq!(keys, [36, 38, 36].map(|k| NotePlace::Pitched(Pitch(k))));
    assert_eq!(drums.staves[0].bars[0].clef, Clef::Neutral);
}

#[test]
fn writes_what_it_reads() {
    let first = read(&fixture()).unwrap().score;
    for compressed in [false, true] {
        let written = write(&first, compressed).unwrap();
        assert!(written.losses.is_empty(), "{:#?}", written.losses);
        assert_eq!(written.data.starts_with(b"PK\x03\x04"), compressed);
        let again = read(&written.data).unwrap();
        assert!(again.log.is_empty(), "{:#?}", again.log);
        assert_eq!(
            wire::from_wire(again.score).unwrap(),
            wire::from_wire(first.clone()).unwrap(),
            "compressed {compressed}"
        );
    }
}

/// The tenth MIDI channel is the drums': a file of many tracks has none but
/// drums on it.
#[test]
fn a_tenth_track_is_not_drums() {
    let mut s = score(&fixture());
    s.tracks.truncate(1);
    s.tracks = vec![s.tracks[0].clone(); 32];
    let back = score(&write(&wire::to_wire(&s), false).unwrap().data);
    assert!(back.tracks.iter().all(|t| !t.instrument.percussion));
    assert_eq!(back.tracks, s.tracks);
}

#[test]
fn texts_with_markup_characters_survive() {
    let mut s = score(&fixture());
    s.info.title = "Tom & Jerry <live> \"at last\"".into();
    s.info.album = "An album".into();
    s.tracks[0].name = "Gtr <1> & co".into();
    s.tracks[0].staves[0].bars[0].voices[0].beats[0].text = "a < b".into();
    let written = write(&wire::to_wire(&s), false).unwrap();
    let back = score(&written.data);
    assert_eq!(back.info.title, s.info.title);
    assert_eq!(back.info.album, "An album");
    assert_eq!(back.tracks[0].name, s.tracks[0].name);
    assert_eq!(
        back.tracks[0].staves[0].bars[0].voices[0].beats[0].text,
        "a < b"
    );
}

#[test]
fn names_what_it_cant_write() {
    let mut s = score(&fixture());
    let beat = &mut s.tracks[0].staves[0].bars[0].voices[0].beats[0];
    beat.notes[0].effects.palm_mute = true;
    beat.effects.stroke = Some(oxiguitar_model::Stroke {
        direction: StrokeDirection::Down,
        speed: oxiguitar_model::NoteValue::Sixteenth,
    });
    let written = write(&wire::to_wire(&s), false).unwrap();
    let messages: Vec<&str> = written.losses.iter().map(|l| l.message.as_str()).collect();
    assert!(
        messages.contains(&"palm mutes are left out"),
        "{messages:?}"
    );
    assert!(
        messages.iter().any(|m| m.starts_with("strums")),
        "{messages:?}"
    );
    assert_eq!(written.losses[0].place, "bar 1, track 1");
}

/// A slide in from nowhere or out to nowhere isn't one to the next note, which
/// may be bars away.
#[test]
fn only_slides_to_the_next_note_are_written() {
    let slides = |slides: &[Slide]| {
        let mut s = score(&fixture());
        let beat = &mut s.tracks[0].staves[0].bars[0].voices[0].beats[0];
        beat.notes[0].effects.slides = slides.to_vec();
        let written = write(&wire::to_wire(&s), false).unwrap();
        let back = score(&written.data);
        let beat = &back.tracks[0].staves[0].bars[0].voices[0].beats[0];
        (beat.notes[0].effects.slides.clone(), written.losses.len())
    };
    assert_eq!(slides(&[Slide::Shift]), (vec![Slide::Shift], 0));
    assert_eq!(slides(&[Slide::InFromBelow]), (vec![], 1));
    assert_eq!(slides(&[Slide::OutDown]), (vec![], 1));
    let both = slides(&[Slide::InFromBelow, Slide::Shift]);
    assert_eq!(both, (vec![Slide::Shift], 1));
}

#[test]
fn writes_an_empty_score_and_reads_it_back() {
    let empty = oxiguitar_plugin::score::Score::default();
    let written = write(&empty, false).unwrap();
    let back = score(&written.data);
    assert!(back.tracks.is_empty());
}

/// One bar of one part: its instrument's name, its attributes after the
/// divisions, and its notes, a quarter each, by step and octave.
fn staff_of(name: &str, attributes: &str, notes: &[(char, u8)]) -> Score {
    let notes: String = notes
        .iter()
        .map(|(step, octave)| {
            format!(
                "<note><pitch><step>{step}</step><octave>{octave}</octave></pitch>\
                 <duration>1</duration><type>quarter</type></note>"
            )
        })
        .collect();
    score(
        format!(
            r#"<score-partwise version="4.0">
  <part-list><score-part id="P1"><part-name>{name}</part-name></score-part></part-list>
  <part id="P1"><measure number="1">
    <attributes><divisions>1</divisions>{attributes}</attributes>{notes}
  </measure></part>
</score-partwise>"#
        )
        .as_bytes(),
    )
}

const TREBLE: &str = "<clef><sign>G</sign><line>2</line></clef>";
const TREBLE_8VB: &str =
    "<clef><sign>G</sign><line>2</line><clef-octave-change>-1</clef-octave-change></clef>";
const BASS: &str = "<clef><sign>F</sign><line>4</line></clef>";

fn transpose(octaves: i8) -> String {
    format!(
        "<transpose><chromatic>0</chromatic><octave-change>{octaves}</octave-change></transpose>"
    )
}

/// The first note's pitch, the clef and the transposition.
fn heard(score: &Score) -> (u8, Clef, i8) {
    let staff = &score.tracks[0].staves[0];
    let NotePlace::Pitched(pitch) = staff.bars[0].voices[0].beats[0].notes[0].place else {
        panic!("a note without a fret has a pitch");
    };
    (pitch.0, staff.bars[0].clef, staff.transposition)
}

/// What MuseScore writes for a guitar, whichever clef and transposition its
/// score has: the G over the staff is the third fret of the first string.
#[test]
fn a_guitar_s_notes_are_where_guitarists_read_them() {
    let g4 = (67, Clef::Treble8vb, 0);
    let read = |attributes: &str, octave| {
        heard(&staff_of(
            "Guitar",
            attributes,
            &[('G', octave), ('F', octave)],
        ))
    };
    assert_eq!(read(TREBLE_8VB, 4), g4, "its own clef");
    assert_eq!(read(TREBLE, 5), g4, "a plain one");
    assert_eq!(read(&format!("{TREBLE}{}", transpose(-1)), 5), g4);
    // An instrument set to sound an octave up, on either clef.
    assert_eq!(read(&format!("{TREBLE_8VB}{}", transpose(1)), 4), g4);
    assert_eq!(read(&format!("{TREBLE}{}", transpose(1)), 5), g4);

    let semitones = "<transpose><chromatic>12</chromatic></transpose>";
    assert_eq!(read(&format!("{TREBLE}{semitones}"), 5), g4);
    // A capo's or a B flat part's transposition stays, and says the octave.
    let tone = "<transpose><chromatic>-2</chromatic></transpose>";
    assert_eq!(read(&format!("{TREBLE}{tone}"), 5), (77, Clef::Treble, 2));

    let bass = staff_of("Electric Bass", BASS, &[('E', 2)]);
    assert_eq!(heard(&bass), (28, Clef::Bass8vb, 0), "the open string");
}

#[test]
fn a_guitar_written_as_it_sounds_is_left_there() {
    // Its lowest note is on the lowest string: an octave down is off the neck.
    let low = staff_of("Guitar", TREBLE, &[('G', 4), ('E', 2)]);
    assert_eq!(heard(&low), (67, Clef::Treble, 0));
    // The file says that there is no transposition.
    let stated = format!("{TREBLE}{}", transpose(0));
    let stated = staff_of("Guitar", &stated, &[('G', 5)]);
    assert_eq!(heard(&stated), (79, Clef::Treble, 0));
    // Tablature says where the notes are.
    let tuned = format!(
        "{TREBLE}<staff-details><staff-tuning line=\"1\"><tuning-step>E</tuning-step><tuning-octave>4</tuning-octave></staff-tuning></staff-details>"
    );
    assert_eq!(heard(&staff_of("Guitar", &tuned, &[('G', 5)])).0, 79);
    // Instruments that are written as they sound.
    for name in ["Ukulele", "Mandolin", "Flute"] {
        let heard = heard(&staff_of(name, TREBLE, &[('G', 5)]));
        assert_eq!(heard, (79, Clef::Treble, 0), "{name}");
    }
}

/// A guitar without its tablature comes back at its pitch, on any clef.
#[test]
fn notation_alone_keeps_its_octave() {
    for clef in [Clef::Treble, Clef::Treble8vb] {
        let mut song = staff_of("Guitar", TREBLE_8VB, &[('G', 4), ('F', 5)]);
        let staff = &mut song.tracks[0].staves[0];
        staff.show_tablature = false;
        staff.bars[0].clef = clef;
        let written = write(&wire::to_wire(&song), false).unwrap().data;
        assert_eq!(heard(&score(&written)), (67, clef, 0));
    }
}

#[test]
fn timewise_files_read_as_partwise_ones() {
    let timewise = r#"<?xml version="1.0" encoding="UTF-8"?>
<score-timewise version="4.0">
  <part-list><score-part id="P1"><part-name>Guitar</part-name></score-part></part-list>
  <measure number="1">
    <part id="P1">
      <attributes><divisions>1</divisions><time><beats>2</beats><beat-type>4</beat-type></time></attributes>
      <note><pitch><step>E</step><octave>4</octave></pitch><duration>2</duration><type>half</type></note>
    </part>
  </measure>
</score-timewise>"#;
    let s = score(timewise.as_bytes());
    assert_eq!(s.tracks[0].name, "Guitar");
    assert_eq!(s.tracks[0].staves[0].bars[0].voices[0].beats.len(), 1);
}

#[test]
fn damaged_files_are_errors_never_panics() {
    let data = fixture();
    for cut in (0..data.len()).step_by(37) {
        let _ = read(&data[..cut]);
    }
    let mut seed = 0x2545_f491_4f6c_dd1du64;
    for _ in 0..300 {
        let mut d = data.clone();
        for _ in 0..3 {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            let i = (seed as usize) % d.len();
            d[i] = (seed >> 32) as u8;
        }
        let _ = read(&d);
    }
    let mxl = write(&read(&data).unwrap().score, true).unwrap().data;
    for cut in 0..mxl.len() {
        let _ = read(&mxl[..cut]);
    }
    for bad in [&b""[..], b"\xff", b"<", b"<score-partwise>", b"PK\x03\x04"] {
        assert!(read(bad).is_err(), "{bad:?}");
    }
}

#[test]
fn reads_jumps_and_signs() {
    let xml = r#"<?xml version="1.0"?>
<score-partwise version="4.0">
  <part-list><score-part id="P1"><part-name>Guitar</part-name></score-part></part-list>
  <part id="P1">
    <measure number="1">
      <attributes><divisions>1</divisions><time><beats>1</beats><beat-type>4</beat-type></time></attributes>
      <direction><direction-type><segno/></direction-type><sound segno="s"/></direction>
      <note><rest/><duration>1</duration><type>quarter</type></note>
    </measure>
    <measure number="2">
      <note><rest/><duration>1</duration><type>quarter</type></note>
      <direction><direction-type><words>D.S. al Fine</words></direction-type><sound dalsegno="s"/></direction>
    </measure>
  </part>
</score-partwise>"#;
    let s = score(xml.as_bytes());
    assert_eq!(s.master_bars[0].directions, vec![Direction::Segno]);
    assert_eq!(s.master_bars[1].directions, vec![Direction::DalSegnoAlFine]);
    assert!(
        s.tracks[0].staves[0].bars[1].voices[0].beats[0]
            .text
            .is_empty(),
        "the jump's words"
    );
    let again = score(&write(&wire::to_wire(&s), false).unwrap().data);
    assert_eq!(again.master_bars, s.master_bars);
}
