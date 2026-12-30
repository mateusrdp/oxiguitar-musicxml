// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! "Copy as MusicXML": some bars of a song on the clipboard, as MusicXML and
//! nothing around it.

use std::ops::RangeInclusive;

use oxiguitar_model::Score;
use oxiguitar_plugin::{Error, Level, LogEntry, Selection};

use crate::{invalid, write};

/// What "Copy as MusicXML" copies: whole bars, which is what a MusicXML part
/// is made of. A caret is its bar, and beats the bars they are in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bars {
    /// The tracks, from 0.
    pub tracks: RangeInclusive<usize>,
    /// The bars, from 0.
    pub bars: RangeInclusive<usize>,
}

/// Bars ready for the clipboard.
#[derive(Clone, Debug)]
pub struct Copied {
    /// The text.
    pub text: String,
    /// What the bars hold that MusicXML can't.
    pub losses: Vec<LogEntry>,
}

impl Bars {
    /// The bars of a selection.
    pub fn of(selection: &Selection) -> Bars {
        let range = |a: u32, b: u32| a.min(b) as usize..=a.max(b) as usize;
        let (tracks, bars) = match *selection {
            Selection::Caret { track, bar, .. } => (range(track, track), range(bar, bar)),
            Selection::Beats {
                track, from, to, ..
            } => (range(track, track), range(from.bar, to.bar)),
            Selection::Bars {
                first_track,
                last_track,
                first_bar,
                last_bar,
            } => (range(first_track, last_track), range(first_bar, last_bar)),
        };
        Bars { tracks, bars }
    }

    /// These bars of `score` as a MusicXML document. The code block it goes into
    /// is the user's to write: programs and Obsidian plugins name theirs
    /// differently.
    pub fn document(&self, score: &Score) -> Result<Copied, Error> {
        let (xml, losses) = write::copy(score, &self.tracks, &self.bars).map_err(invalid)?;
        let xml = String::from_utf8(xml).map_err(|e| invalid(e.to_string()))?;
        Ok(Copied {
            // Three backticks in a track's name or a text would end the code
            // block this is pasted into. XML has another way to write them.
            text: xml.replace("```", "&#96;&#96;&#96;"),
            losses: losses.into_entries(),
        })
    }

    /// What the footer says once these bars are copied, after the tool's
    /// name: which, and what stayed out.
    pub fn report(&self, losses: &[LogEntry]) -> String {
        let (first, last) = (self.bars.start() + 1, self.bars.end() + 1);
        let mut out = if first == last {
            format!("Copied bar {first}.")
        } else {
            format!("Copied bars {first} to {last}.")
        };
        let lost: Vec<&str> = losses
            .iter()
            .filter(|e| e.level != Level::Info)
            .map(|e| e.message.as_str())
            .collect();
        if !lost.is_empty() {
            out.push_str(&format!(" Not everything fits: {}.", lost.join("; ")));
        }
        out
    }
}
