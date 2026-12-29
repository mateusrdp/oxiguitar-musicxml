// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! Whatever a file reads into is written back, both ways, and what was
//! written reads again; so are a few of its bars as they are copied.

#![no_main]

use libfuzzer_sys::fuzz_target;
use oxiguitar_musicxml_plugin::Bars;

fuzz_target!(|data: &[u8]| {
    let Ok(read) = oxiguitar_musicxml_plugin::read(data) else {
        return;
    };
    let score = oxiguitar_musicxml_plugin::read_score(data)
        .expect("it was just read")
        .score;
    let bars = Bars {
        tracks: 0..=usize::MAX,
        bars: 1..=2,
    };
    let text = bars.block(&score).expect("its bars can be copied").text;
    let xml = text.trim_start_matches("```musicxml\n").trim_end_matches("\n```\n");
    oxiguitar_musicxml_plugin::read_score(xml.as_bytes()).expect("what was copied reads");
    for compressed in [false, true] {
        let written = oxiguitar_musicxml_plugin::write(&read.score, compressed)
            .expect("a score that was read can be written");
        oxiguitar_musicxml_plugin::read(&written.data).expect("what was written reads");
    }
});
