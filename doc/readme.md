# Paperback - version 1.3

## Introduction

Paperback is a reader for ebooks, documents, and audiobooks. EPUBs, PDFs, Word files, and more open side by side in tabs, and you move through, search, and bookmark them all with the same commands. It can read any of them out loud, too.

Paperback works fully with screen readers, but it isn't only for blind readers: you can choose the font, size, colors, and spacing that suit you.

## System Requirements

Paperback runs on Windows 10 and later, macOS 15 and later, and most Linux systems. On iPhone and iPad it needs iOS 17 or later, and on Android it needs Android 7 or later. The phone apps are on the App Store and Google Play.

## Getting started

### Installing Paperback

Get Paperback from [paperback.dev/downloads](https://paperback.dev/downloads). It's free on Windows, macOS, and Linux.

* On Windows, run the installer. It asks whether Paperback should be your default app for EPUB books and PDFs. If Windows warns you that it doesn't recognize the app, choose "More info", then "Run anyway".
* On macOS, open the `.dmg` and drag Paperback to your Applications folder.
* On Linux, download the AppImage, make it executable, and run it. The first time, it asks the same questions as the Windows installer.

There's also a portable version, which you can keep on a USB drive. Unzip the `.zip` on Windows, or the `.tar.gz` on Linux, and run Paperback from that folder. Your settings, reading positions, and bookmarks are all kept in there with it. Don't put it in Program Files, because Paperback can't save anything there.

### Opening your first book

Press `Ctrl+O`, pick a file, and start reading with the arrow keys or your screen reader's read all command. On a Mac, use `Cmd` wherever this guide says `Ctrl`, unless it says otherwise.

Paperback always remembers where you stopped, and reopens whatever you had open the next time you start it. If you'd rather it started empty, turn off "Restore previously opened documents on startup" on the General tab of Settings.

You can have as many documents open as you like, each in its own tab. `Ctrl+Tab` moves between them, and `Ctrl+R` lists every document you've ever opened.

### Ten keys to learn first

Many of Paperback's shortcuts are single letters, like the ones your screen reader uses on web pages. These ten keys will get you through most books, and the rest are listed under [Keyboard shortcuts](#keyboard-shortcuts):

* `Ctrl+T` opens the table of contents.
* `H` goes to the next heading.
* `]` goes to the next section, which in most ebooks is the next chapter.
* `K` goes to the next link, and `Enter` follows it.
* `Alt+Left` (`Cmd+[` on macOS) goes back to where you were before you followed a link or jumped somewhere.
* `Ctrl+F` finds text, and `F3` (`Cmd+G` on macOS) finds it again.
* `=` tells you how far through the book you are.
* `Ctrl+Shift+B` sets a bookmark.
* `Ctrl+Space` (`Control+Space` on macOS) reads the book out loud, or plays it if it's an audiobook.
* `Ctrl+F4` (`Cmd+W` on macOS) closes the book.

Add `Shift` to a letter to go the other way. For sections, it's `[`.

If you hear something like "No headings.", the book doesn't have any. Plenty don't.

You can change every shortcut in Paperback with Customize Keyboard Shortcuts, on the General tab of Settings.

## Features

* Needs nothing else installed to start reading.
* Big books open in a moment, even on an old computer.
* Keeps as many documents open in tabs as you like.
* Saves your exact reading position across every document you open.
* Optionally remembers what documents you had open when you closed the program, and restores them on next launch.
* Includes navigation functionality similar to that found in the web browsing mode of many screen readers to quickly and easily navigate through documents.
* Includes a robust find dialog, including features such as history and regular expression support.
* Can be run entirely portably, or installed with file associations automatically set up.
* Opens more than twenty formats, listed under Currently supported file types.
* Lays a book out to read comfortably by sight: pictures in place, space around headings, an optional paper-colored page, and, under Settings > Appearance, lines limited to about as many characters as you choose, which a screen reader then reads line by line too.
* Reads any document out loud in the voice you choose, as fast or slow as you like.
* Plays audio books, with adjustable speed and bookmarks that remember the exact time.
* Reads scanned PDF pages with the OCR built into Windows and macOS, or with Tesseract on Linux.
* Scans paper documents from a flatbed or document feeder scanner, saying each step out loud, and reads them with OCR.
* Bookmarks and notes, so you can mark your place and come back to it.
* Every keyboard shortcut can be changed.
* Opens documents straight from http and https links, and downloads them again when you reopen them or press `F5`, keeping your reading position and bookmarks. When restoring the documents you had open, it downloads again the ones from links that were 2 MB or smaller.
* Comes with `pb`, a command line tool that converts any supported document to HTML, Markdown, or plain text. It takes as many documents as you give it, expands `*.pdf` and the like itself so the same command line works on Windows, and can write one file per document into a folder, converting several at once (`--jobs` sets how many). It can also read a list of documents from a file or from stdin with `--files-from`, and convert documents straight from http and https links.
* Converts documents with Scribe for Documents, Pneuma Solutions' accessibility service, on Windows and macOS, and reads the result as it arrives.

## Screen Reader Compatibility

Paperback works well with all major screen readers. There are, however, two known issues for JAWS users.

### JAWS and Braille Displays

If you use JAWS with a Braille display, you may find that long paragraphs are truncated when panning forward with your display's navigation keys. The read current paragraph command is also affected. This is a bug in JAWS's handling of the RICHEDIT50W text control, not something in Paperback itself, and one that took quite a while to surface a fix for given Vispero's enthusiasm for responding to issues with open source software.

The workaround, eventually surfaced through the JAWS discussion group after months of waiting, is to edit `paperback.jcf` and set "Braille Presentation and Panning" to "Always use DOM if available". You'll also want to enable "Pan Text by Paragraph", otherwise your display will stay on the active paragraph rather than advancing. With both settings in place, panning should work correctly.

### JAWS and Paperback's messages

Paperback says things like "No pages." or "This document has no audio." as accessibility notifications, which is what lets a screen reader speak them over whatever it is saying. JAWS only acts on those when "Enable accessible notification events" is switched on for the application, and on some machines it is not.

If JAWS says nothing when you press a key that should report something, open Settings Center with Paperback in front (`Insert+6`), search for "notification", and tick "Enable accessible notification events". That writes the setting to `paperback.jcf`, so it applies to Paperback alone.

## Currently supported file types

Paperback supports the following formats and extensions:

* Audio files (`.flac`, `.ogg`, `.oga`, `.opus`, `.wav`, `.aif`, `.aiff`), split into chapters when a FLAC, Ogg, or Opus file has them
* BARD braille books from the National Library Service, read as one book of all their volumes, back-translated with the braille code named in their package (the `.zip` BARD downloads, or its `.bopf` once unzipped)
* Braille Ready Files and Portable Embosser Format books, back-translated to print with the braille table you choose (`.brf`, and `.brl` from Duxbury and MicroBraille, `.pef`). An English book is read in the code it's in, EBAE or UEB, even when your table is the other one, since the file doesn't say which. View > Braille Code sets the code for one book by hand.
* Japanese braille files from BES and the editors that write it, back-translated to kana with [MOMO](https://github.com/ji6czd/momo)'s Japanese braille translator (`.bes`, `.bet`). Kanji can't come back, since brailling a text keeps only its reading. Lines the transcriber marked as headings are headings in Paperback too, and make the table of contents.
* Comic book archives (`.cbz`, `.cbr`)
* CHM help files (`.chm`)
* DAISY books (`.opf`, `.zip`)
* eBraille books, read in print when they include it, and otherwise back-translated with the braille code they name (`.ebrl`, or the `.opf` of one that isn't zipped)
* EPUB books (`.epub`, or the `.opf` of one that isn't zipped)
* FB2 ebooks (`.fb2`)
* GNU Info manuals (`.info`, gzipped or not, and split manuals opened from any of their parts)
* HTML documents (`.htm`, `.html`, `.shtml`, `.xhtml`)
* Kurzweil 1000 books, with their bookmarks as a table of contents, their links and their text notes (`.kes`)
* Manual pages, both `man` and BSD `mdoc` (`.1` to `.9`, `.man`, `.roff`, and the gzipped forms of each)
* Markdown documents (`.md`, `.markdown`, `.mdx`, `.mdown`, `.mdwn`, `.mkd`, `.mkdn`, `.mkdown`, `.ronn`)
* Microsoft Word documents (`.docx`, `.docm`, `.doc`)
* M4B audiobooks (`.m4b`)
* MOBI/Kindle books (`.mobi`, `.azw`, `.azw3`)
* MP3 audiobooks (`.mp3`)
* OpenDocument presentations (`.odp`, `.fodp`)
* OpenDocument text files (`.odt`, `.fodt`)
* OS/2 help files and books, with their pictures (`.inf`, `.hlp`)
* PDF documents (`.pdf`)
* Qt help files, the documentation Qt Assistant and Qt Creator read, such as Qt's and CMake's own (`.qch`)
* QRead books, the copies QRead saved of each book it opened (`.qrd`)
* PowerPoint presentations (`.pptx`, `.pptm`, `.ppt`)
* RAR archives of books, which open as a zip does, with a list to pick from when one holds several (`.rar`)
* reStructuredText documents (`.rst`, `.rest`)
* RTF documents (`.rtf`)
* Windows Write documents (`.wri`)
* WinHelp files (`.hlp`)
* XPS and OpenXPS documents (`.xps`, `.oxps`)
* Plain text and log files (`.txt`, `.log`)

## Finding your way around

### Moving by letter

These letters go to the next thing of their kind, and with `Shift`, to the previous one:

* `H` for headings, or `1` to `6` for headings at that level.
* `K` for links.
* `P` for pages.
* `L` for lists, and `I` for items in a list.
* `T` for tables.
* `G` for images, and `F` for figures.
* `M` for formulas.
* `S` for separators.

`]` and `[` go to the next and previous section. In a list or table, `,` takes you past the end of it, and `Shift+,` to its start.

Paperback stops at the last one of each. If you'd like it to start again from the top of the document, turn on "Wrap navigation" on the Reading tab of Settings.

### Links, tables, and formulas

`Enter` follows a link, and opens a table or formula in a window of its own, where your screen reader's table and math commands work. Web links open in your browser.

`Alt+Left` (`Cmd+[` on macOS) takes you back after following a link, and `Alt+Right` (`Cmd+]` on macOS) goes forward again.

### The table of contents and the elements list

`Ctrl+T` opens the table of contents, on the chapter you're in. HTML and Markdown documents don't have one, so Paperback makes one from their headings.

`F7` lists all the headings, links, pages, tables, or lists in the document. Choose which with View. This is the fastest way to find a link when you only remember what it said.

### Going to a page, line, or percentage

* `Ctrl+P` goes to a page.
* `Ctrl+G` (`Cmd+L` on macOS) goes to a line.
* `Ctrl+Shift+G` (`Cmd+Shift+L` on macOS) goes to a percentage.

Page numbers come from the document, so plenty of ebooks don't have any.

### Find

`Ctrl+F` opens Find, and `F3` and `Shift+F3` (`Cmd+G` and `Cmd+Shift+G` on macOS) go to the next and previous match without opening it again. Press the down arrow in the search box for your earlier searches.

Find All lists every line with a match. Pick one and press `Enter` to go to it.

You can match case, match whole words, or use a regular expression. Paperback selects what it finds. If you'd rather it only moved the cursor there, turn off "Highlight found text" on the Reading tab of Settings.

### Selecting and copying

All the usual selection keys work, and `F6` selects more each time you press it: the word, then the sentence, line, paragraph, page, and whole document. `Shift+F6` goes back a step, and `Ctrl+F6` reads what's selected.

For a long passage, press `Alt+F9` (`Cmd+F9` on macOS) where it starts, go to where it ends, and press `Alt+F10` (`Cmd+F10` on macOS) to copy everything in between.

## Bookmarks and notes

### Setting a bookmark

Press `Ctrl+Shift+B` to bookmark where you are. If you select some text first, the bookmark covers just that text. In an audiobook with no text, it keeps the exact time.

To remove a bookmark, press `B` or `Shift+B` until you land on it, then press `Ctrl+Shift+B` again. If it was on selected text, delete it from the list of bookmarks.

### Adding a note

`Ctrl+Shift+N` sets a bookmark with a note attached. If there's already a bookmark where you are, it adds a note to that one, or lets you edit the note it has. `Ctrl+Shift+W` (`Control+Shift+W` on macOS) opens the note in its own window, which is handy for long ones.

### Getting back to them

`B` and `Shift+B` move through your bookmarks, and `N` and `Shift+N` move through the ones with notes. Paperback reads the note first, then the line it's on.

`Ctrl+B` lists all of them, starting at the one nearest to you. Press `Enter` to jump to one, or `Delete` to delete it. You can also edit notes from here. `Ctrl+Alt+B` opens the same list with only plain bookmarks in it, and `Ctrl+Alt+M` with only notes.

A sound plays when you move onto a bookmark, and a different one for a note. On Windows, it can also play whenever there's a bookmark anywhere in the word, line, or paragraph you moved to. Change this, or turn the sounds off, with "Bookmark and note sounds" on the Audio tab of Settings.

### Temporary bookmarks

Sometimes you just want to go check something without losing your place, and a real bookmark feels like overkill. Press `/` to set a temporary bookmark, wander off as far as you like, then press `\` to come straight back. You get one per document, and it's still there after you restart Paperback.

### Exporting and importing

`Ctrl+Shift+E` saves your bookmarks, notes, and reading position in a `.paperback` file, and `Ctrl+Shift+I` imports one. The phone apps use the same files. If there's one next to a book, with the same name, Paperback offers to import it when you open the book. Importing replaces the bookmarks you already have in that book.

`Ctrl+Alt+E` saves your bookmarks and notes as a text or HTML file for you to read or send to somebody.

## Listening

Paperback can read any document to you, and it also plays audiobooks. `Ctrl+Space` (`Control+Space` on macOS) starts and stops both.

### Reading out loud

Press `Ctrl+Space`, and Paperback starts reading from the cursor. This works on Windows and macOS, but not on Linux yet.

The cursor follows along, and if you move it, reading carries on from there. You can press `H` or use Find in the middle of a sentence and just keep listening.

* `'` skips to the next paragraph, and `;` goes back one.
* `Ctrl+Shift+.` reads faster, and `Ctrl+Shift+,` reads slower.
* `Ctrl+'` makes it louder, and `Ctrl+;` makes it quieter.

On Windows, the play, pause, and skip buttons on a headset or keyboard work too. Reading stops when you switch to another document.

### Choosing a voice

Voices are in the Read Aloud group on the Audio tab of Settings, along with their rate and pitch. Play Sample lets you hear what you've picked. You can also add a pause of up to one second after each paragraph.

On Windows, there's a list of engines too:

* OneCore is the default, and has the voices that come with Windows.
* SAPI 5 has most voices you've bought or installed yourself, including old 32-bit ones. If you have the same voice in both 32-bit and 64-bit, you can hide the 32-bit one.
* SAPI 4 has very old synthesizers, such as Microsoft Sam. It's only listed if you have it installed.

To give a book its own voice, open Settings while you're in that book, choose the voice, and check "Use this voice, rate and pitch for this book only".

### The speech dictionary

If a voice keeps getting a word wrong, you can fix it with Speech Dictionary, on the Audio tab of Settings. Choose Add, type the word under Pattern, and type how it should sound under Replacement. Capital letters have to match. If you leave the replacement empty, the word is skipped.

A rule can be for all voices or only some of them. With "Match whole words only" checked, a rule for "Ann" doesn't touch "Annual".

Regular expressions work too. Set "Applies to" to "Whole paragraphs", then check "Regular expression". In the replacement, `\1` is whatever the first group matched.

### Audiobooks

Paperback plays M4B, MP3, FLAC, Ogg, Opus, WAV, and AIFF files, DAISY books, and zips of MP3 or M4B files. It remembers the exact time you stopped.

* `'` and `;` skip forward and back by 10 seconds. `Shift+'` and `Shift+;` change that to anything from 5 seconds to an hour.
* `Ctrl+Shift+.` and `Ctrl+Shift+,` change the speed, from 0.5x to 4x. It's the same for all your audiobooks.
* `Ctrl+'` and `Ctrl+;` change the volume, from 10% to 200%. Each book has its own.
* `Ctrl+J` goes to a time, such as `1:23:45`. You can also type `+5:00` to jump ahead five minutes, or `-5:00` to go back. This doesn't work in some DAISY books, because they don't say how long their recordings are.
* `=` tells you how far into the book you are, and `Shift+=` how far into the chapter.

Some DAISY books have the full text as well as the recording. The cursor follows the narration in those, and jumping to a heading moves the recording there. You can turn the following off with "Sync caret to audio playback" on the Audio tab of Settings.

If skipping stops at the end of a chapter, turn on "Seeking past the end of a chapter continues into the next", on the same tab.

### The sleep timer

`Ctrl+Shift+S` sets a sleep timer. When the time is up, Paperback saves your place and closes. Press `Ctrl+Shift+S` again to cancel it. The status bar shows how long is left.

## Scanning documents

File > Scan Document scans paper with your scanner and opens it as a document you can read, search, and export. Paperback uses your system's own scanning support: Windows Image Acquisition on Windows, Image Capture on macOS, and SANE on Linux. Network scanners that work with your system's own scanning app work here too, with no extra drivers. No scanner window ever appears: Paperback speaks each step instead.

### Choosing a scanner

The first time, Paperback looks for scanners, which can take a few seconds, and lists them. After that it uses the scanner you used last, so a scan is one menu item and one press of Enter. To use a different scanner, choose Find Other Scanners in the Scan Document dialog.

In the Scan Document dialog you choose:

* Source: Flatbed (the glass), Document feeder, one side, or Document feeder, both sides. Only the sources your scanner has are listed.
* Color: Grayscale, the default, or Color. OCR reads grayscale as well as color, and grayscale pages are a third of the size.
* Resolution: 300 DPI by default, which is what OCR works best at. Not every scanner offers every resolution; if yours doesn't, Paperback says so.
* Skip blank pages, for the document feeder. It's off unless you turn it on. See below.

Paperback remembers these settings for each scanner separately.

### Scanning from the flatbed

Put a page face down on the glass and choose Scan. Paperback scans it, reads it with OCR, opens the document, and tells you the page number and how many words it found, for example "Page 1: 245 words." For languages written without spaces between words, such as Chinese, Japanese, or Thai, it counts characters instead. Then put the next page on the glass and press Enter to scan it, or press Escape to finish. When you finish, you're taken to the document, at the first page.

### Scanning from the document feeder

Load the pages and choose Scan. Paperback scans them all, announces the first page as its text is read, and then says how many pages it has so far every few seconds, so speech doesn't fall behind the feeder. Every page is kept; one with nothing on it is noted as looking blank, since it might be the wrong side up. When the feeder is empty it tells you how many pages it scanned, followed by anything it noticed about particular pages (turned, blank, not lined up). To scan more pages into the same document, load them and press Enter; press Escape to finish. If you press Escape while the feeder is still scanning, Paperback asks before stopping it.

Document feeder, both sides, scans the front and back of every sheet and keeps both.

If you check Skip blank pages, Paperback leaves out the blank pages, or sides, so a stack printed on one side comes out as just its printed pages, and with both sides, whichever way up you loaded it. A page counts as blank if it has no ink on it, or if its only ink is show-through from the other side of thin paper. A page with ink that OCR can't read, such as a photo, handwriting, a table of figures, or a language the OCR isn't set up for, is kept, and noted as having no text found. The option is off by default, since a page with only a faint signature could still look blank. With it on, at the end Paperback sums up, for example "5 sheets, 7 pages, 3 blank sides skipped." If several pages in a row have ink but no readable text, Paperback mentions that the OCR language might not match the document.

The document opens after the first page has been read, and later pages appear in it as they're read, so you can look at what's there while the rest are scanned. While the Scanning window is open the document catches up every second or so; after you close it, the pages still being read are added once they're all done, so the text under your cursor doesn't change while you read, and Paperback tells you the final page count then. Until that point you can't save or close the scan, and quitting asks first, since the last pages would be lost.

If a page can't be saved, for example because the disk is full, Paperback stops the scan and says so; the pages before it are safe.

### When a page needs attention

Paperback tells you, in plain words, when something about a page looks wrong:

* A page upside down or sideways is turned the right way up automatically, and Paperback says so briefly, for example "Page 3 was upside down; corrected." You don't need to do anything.
* A blank page is usually one placed the wrong side up. On the flatbed, Paperback stops and asks: turn the page over and choose Rescan, or choose Skip to leave it out. From the document feeder, a blank page is kept and announced as looking blank, unless Skip blank pages is on, in which case it's left out and counted.
* Very little text, or text that touches the edge of the scan, can mean the page isn't lined up. Paperback says so but doesn't stop: on the flatbed, a Rescan button appears beside Scan Next Page. Straighten the page and choose Rescan to scan it again in its place, or just press Enter to go on to the next page. From the document feeder it tells you which page it was.

### Saving what you scanned

A new scan is a work in progress, kept in the `scans` folder in Paperback's settings folder until you save it. To keep it, choose File > Save Scan As and pick where it goes. It's saved as a comic book archive (`.cbz`) of the page images, which Paperback and other comic book readers open. The text Paperback read is stored inside the archive, beside each page, so reopening it, even on another computer, doesn't run OCR again; other comic readers simply ignore it. After saving, the saved copy is the one open in Paperback.

To send or print a scan, pick another file type in Save Scan As:

* JPEG images (`.jpg`) saves each page as a picture. One page is saved under the name you give, and several get their number after it, such as `Receipt 1.jpg` and `Receipt 2.jpg`.
* PDF documents (`.pdf`) keeps all the pages together in one file, each at its size on paper.

Both hold only pictures of the pages, not the text Paperback read, so the scan stays open and still counts as unsaved. If you save one of these when you're asked about closing an unsaved scan, Paperback closes the scan and deletes it once the file is saved.

When you close a scan you haven't saved, Paperback asks whether to save it first. If you choose Don't Save, the scan is deleted.

Paperback never deletes a scan you haven't chosen to delete. A scan still open when you quit comes back the next time if Paperback is set to reopen your documents. Otherwise, or if it wasn't reopened, Paperback tells you at start how many unsaved scans it found from last time and offers to open them: choose Open, Delete (which asks you to confirm), or Keep for Later to be asked again next time. If Paperback closed unexpectedly while adding a page, the scan is repaired at the next start: every page that was complete is kept, and Paperback tells you so.

To save just the text, use File > Export to Plain Text or Export to Markdown. To read a page again, use Recognize Current Page (`Ctrl+Shift+R`).

On Linux, scanning needs SANE: install `sane-utils`, and `sane-airscan` for network scanners, from your package manager. If SANE isn't installed, Paperback says so.

## Keyboard shortcuts

Paperback is designed for keyboard-first use. Here are the current shortcuts.

Shortcuts below are for Windows. Where macOS differs, the equivalent is noted in parentheses — mainly because Ctrl+G, Ctrl+W, and Alt+Left/Right are already claimed by other system or app conventions on that platform.

Punctuation shortcuts are named after the keys of a US keyboard. On another layout, press the key in the same place, whatever it's labelled: on a Hungarian keyboard, the key labelled `é` works as `;` and the one labelled `á` as `'`, so `Ctrl+'` means Ctrl and the `á` key. On Windows and macOS, menus show the keys your own layout uses instead, and on Windows Customize Keyboard Shortcuts does too.

### File menu

* `Ctrl+O`: Open a document.
* `Ctrl+L` (macOS: `Cmd+Option+O`): Open a document from a web link.
* Scan Document and Save Scan As have no shortcuts of their own; you can give them one in Customize Keyboard Shortcuts.
* `Ctrl+F4` (macOS: `Cmd+W`): Close the current document.
* `Ctrl+Shift+F4` (macOS: `Cmd+Shift+W`): Close all open documents.
* `Ctrl+Shift+T`: Reopen the last closed document.
* `Ctrl+R`: Show the "All Documents" dialog (from Recent Documents).
* `Ctrl+Shift+C`: Open containing folder.
* `Ctrl+Shift+E`: Export document data (`.paperback`).
* `Ctrl+Alt+E`: Export bookmarks and notes as a readable text or HTML file.
* `Ctrl+Shift+I`: Import document data (`.paperback`).
* `Ctrl+E`: Export the current document to plain text.
* `Ctrl+Q`: Exit (Windows only; on macOS this is under the app menu instead).

### Edit menu

* `Ctrl+F`: Show the Find dialog.
* `F3` (macOS: `Cmd+G`): Find next.
* `Shift+F3` (macOS: `Cmd+Shift+G`): Find previous.
* `Alt+F9` (macOS: `Cmd+F9`): Mark the beginning of a selection, so everything from here to wherever you get to can be copied in one go.
* `Alt+F10` (macOS: `Cmd+F10`): Copy everything from the marked beginning of the selection to the current position.
* `Alt+Shift+F9` (macOS: `Cmd+Shift+F9`): Jump back to the marked beginning of the selection, leaving the mark in place.
* `F6`: Expand the selection incrementally by word, sentence, line, paragraph, page, and entire document. On macOS and Linux, the line step is skipped, as it would select the same text as the paragraph step.
* `Shift+F6`: Reduce the incremental selection back by one level, restoring the previous selection boundaries.
* `Ctrl+F6` (macOS: `Cmd+F6`): Read the currently selected text (announcing only what is selected, such as "Page selected.", "2 pages selected." or "Document selected.", when the selection is whole pages or the entire document).

### View menu

* `F5`: Re-read the current document from disk, or download it again if it was opened from a link. Works whether or not "Automatically reload changed documents" is switched on in Settings.
* `Ctrl+Alt+W`: Toggle word wrap.
* `F11` (macOS: `Control+Cmd+F`, i.e. Control+Command+F): Toggle full screen.
* `Ctrl+Shift+V`: Open current content in Web View.
* `Ctrl+U`: View the document source in a new tab.

If the letters in a plain text, HTML, Markdown, or reStructuredText document come out wrong, choose the character encoding it was written in from View > Reopen with Encoding. Paperback reads the document again in that encoding, and remembers it for that document. Detect Automatically goes back to letting Paperback work it out.

### Go menu

* `Ctrl+T`: Show table of contents.
* `F7`: Show elements list.
* `Ctrl+G` (macOS: `Cmd+L`): Go to line.
* `Ctrl+Shift+G` (macOS: `Cmd+Shift+L`): Go to percent.
* `Ctrl+P`: Go to page (when supported by the current document).
* `=`: Announce your current reading percentage and page, e.g. "15%, page 30". The page is left out for documents that have no page numbers. In an audio book, how far in you are and how long it runs come after, e.g. "15%, 1:02:03 of 10:30:00".
* `Alt+Left` (macOS: `Cmd+[`): Go back in navigation history.
* `Alt+Right` (macOS: `Cmd+]`): Go forward in navigation history.
* `[`: Previous section.
* `]`: Next section.
* `Shift+H`: Previous heading.
* `H`: Next heading.
* `Shift+1` through `Shift+6`: Previous heading at level 1-6.
* `1` through `6`: Next heading at level 1-6.
* `Shift+P`: Previous page.
* `P`: Next page.
* `Shift+K`: Previous link.
* `K`: Next link.
* `Shift+G`: Previous image.
* `G`: Next image.
* `Shift+F`: Previous figure.
* `F`: Next figure.
* `Shift+T`: Previous table.
* `T`: Next table.
* `Shift+M`: Previous formula.
* `M`: Next formula.
* `Shift+S`: Previous separator.
* `S`: Next separator.
* `Shift+L`: Previous list.
* `L`: Next list.
* `Shift+I`: Previous list item.
* `I`: Next list item.
* `Shift+,`: Go to the start of the current container (list or table).
* `,`: Go past the end of the current container (list or table).

### Bookmarks menu

* `Ctrl+Shift+B`: Toggle bookmark at the current selection/cursor.
* `Ctrl+Shift+N`: Add or edit bookmark note at the current selection/cursor.
* `Shift+B`: Previous bookmark.
* `B`: Next bookmark.
* `Shift+N`: Previous note.
* `N`: Next note.
* `Ctrl+Shift+W` (macOS: `Control+Shift+W`, i.e. the physical Control key rather than Cmd): View note text at the current position.
* `Ctrl+B`: Jump to all bookmarks and notes.
* `Ctrl+Alt+B`: Jump to bookmarks only.
* `Ctrl+Alt+M`: Jump to notes only.
* `/`: Set your temporary bookmark.
* `\`: Jump to your temporary bookmark.

### Audio menu

* `Ctrl+Space` (macOS: `Control+Space`, i.e. the physical Control key, since Cmd+Space opens Spotlight): Play/pause audio narration.
* `Ctrl+J`: Go to a time in the recording. Type it as `1:23:45`, `23:45`, or `45` seconds, or put `+` or `-` in front to move from where you are, e.g. `+5:00`. The dialog shows how far in you are and how long the book runs.
* `Shift+=`: Say how far into this chapter you are and how much of it is left, e.g. "Chapter 3, 4:10 of 12:00, 7:50 left". In a book without recorded audio, the percentage through the chapter and the words left in it, e.g. "Chapter 3, 42%, 1850 words left".
* `'`: Seek audio narration forward.
* `;`: Seek audio narration backward.
* `Shift+'`: Increase the audio seek amount.
* `Shift+;`: Decrease the audio seek amount.
* `Ctrl+Shift+.`: Speed up audio narration.
* `Ctrl+Shift+,`: Slow down audio narration.
* `Ctrl+'`: Make audio narration louder.
* `Ctrl+;`: Make audio narration quieter.

### Tools menu

* `Ctrl+W` (macOS: `Control+W`, i.e. the physical Control key rather than Cmd): Show word count for the current document.
* `Ctrl+I`: Show document info.
* `Ctrl+Shift+O`: Recognize a range of scanned PDF pages with OCR.
* `Ctrl+Shift+R`: Recognize the PDF or comic book page the cursor is on with OCR, replacing any text it already has.
* `Ctrl+Shift+S`: Toggle sleep timer.
* `Ctrl+,`: Open Settings (macOS: under the app menu).

### Help menu

* `Ctrl+F1`: Show About dialog.
* `F1`: View help in your default browser.
* `Shift+F1`: View help in Paperback.
* `Ctrl+Shift+U`: Check for updates.
* `Ctrl+D`: Open the donation page in your default browser.

### Additional document-view keys

* `Delete` / `Numpad Delete` on the tab control: Close the selected document tab.
* `Ctrl+1` through `Ctrl+9` (macOS: `Cmd+1` through `Cmd+9`) in the document text or on the tab control: Go to the first nine open documents, in the order they were opened.
* `Ctrl+Tab` and `Ctrl+Shift+Tab`: Go to the next or previous open document, wrapping around at either end.
* `Enter` or `Space` in the document text: Follow a link or open a table or formula view at the cursor.
* `Enter` on a scanned PDF page: Recognize the page with OCR.
* `Enter` on a picture that is not a link: Show the text recognized in the picture, in a view `Escape` closes. The picture itself is left alone, and the document's text is not changed.
* `Shift+F10` or the Menu/Application key in the document text: Open the context menu. On a picture in a PDF, EPUB, HTML, Markdown, CHM, FB2, or comic book, it also offers to save the picture to a file, and on Windows and macOS to read the text in it, which is how to read a picture that is also a link.

## Updates

Paperback checks for updates when it starts, unless you turn that off on the General tab of Settings. If you say no to an update, it waits 12 hours before it asks again when it starts. On the same tab, you can change that to 1 hour or 1 day, or have it ask the next time it starts. Check for Updates in the Help menu always checks right away.

## Scribe for Documents

Scribe for Documents is Pneuma Solutions' online service for making documents accessible: it reads scanned pages and describes pictures. On Windows and macOS, Paperback can send it a document and read what comes back. You need a Scribe account, and converting uses one of your Scribe pages for each page of the document.

* **Signing in:** on the Scribe tab of Settings, Sign In opens your browser. Sign in there, then come back to Paperback. The tab then shows your account and how many pages you have left, and Manage Account opens your account on the Scribe website. Paperback keeps the sign-in in Credential Manager on Windows and in the Keychain on macOS, and Sign Out forgets it.
* **Conversion defaults:** the Scribe tab also sets your account's defaults for new conversions: the language and dialect, the voice, its gender and speaking rate, and the braille table and cells per line. The Scribe website and apps share these defaults. They're saved when you choose OK.
* **Services > Scribe > Convert Document** converts the open document, or another one you choose. Before it starts, Paperback says how many pages it will use and how many you have left. If you don't have enough, Scribe converts a free preview of the first pages. The conversion fills in as Scribe sends the pages, so you can start reading before it's done. For a PDF, the status bar shows how much has been converted. A conversion of the open document appears in that document's tab.
* **Services > Scribe > My Documents** lists the documents in your Scribe account, to open one again, save it to a file, or move it to the trash. "Save As" saves an EPUB book, a Word document, a PDF, a web page, a braille file, a DAISY talking book, MP3 audio, or a MOBI book, and then offers to open it. Making the file can take a while. If you cancel, Scribe carries on, and choosing "Save As" again picks it up from there. Scribe deletes a document in the trash for good after 7 days.

Paperback keeps no copy of a conversion: it stays in your Scribe account. To keep your place and bookmarks in one, save it as a file and read that.

## iOS and Android

The iOS and Android apps use the same reading engine as the desktop, so they open the same formats and remember your place the same way. They are built to be used with VoiceOver on iOS and TalkBack on Android.

### Opening documents

* Use the Open Book button, or open a document from the Files app or another app and choose Paperback.
* With no document open, Try a Sample Book opens the illustrated *Alice's Adventures in Wonderland* that comes with the app. On iOS it's saved in Paperback's folder in the Files app, so you can delete it there.
* On Android, you can turn on the in-app file browser in Settings instead. It needs the All Files Access permission, and opens large files straight away instead of copying them first.
* Long-press the Open Book button, or use its screen reader actions, to import or export a document's data (`.paperback`), the same files the desktop app uses. On iOS, they also open Recent Documents, and on Android they also open a document from a web link.

### Reading and listening

Each app has two ways to read a document. In text mode, you read the text with your screen reader. In read aloud mode, Paperback reads the text to you with the voice you pick in Settings, and keeps going in the background and from the lock screen. The Listen and Read switch under the tabs moves between them.

Audio books, like DAISY, M4B, and MP3 books, play their own recording instead.

In read aloud mode, the chapter you're in is named at the top of the screen, and a Book progress slider shows how far through the book you are. Swipe up or down on it, or drag it, to move through the book a percent at a time, or through the recording in an audio book. On Android, Show Chapter Progress under the slider shows how far through the chapter you are and how many words of it are left, e.g. "Chapter 3, 42%, 1,850 words left". In an audio book it gives the time, e.g. "Chapter 3, 4:10 of 12:00, 7:50 left". Tap it again to hide it.

### The reading bar

The bar at the bottom of the screen has, from left to right:

* The navigation unit, such as paragraph, heading, page, or link. Swipe up or down on it to change it.
* Previous, play, and next buttons. Previous and next move by the navigation unit.
* The speech rate. Swipe up or down on it to change how fast Paperback reads.

You can also swipe up or down on the play button to move by the navigation unit, without reaching for the previous and next buttons. If that is all you use, the Hide previous and next buttons setting takes them out of your screen reader's way. The Swipe up moves forward setting picks which way a swipe goes.

### Bookmarks and notes

The bookmark button at the top of the screen marks your place. Tap it to bookmark the paragraph you're on, and tap it again to remove the bookmark. Your screen reader says Selected when the paragraph already has one. Removing a bookmark that has a note asks first.

* In read aloud mode, the bookmark goes at the start of the paragraph being read, so coming back to it reads that paragraph again from the top. In text mode, it goes on the paragraph you're on.
* In an audio book with no text, like an MP3 book, the bookmark keeps the exact time instead, as it does on the desktop.
* Long-press the bookmark button, or use its screen reader actions, to add or edit a note, or to open the Bookmarks list. While you write a note, reading pauses, and it starts again when you close the note.
* In read aloud mode, a paragraph's note shows under it. Tap the note to edit it.
* In text mode, each paragraph has screen reader actions to add or remove a bookmark and to add or edit a note. On iOS, a bookmarked paragraph says Bookmark, or its note, after its text, and the Bookmarks rotor moves between them.
* **Bookmarks** in the More Options menu lists every bookmark and note, with All, Bookmarks, and Notes to filter them. It opens on the one nearest to where you are. Pick one to go to it. Swipe on a bookmark on iOS, or long-press it on Android, or use the screen reader actions, to edit its note or delete it.
* Once a document has bookmarks, Bookmark joins the navigation units on the reading bar, so previous and next move between them.

Bookmarks and notes are the same ones the desktop uses, so they travel between them in a document's `.paperback` file.

### More options

The More Options menu is where everything else lives, grouped into Navigate and This Book. Some items work a little differently on each app.

* **Read Aloud (Android, in Read):** starts and pauses reading aloud without leaving Read.
* **Table of Contents:** the book's chapters, opened at the one you're reading. Pick one to go straight to it. Entries with chapters under them can be expanded and collapsed with the screen reader's actions.
* **Bookmarks:** your bookmarks and notes in this document, described above.
* **Elements:** a list of the document's headings or links. Switch between the two with the Type picker on iOS, or the tabs on Android, then pick one to go to it.
* **Find:** type what to look for, or pick an earlier search from Search History, and choose whether to match case, match whole words only, or use a regular expression. Find Previous and Find Next jump to a match and say where it landed, and Find stays open so you can keep going. In read aloud mode, Find also shows up as a navigation unit on the reading bar, so you can step through the matches from there too. **Stop reading after search matches** in Settings under Text to Speech is on by default and stops after reading the paragraph containing a match. Turn it off to keep reading from the match while the reading bar's previous and next controls still navigate by Find.
* **Go To:** jump to a line, a page, or a percentage through the document. Pick which with the Mode picker.
* **Recent Documents** (on iOS, on the Open Book button's long press; with no document open, the last few are also on the main screen)**:** every document you've opened, each marked as currently open, closed, or file missing. Each one has two screen reader actions: Remove takes it off the list, and Locate lets you find a document whose file has moved. Clear Recent Documents empties the list without deleting any documents.
* **Close All** (on iOS, a long press or screen reader action on any tab, with more than one open)**:** closes every open document.
* **Reopen with Encoding** (Android, in plain text, HTML, Markdown, and reStructuredText documents)**:** reads the document again in the character encoding you pick, for one whose letters come out wrong, and remembers it for that document.
* **Document Info:** the title, the author, the file name, how far through the document you are, and the word, line, and character counts. For an audio book, it also shows how many files it has and, when Paperback can tell, how long they run in total and on average.
* **Export:** saves the document as plain text, HTML, or Markdown.
* **Sleep Timer:** stops reading after 5, 10, 15, 30, 45, or 60 minutes, or a time of your own. Open it again while it's running to see how long is left, or to cancel it.
* **Help:** opens this readme.
* **Settings:**
    * **Text to speech:** the voice, speech rate, and pitch, a Play Sample button to hear them, and the pause between paragraphs. Android also lets you pick the speech engine. On iOS, this is also where the speech dictionary is: rules that change how words are spoken, for every voice or just some.
    * **Readability:** text size, line spacing, paragraph spacing, alignment, high contrast text, a serif font, and a warm Paper Page, on by default. iOS also has light and dark appearance. Both apps draw a book's pictures in Read, where your screen reader still reads their descriptions.
    * **Behavior:** whether to reopen your documents when the app starts, which way a swipe on the play button moves, and whether to hide the previous and next buttons. Android also has the in-app file browser here.

### Keyboards and headsets

With a keyboard, the desktop shortcuts for opening books, recent documents, Find, Go To, the table of contents, word count (on Android), document info, export, and the sleep timer all work, using `Cmd` in place of `Ctrl` on iOS. So do the single-letter keys for moving by heading, page, link, and the rest, and `Space` plays and pauses. The bookmark keys match the desktop's too: `B` and `Shift+B` move to the next and previous bookmark, `N` and `Shift+N` to the next and previous note, `Ctrl+Shift+B` adds or removes a bookmark, `Ctrl+Shift+N` adds or edits a note, and `Ctrl+B` opens the Bookmarks list. On iOS, the single-letter keys only reach Paperback while VoiceOver's single-letter Quick Nav is off.

On Android, a headset button plays and pauses with one press, moves forward with two, and goes back with three.

## Supported languages

Paperback is translated into many different languages, with more being added all the time. A complete list follows below.

To learn how to contribute, please read our [Translation Guide](translating.md).

* Bosnian
* Czech
* Dutch
* Finnish
* French
* German
* Hungarian
* Japanese
* Polish
* Portuguese (Brazil)
* Russian
* Simplified Chinese
* Serbian
* Spanish
* Ukrainian
* Vietnamese

## Credits
### Development
* Quin Gillespie: primary developer and project founder.
* Aryan Choudhary: primary contributor.

### Donations
The following people have made donations of some size to Paperback development. If you make a donation your name won't automatically be added here, I only add people who want their donation made public.

Note: I consider a public GitHub sponsor grounds for automatic inclusion in this list.

* Alex Hall
* Brandon McGinty
* Brian Hartgen
* Debbie Yuille
* Devin Prater
* Felix Steindorff
* Hamish Mackenzie
* James Scholes
* Jayson Smith
* Jonathan Rodriguez
* Jonathan Schuster
* Keao Wright
* Michael Marshall
* Pratik Patel
* Roberto Perez
* Sean Randall
* Timothy Wynn
* Tyler Rodick

## Changelog

The [changelog](https://paperback.dev/changelog.html) lists what's new in every version.
