# oxiguitar-musicxml

The MusicXML plugin for [OxiGuitar](https://github.com/mateusrdp/oxiguitar), a free, open-source guitar tablature and score viewer, editor and player for Windows, macOS and Linux. MusicXML is the format notation programs exchange scores in: with this plugin OxiGuitar opens what MuseScore, Finale, Sibelius, Dorico or Guitar Pro export, and saves scores they can open.

In plain words: every notation program has its own file format, and MusicXML is the common language they use to swap scores. It is an XML text format, maintained by a W3C community group, and `.mxl` is the same packed in a ZIP. The [manual](https://mateusrdp.github.io/oxiguitar-musicxml/) explains what survives the trip.

| Plugin file | Id | Reads | Writes |
| --- | --- | --- | --- |
| `musicxml.oxp` | `oxiguitar.musicxml` | MusicXML (.musicxml, .xml) and compressed MusicXML (.mxl) | both |

A part the file marks as a guitar or a bass opens as tablature; when the file has a tablature staff, its strings, frets and tuning are kept, and when it has only notes, OxiGuitar finds a fingering for them as the file opens. Every other pitched part (a melody, a piano) is fingered too, but shows notation only until you turn its tablature on in the Track tab. Drums open as drums. When OxiGuitar saves MusicXML, each guitar is written as a notation staff and a tablature staff, so the fingering survives in any program that reads tablature, and OxiGuitar tells you first about anything MusicXML can't hold (a whammy bar, say).

**Copy as MusicXML**, on the page's right-click menu, copies the bars you selected. Paste them into a `musicxml` block of an [Obsidian](https://github.com/mateusrdp/oxiguitar-obsidian) note and it shows those bars.

![A test song of ours read from MusicXML, engraved by OxiGuitar](docs/images/test-song.png)

The picture is OxiGuitar engraving [`fixtures/oxiguitar-test.musicxml`](fixtures/oxiguitar-test.musicxml), a file we wrote ourselves: a guitar in Drop D whose frets come from the file's tablature, a chord symbol with its diagram, lyrics, a triplet after a grace note, a second voice, repeats with two endings. The plugin has no sound of its own: it only reads and writes files. What you hear comes from oxiguitar-midi and an audio output plugin.

The file type is decided from the file's contents, never from its extension: OxiGuitar recognises MusicXML by its first element, `score-partwise` or `score-timewise`, and compressed MusicXML by its root file's. That needs OxiGuitar 1.0 or later.

[docs/design.md](docs/design.md) says what is read and written and what is left out, and why.

## Manual

The manual is at <https://mateusrdp.github.io/oxiguitar-musicxml/>. Its source is in [docs/manual](docs/manual). It covers what the plugin is for, how it works, what it needs and how to install it.

## Install

Every [release](https://github.com/mateusrdp/oxiguitar-musicxml/releases) holds a zip per system (Linux x86_64 and ARM64, Windows x86_64 and ARM64, macOS), a `.deb` and an `.rpm` for Linux, a per-user installer for Windows (no administrator needed), a `.pkg` for macOS, and a `SHA256SUMS` file. The [manual's install page](https://mateusrdp.github.io/oxiguitar-musicxml/install.html) says which one to use and how to keep it updated.

On macOS, Homebrew installs it too, from [our tap](https://github.com/mateusrdp/homebrew-oxiguitar): `brew install --cask oxiguitar-musicxml`.

You can also copy `musicxml.oxp` from a zip into OxiGuitar's plugin folder by hand ([Installing](https://mateusrdp.github.io/oxiguitar-musicxml/install.html)).

Found a file it reads wrongly? Please [open an issue](https://github.com/mateusrdp/oxiguitar-musicxml/issues/new) with the file if you can share it, and the program that wrote it.

## Build and test

Rust 1.99 or later from [rustup](https://rustup.rs). The plugin SDK and the score model come from OxiGuitar's repository by its git tag (`v1.0.0`); nothing of OxiGuitar's is on crates.io. MusicXML itself is read and written with the [musicxml](https://crates.io/crates/musicxml) crate.

```sh
cargo test                  # the reader, the writer, and the plugin as an .oxp file
./build-oxp.sh              # dist/musicxml-VERSION-SYSTEM-ARCH.oxp
python3 scripts/test-all.py --corpus DIR   # every test on your own files, as the manual's Testing page says
```

`cargo test` reads and writes our own file, damaged files and the edge cases in `tests/`, then builds the plugin as the `.oxp` file we ship and checks it through OxiGuitar's own plugin host (the contract suite of `oxiguitar-plugin-test`). With MusicXML files of a private collection unpacked into `corpus/files/` (never committed), `cargo test --test corpus` round-trips each of them. [CONTRIBUTING.md](CONTRIBUTING.md) has the rest of the rules.

What is where:

- `src/read.rs`, `src/write.rs`: MusicXML into OxiGuitar's score and back.
- `src/copy.rs`: "Copy as MusicXML".
- `src/mxl.rs`: compressed MusicXML archives. `src/text.rs`: text encodings and XML escaping around the musicxml crate.
- `src/instruments.rs`: which parts are guitars, basses, drums or anything else.
- `fixtures/`: our own MusicXML file.
- `fuzz/`: fuzz targets for the reader and the writer ([fuzz/README.md](fuzz/README.md)).

## Releases

The maintainer releases with the Release button in oxiguitar-packages: it bumps the version, merges `develop` into `main` and tags it. [`release.yml`](.github/workflows/release.yml) then builds the plugin for every system with the packages' reusable plugin-release workflow, makes the packages and a draft release; publishing the draft starts [`publish.yml`](.github/workflows/publish.yml), which tells the package repositories. Every pull request gets the same builds as test builds, kept for 14 days under its Release run.

## Credits

Reading and writing by the [musicxml](https://github.com/hedgetechllc/musicxml) library (Will Hedgecock, MIT), archives by [zip](https://github.com/zip-rs/zip2) with [zlib-rs](https://github.com/trifectatechfoundation/zlib-rs). Built on OxiGuitar's plugin SDK. MusicXML was created by Michael Good and Recordare and is maintained by the W3C Music Notation Community Group. The manual's [Credits](https://mateusrdp.github.io/oxiguitar-musicxml/credits.html) page lists every project with its authors and licence. Thank you to all of them.

## Licence

GPL-3.0-or-later. See LICENSE.
Contributions are welcome under the same terms; see
[CONTRIBUTING.md](CONTRIBUTING.md).
