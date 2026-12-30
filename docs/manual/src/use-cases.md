# How to use it

## Check it is installed

**Tools → Plugins…** lists every plugin OxiGuitar found, with its version, and lets you switch any of them off:

![The Plugins dialog: each plugin with a tick box, its name and version, whether it is loaded, and the file it came from](images/plugins-dialog.png)

## Open and save

- **Open**: **File → Open…** and pick a `.musicxml`, `.xml` or `.mxl` file, or double-click one if your system links the file type to OxiGuitar. OxiGuitar looks inside the file to decide which plugin reads it; the extension doesn't matter.
- **Save**: **File → Save As…** and pick MusicXML as the format. If the format can't hold everything in your score, OxiGuitar says what would be lost before it saves, and you can keep the rest in the `.oxg` file beside it.
- **The import log**: anything the MusicXML plugin couldn't bring across is listed in the footer at the bottom of the window when the file opens.

## Copy bars into a note

1. Select the bars you want, on one track or several.
2. Right-click the page and pick **Copy as MusicXML**.
3. In your note, paste them between the two lines of a `musicxml` block. With [OxiGuitar for Obsidian](https://github.com/mateusrdp/oxiguitar-obsidian) installed, the note shows those bars.

````markdown
```musicxml
(paste here)
```
````

If you select only some beats, you get the bars they are in. With nothing selected, you get the bar the caret is in. The line at the bottom of the window says which bars were copied, and what in them MusicXML can't hold, such as a palm mute.

What you paste is MusicXML and nothing else, so it also goes into the blocks of other Obsidian plugins, under the name they use. It stands on its own. It has the tuning, the tempo, the time signature and the key those bars have in the song, and their words and chord names. A note tied to one you didn't copy is struck again. The title and everything else about the file stay behind. The tempo is shown only if the song shows it on those bars.

To use the bars in a notation program instead, save the text as a `.musicxml` file.

## What you can do with it

- Bring a score from another notation program into OxiGuitar. Guitar and bass parts open as tablature. When the file has only notes, OxiGuitar works out a fingering as it opens. It reads them as guitarists do: on a plain treble clef, a guitar sounds an octave below what is written.
- Send a score back out. Each guitar is written as a notation staff and a tablature staff, so the frets survive in programs that read tablature.
- Open the drums of a score as drums.
- Move a score through MusicXML as a neutral stop between OxiGuitar and a program with no direct support.

Other pitched parts, such as a melody or a piano, are fingered too but show notation only until you turn their tablature on in the Track tab. When MusicXML can't hold something, such as a whammy bar, OxiGuitar tells you before it saves.
