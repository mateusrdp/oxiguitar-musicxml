// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! The MusicXML format plugin (`musicxml.oxp`, id `oxiguitar.musicxml`):
//! reads and writes MusicXML (`.musicxml`, `.xml`) and compressed MusicXML
//! (`.mxl`), the format most notation programs exchange scores in (#223), and
//! copies bars to the clipboard as MusicXML ("Copy as MusicXML", on the page's
//! right-click menu; `copy`).
//!
//! MusicXML itself is read and written with the musicxml crate (Mateus,
//! 8 Nov 2026); [`read()`] turns it into OxiGuitar's score and [`write()`] back.
//! The host recognises the files from the signatures in `manifest.json`
//! (the first element, `score-partwise` or `score-timewise`, in the file or
//! in a compressed file's root file), without loading the plugin. Design and decisions: `docs/design.md`.

mod copy;
mod instruments;
mod log;
mod mxl;
mod read;
mod text;
mod time;
mod write;

use oxiguitar_model::{Score, wire};
use oxiguitar_plugin::{
    Error, ErrorKind, FormatReader, FormatWriter, Host, LogEntry, Plugin, Read, Tool, Written,
    score,
};

pub use copy::{Bars, Copied};

/// The id of uncompressed MusicXML in `manifest.json`.
pub const MUSICXML: &str = "musicxml";

/// The id of compressed MusicXML in `manifest.json`.
pub const MXL: &str = "mxl";

/// The id of "Copy as MusicXML" in `manifest.json`.
pub const COPY: &str = "copy";

/// What a file asks not to be shown, for programs that draw it: a score says
/// how it sounds and reads, not what a drawing of it leaves out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Hidden {
    /// The tempo it starts in: a `sound` has it and no mark shows it, or the
    /// file doesn't say.
    pub tempo: bool,
    /// The numbers of the bars: `<measure-numbering>none</measure-numbering>`.
    pub bar_numbers: bool,
}

/// A score read from MusicXML, as OxiGuitar holds it.
#[derive(Debug)]
pub struct Imported {
    /// The score.
    pub score: Score,
    /// What the file asks not to be shown.
    pub hidden: Hidden,
    /// What the file holds that the score can't.
    pub log: Vec<LogEntry>,
}

/// Reads a MusicXML or compressed MusicXML file (whichever `data` is) into
/// OxiGuitar's score and its import log.
pub fn read(data: &[u8]) -> Result<Read, Error> {
    let imported = read_score(data)?;
    Ok(Read {
        score: wire::to_wire(&imported.score),
        log: imported.log,
    })
}

/// Reads what [`read()`] does, before it crosses the plugin interface: for
/// programs that carry this library and not the plugin (the Obsidian plugin
/// compiles it to WebAssembly).
pub fn read_score(data: &[u8]) -> Result<Imported, Error> {
    let xml = if mxl::is_archive(data) {
        mxl::score_xml(data).map_err(invalid)?
    } else {
        data.to_vec()
    };
    let imported = read::read(xml).map_err(invalid)?;
    Ok(Imported {
        score: imported.score,
        hidden: imported.hidden,
        log: imported.log.into_entries(),
    })
}

/// Writes `score` as MusicXML 4.0, compressed (`.mxl`) when `compressed`,
/// with what the file can't hold.
pub fn write(score: &score::Score, compressed: bool) -> Result<Written, Error> {
    let score = wire::from_wire(score.clone()).map_err(invalid)?;
    let (xml, losses) = write::write(&score).map_err(invalid)?;
    let data = if compressed {
        mxl::archive(&xml).map_err(invalid)?
    } else {
        xml
    };
    Ok(Written {
        data,
        losses: losses.into_entries(),
    })
}

/// A file or score that can't be read or written, as the interface carries
/// it.
fn invalid(message: String) -> Error {
    Error {
        kind: ErrorKind::Invalid,
        message,
        offset: None,
        context: String::new(),
    }
}

/// The plugin.
#[derive(Debug)]
pub struct MusicXml {
    host: Host,
}

impl Plugin for MusicXml {
    fn start(host: Host) -> Result<MusicXml, Error> {
        Ok(MusicXml { host })
    }

    fn reader(&self, format: &str) -> Option<&dyn FormatReader> {
        matches!(format, MUSICXML | MXL).then_some(self as &dyn FormatReader)
    }

    fn writer(&self, format: &str) -> Option<&dyn FormatWriter> {
        match format {
            MUSICXML => Some(&Plain),
            MXL => Some(&Compressed),
            _ => None,
        }
    }

    fn tool(&self, tool: &str) -> Option<&dyn Tool> {
        (tool == COPY).then_some(self as &dyn Tool)
    }
}

impl Tool for MusicXml {
    fn run(&self, _options: Option<&serde_json::Value>) -> Result<String, Error> {
        let (Some(selection), Some((_, score))) = (self.host.selection()?, self.host.score()?)
        else {
            return Ok("Open a score first, then select the bars to copy.".to_owned());
        };
        let score = wire::from_wire(score).map_err(invalid)?;
        let bars = Bars::of(&selection);
        let copied = bars.document(&score)?;
        self.host.copy(&copied.text)?;
        Ok(bars.report(&copied.losses))
    }
}

impl FormatReader for MusicXml {
    fn read(&self, data: &[u8]) -> Result<Read, Error> {
        read(data)
    }
}

/// The writer of uncompressed MusicXML.
struct Plain;

/// The writer of compressed MusicXML.
struct Compressed;

impl FormatWriter for Plain {
    fn write(&self, score: &score::Score) -> Result<Written, Error> {
        write(score, false)
    }
}

impl FormatWriter for Compressed {
    fn write(&self, score: &score::Score) -> Result<Written, Error> {
        write(score, true)
    }
}

oxiguitar_plugin::export_plugin!(MusicXml);
