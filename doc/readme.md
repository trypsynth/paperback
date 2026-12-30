# Paperback - version 1.3

## Introduction

Paperback is a reader for ebooks, documents, and audiobooks. EPUBs, PDFs, Word files, and more open side by side in tabs, and you move through, search, and bookmark them all with the same commands. It can read any of them out loud, too.

Paperback works fully with screen readers, but it isn't only for blind readers: you can choose the font, size, colors, and spacing that suit you.

## System Requirements

Paperback runs on Windows 10 and later, macOS 15 and later, and most Linux systems. On iPhone and iPad it needs iOS 17 or later, and on Android it needs Android 7 or later. The phone apps are on the App Store and Google Play.

## Getting started

### Installing Paperback

Get Paperback from [paperback.dev/downloads](https://paperback.dev/downloads). It's free on Windows, macOS, and Linux, and there are two ways to run it.

**Install it** if this is your own computer.

* On Windows, run the installer. It adds Paperback to "Open with" for every format it reads, and asks whether it should be your default app for EPUB books and PDFs. Windows might warn you that it doesn't recognize the app. If it does, choose "More info", then "Run anyway".
* On macOS, open the `.dmg` and drag Paperback to your Applications folder.
* On Linux, download the AppImage, make it executable, and run it. It asks the same questions as the Windows installer the first time, and then never bothers you again.

**Run it portably** if you'd rather not install anything, or want to keep it on a USB drive. Unzip the `.zip` on Windows, or the `.tar.gz` on Linux, and run Paperback from there. A portable copy keeps its settings, reading positions, and bookmarks in its own folder, so moving the folder moves everything with it. Put it somewhere you're allowed to save files, which rules out Program Files.

### Opening your first book

Press `Ctrl+O`, pick a file, and start reading with the arrow keys, or let your screen reader read the whole thing. On a Mac, use `Cmd` wherever this guide says `Ctrl`, unless it says otherwise.

You don't need to save your place. Paperback always remembers where you stopped, in every document you open, and reopens whatever you had open the next time you start it. If you'd rather it started empty, turn off "Restore previously opened documents on startup" on the General tab of Settings.

Open as many documents as you like. Each gets its own tab, and `Ctrl+Tab` moves between them. `Ctrl+R` lists every document you've ever opened, so you don't have to remember where you saved it.

### Ten keys to learn first

You can't type in a book, so Paperback uses plain letters to get around it, like a screen reader does on a web page. There are a lot of them, all listed under [Keyboard shortcuts](#keyboard-shortcuts), but these ten will get you through most books:

* `Ctrl+T` opens the table of contents, on the chapter you're reading.
* `H` goes to the next heading.
* `]` goes to the next section, which in most ebooks is the next chapter.
* `K` goes to the next link, and `Enter` follows it.
* `Alt+Left` (macOS: `Cmd+[`) takes you back to where you were before you followed a link or jumped somewhere.
* `Ctrl+F` finds text, and `F3` (macOS: `Cmd+G`) finds it again.
* `=` tells you how far through the book you are.
* `Ctrl+Shift+B` sets a bookmark.
* `Ctrl+Space` (macOS: `Control+Space`) reads the book out loud on Windows and macOS, and plays the recording in an audiobook.
* `Ctrl+F4` (macOS: `Cmd+W`) closes the book.

Add `Shift` to a letter to go the other way, so `Shift+H` is the previous heading. For sections it's `[` instead.

If a key does nothing useful, Paperback says why, such as "No headings." Plenty of books simply don't have any.

You can change any of these, and every other shortcut in Paperback, with Customize Keyboard Shortcuts on the General tab of Settings.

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

## Bookmarks and notes

Paperback always remembers where you stopped reading, so bookmarks are for anything else you want to find again, like a quote or a recipe. You can have as many as you like in every document.

### Setting a bookmark

Press `Ctrl+Shift+B` to bookmark where you are. If you only care about a few words, select them first, and the bookmark covers just those.

To take a bookmark off again, press `B` or `Shift+B` until you land on it, then press `Ctrl+Shift+B`. This has to be the exact spot, since a second bookmark elsewhere on the same line is perfectly fine. For a bookmark on selected text, it's easiest to delete it from the list, described below.

In an audiobook with no text, a bookmark keeps the exact time instead.

### Adding a note

Press `Ctrl+Shift+N` to set a bookmark with a note attached. Press it on a bookmark you already have to add a note, or to change the one that's there. `Ctrl+Shift+W` (macOS: `Control+Shift+W`) shows the note where you are in a window of its own, which is handy for long ones.

### Getting back to them

`B` and `Shift+B` move through your bookmarks, and `N` and `Shift+N` through only the ones with notes. Paperback reads you the note first, then the line it's on.

`Ctrl+B` lists all of them, starting at the one nearest to you. Press `Enter` to jump to one, or `Delete` to get rid of it. The Edit Note button adds or changes a note, and Filter shows only plain bookmarks or only notes. To open the list already filtered, press `Ctrl+Alt+B` for bookmarks or `Ctrl+Alt+M` for notes.

You'll also hear a sound when you move onto a bookmark, and a different one for a note. On Windows, you can have it play whenever the word, line, or paragraph you move to has a bookmark anywhere in it. That's "Bookmark and note sounds", on the Audio tab of Settings, and you can turn the sounds off there too.

### Temporary bookmarks

Sometimes you just want to go check something without losing your place, and a real bookmark feels like overkill. Press `/` to set a temporary bookmark, wander off as far as you like, then press `\` to come straight back. You get one per document, and it's still there after you restart Paperback.

### Taking them with you

There are two ways to get your bookmarks out of Paperback, depending on who they're for:

* **For Paperback on another computer or phone:** `Ctrl+Shift+E` saves your bookmarks, notes, and reading position in a `.paperback` file, and `Ctrl+Shift+I` brings them in on the other end. If you keep that file next to the book, with the same name, Paperback offers to import it when you open the book.
* **For a person:** `Ctrl+Alt+E` saves them as a text or HTML file you can read, print, or send to somebody. You choose whether to include bookmarks, notes, or both, and whether each note comes with the passage it's about.

Importing replaces the bookmarks you already have in that book, so export those first if you want to keep them.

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

### Version 1.3

#### Added

##### iOS
* A Listen and Read switch under the tabs replaces the mode items in the menu. Listen shows the chapter and a larger passage, with a slider through the book, and the reading bar's controls look like buttons.
* Read draws a book's pictures, with their descriptions as captions.
* Paperback's own colors, a warm Paper Page, and a choice of serif font for book text. On an iPad, lines keep a comfortable width.
* With no book open, Paperback says what it does, offers Open a Book, and offers Try a Sample Book, which opens an illustrated Alice's Adventures in Wonderland.

##### Scanning
* Save Scan As also saves a scan as JPEG images or a PDF. These keep the pictures only, not the recognized text.
* On Windows, Scan Document works with document cameras, such as Freedom Scientific's PEARL. Each press of Scan Next Page takes one picture, and the picture is brightened for OCR.

##### Read Aloud
* On Windows, 32-bit voices read aloud too. SAPI 4 synthesizers, such as Microsoft Sam, Mary and Mike, TruVoice, and IBM ViaVoice, have an engine of their own in the Audio tab of Settings once one is installed, and 32-bit SAPI 5 voices are listed with the others under SAPI 5. Each SAPI 5 voice's name says whether it's 32-bit or 64-bit, and a check box hides the 32-bit voices that also have a 64-bit version. If an old synthesizer crashes, your book stays open and reading goes on.

##### New Formats
* Japanese braille files from BES and the editors that write it (`.bes`, `.bet`), back-translated to kana, with the headings the transcriber marked.

##### General
* On Windows and macOS, pictures are drawn in the text, under the paragraph they belong to.
* On macOS, VoiceOver says "link" on the links in a document and lists them in its Links rotor, and clicking a link follows it, as `Enter` does.
* Kindle books bought from Amazon, and EPUB books locked by Adobe, Apple, or Readium LCP, say they're protected by DRM instead of failing as if they were broken.
* A page layout that keeps every line apart in the PDF's own order, without looking for columns, so a table whose cells wrap over several lines keeps each cell together. It's in the Documents tab of Settings and in View > Page Layout, and the old setting that kept lines apart now carries over to it. `pb --layout drawn-lines` does the same.
* Reopen with Encoding, in the View menu, and in More options on Android, sets the character encoding of one text, HTML, Markdown, or reStructuredText document whose letters come out wrong. `pb --encoding` does the same, and `pb --list-encodings` lists the encodings.

#### Changed
* Text files in an older encoding, such as Windows-1250 or Windows-1251, are recognized more often when they're in the language Paperback or your system is set to.
* The reading view has a new default look: word wrap, a larger font, bold headings, margins, and a gap between paragraphs.
* After you say No to an update, Paperback waits 12 hours before it asks again, instead of asking at every start. Choose 1 hour, 1 day, or the next start in the General tab of Settings. Check for Updates still always checks.
* iOS: More options is grouped, Recent Documents is in Open Book, Close All is in the tabs, and Word Count is gone from the menu. Document Info still shows the words.
* iOS: speech rate and pitch in Settings, and the reading bar's speed, are each one adjustable control for VoiceOver, and the progress slider says only its percentage.
* Linux: setup asks the same questions as the Windows installer, Paperback shows in Open with for every format it reads, and file managers now know braille, Info, OS/2, and Kindle files.

#### Fixed
* Chinese and Japanese books count each character and kana as a word, so their word counts and reading times are no longer far too low.
* A zip of audio book parts made on a Mac no longer lists the Mac's hidden files as tracks, and opens much faster.
* iOS: long paragraphs are read to the end on iOS 27.2, instead of skipping to the next paragraph.
* iOS: the lock screen shows how far into an audio book you are and how long it runs.
* iOS: the books reopened at launch show as open in Recent Documents, each book is listed once, and a book in Paperback's own folder is found again after a reinstall.
* Linux: line and paragraph spacing work.
* PDF pages read by columns: a superscript, such as the 2 in O(n²), stays in its line instead of being read on a line of its own, and a page number set beside the last line of text is taken out instead of being read mid-sentence.

### Version 1.2

#### Added

##### Scanning
* File > Scan Document scans paper from a flatbed or document feeder scanner, one side or both, through the system's own scanning support, network scanners included. Paperback says each step out loud, reads every page with OCR as it arrives, turns pages that went in upside down or sideways, and opens the scan as a document you can read, search, and export.
* Rescan replaces a page that came out badly, blank sides can be left out of two-sided scans, and Save Scan As keeps the scan, with its text, where you choose. A scan cut short by a crash is recovered up to its last complete page.

##### Read Aloud
* Read any document aloud, with OneCore or SAPI 5 voices on Windows and the system's own voices on macOS. `Ctrl+Space` starts and stops reading, the seek keys skip paragraphs, and the speed and volume keys work as they do for audio books.
* Choose the voice, rate, pitch, and pause between paragraphs in the Audio tab of Settings, try them with a sample button, and give one book its own voice.
* Reading starts at the caret, starts again wherever you move it, and moves the caret to each word as it's spoken.
* A speech dictionary, from the Audio tab of Settings, changes how words are read aloud: each rule replaces a word or a pattern, can match whole words only or be a regular expression, and can be turned on and off.

##### Braille
* Braille Ready Files (`.brf`) and PEF books open back-translated to print, in the braille code you choose in Settings.
* eBraille books (`.ebrl`) open in print when they carry it, and are otherwise back-translated with the braille code they name.
* NLS BARD braille books, from the zip or its `.bopf`, open as one book of all their volumes, in the braille code their package names.
* To read braille books on a braille display, a setting in the Documents tab of Settings keeps them in braille, as Unicode braille, so the screen reader shows the transcriber's braille instead of translating print back into braille. `pb --keep-braille` does the same.
* Braille files written in another country's braille ASCII, such as Norwegian, Danish, French, Spanish, Slovak, Czech, or Hungarian, are recognized.

##### Scribe for Documents
* Convert documents with Pneuma Solutions' Scribe for Documents, on Windows and macOS, from Services > Scribe > Convert Document, and start reading while the pages arrive. A conversion of the open document appears in its tab.
* Sign in to Scribe on the Scribe tab of Settings, where you can also see the pages you have left and set your account's conversion defaults.
* Services > Scribe > My Documents opens your earlier conversions again, or moves them to the trash.

##### New Formats
* XPS and OpenXPS documents.
* RAR archives and RAR comics (`.cbr`).
* GNU Info manuals, gzipped or split, with their menus, cross-references, and index.
* OS/2 help files and books (`.inf`, `.hlp`), with their pictures and links.
* PalmDOC books.
* `.shtml` pages, and EPUB books that aren't zipped, opened by their `.opf`.
* A zip of MP3 or M4B parts opens as one audio book.
* Qt help files (`.qch`), the documentation Qt Assistant and Qt Creator read, such as Qt's and CMake's own.
* QRead books (`.qrd`), the copies QRead saved of each book it opened, which open where QRead left off the first time.

##### Audio Books
* Go to Time (`Ctrl+J`) jumps to a time, such as `1:23:45` or `+5:00`.
* `=` also says how far into the book you are and how long it runs, and `Shift+=` says the same for the chapter, also in the Audio menu as Announce Chapter Time.
* Go to Percent plays from that point, not the start of the chapter it falls in.
* A headset's play, pause, and skip buttons control the book, and playback moves to a new default output device when it changes.

##### General
* Report a Problem, in the Help menu, sends a report of what went wrong, and is offered at the next start after Paperback closes unexpectedly.
* `Shift+=` in a text book says how far through the chapter you are and how many words are left.
* Pictures with an empty description in EPUB and HTML books show when they're big enough to be content, such as scanned letters and figures.
* Formulas inside links and table cells can be navigated to.
* HTML export keeps block quotes, figures, definition lists, asides, line breaks, superscripts, and subscripts.
* On Windows, screen readers say "link" on the links in a document as you read, and clicking a link follows it, as `Enter` does.
* A page layout setting for PDFs read out of order, in the Documents tab of Settings and for one document in View > Page Layout: by columns finds the columns from where the text sits instead of following the document, and can keep every line apart. It replaces the setting that kept lines apart. `pb --layout` does the same.

##### iOS and Android
* Go To has a Time mode for audio books, with `Cmd+J` on an iPad keyboard, and the playing screen shows how far in you are and how long the book runs.
* Each book remembers its navigation unit.
* Close All, in the More options menu, closes every open document.
* Bookmarks and notes, from a button in the reader's top bar: hold it, or use the screen reader's actions, to add a note or open the Bookmarks list. They are the same bookmarks the desktop keeps, so they travel in `.paperback` files, and the desktop's bookmark keys work with a keyboard.
* Tapping the progress under the read-aloud bar switches it to the chapter's: its name, percentage, and words left, or its times in an audio book.
* The page layout setting for PDFs read out of order is in Settings, and in the More options menu for one PDF or XPS document.
* Android has a speech dictionary, in Settings, and both apps now read their rules exactly as the desktop does. Rules saved on iOS move over the first time it opens.

##### pb
* pb is two to four times faster on most text formats, and converts as many documents at once as there are processors, or as many as `--jobs` says.
* `--braille-table` chooses a braille book's code, `--list-braille-tables` lists the codes, and `--version` says which pb it is.

#### Changed
* Settings is split into six tabs, one for each kind of setting.
* PDFs, big CHM references, and MOBI books open faster.
* The Windows installer asks about less: Paperback shows in Open with for every format it reads, and setup only offers to make it the default app for EPUB books and PDFs. The Start Menu shortcut is now on by default.
* The Windows installer opens in your Windows display language when Paperback is translated into it, and asks which language to use when it isn't.

#### Fixed

##### General
* Punctuation shortcuts work on every keyboard layout, matched by the key's place on a US keyboard.
* Paperback no longer hangs when a shortcut with `Shift` and punctuation opens Settings, when a file it can't read is opened from the command line, or when OCR results, a file from another copy, or the sleep timer arrive while a dialog is open.
* Very deeply nested HTML and XML documents no longer crash.
* A configuration that won't load is kept as a `.bad` file instead of being overwritten, and saving can no longer leave it half written.
* File > Exit saves the window's size and open tab, and removes the tray icon.
* Paperback hidden in the tray no longer keeps a processor core busy, and closed dialogs no longer stay in memory.
* Opening several files while Paperback is running opens all of them.
* The document's title is announced when it opens without a dialog closing first.
* A contents entry's chapter number is announced with its title.
* On macOS and Linux, a document too long to load at once no longer runs ahead to its end and saves that as the reading position.
* On macOS, playback moves to the new default output device, such as when headphones are unplugged, instead of going silent until Paperback restarts.
* On macOS, VoiceOver reads each Settings group's controls inside the group, names number fields such as Reading speed after their labels, and no longer reads a dropdown's name twice.

##### Documents
* Pages that use a table for their layout read as text, so Find, `Enter`, and headings work in them.
* Word lists that restart their numbering number the same every time, from their restart value.
* OpenDocument table rows inside header rows and row groups are no longer dropped.
* Nested lists in DTBook books keep their levels.
* Damaged MOBI files no longer crash.
* A man page that redirects to one that isn't installed says which page.
* Text files in a Central European or other national code page, and DOS text files, open with the right characters instead of symbols inside words.
* A contents entry whose anchor falls inside its title line, as after a drop cap, lands at the start of that line, and its heading reads as the line is written.
* Markdown export no longer writes empty bold or italic markers.

##### iOS and Android
* iOS: reading aloud no longer stops after the first paragraph on iOS 27.3.
* iOS: closing a downloaded book keeps it closed.
* Android: links, pictures, and tables are no longer placed wrongly after an emoji in the same line.
* Removing an open document from Recent Documents closes it, as on Windows.
* iOS: VoiceOver no longer offers Remove twice in Recent Documents, and Text Size and Paragraph Pause in Settings are each one adjustable control.

##### Linux
* The Linux build runs on Ubuntu 24.04, and other systems with its glibc, again.
* A file sent to a running copy opens at once.

### Version 1.1

#### Added

##### General
* A Hungarian translation and user guide.
* Open a document from a link, on every platform. `F5` downloads it again.
* `F5` reloads the document.
* `Ctrl+1` to `Ctrl+9` jump to your first nine open documents.
* `Ctrl+Tab` and `Ctrl+Shift+Tab` switch documents on macOS and Linux.
* The Open dialog and All Documents open every document you pick, each in its own tab.
* Save a picture from the context menu.
* Export bookmarks and notes as text or HTML.
* Settings for the log level, and for whether Find selects its match.
* The window hotkey can be any key, set on the new System-Wide tab of Keyboard Shortcuts.
* Copying says how much it copied, and the text stays on the clipboard after Paperback closes.
* Every menu item has its own access key in every language.
* An unreadable zip opens as a list of the documents inside.

##### New Formats
* Word for Windows 1 and 2, Word for DOS, Word for Mac 4 and 5, and the Unicode editions of Word 6 and 95.
* PowerPoint 95.
* Zipped FictionBook (`.fb2.zip`).
* DAISY 3 books that are only a DTBook in a zip, or only audio.

##### OCR
* OCR on Linux, through Tesseract.
* Recognize Current Page (`Ctrl+Shift+R`) reads the page you're on again, even if it has text.
* `Enter` on a picture reads its text.
* Recognized text follows the page's layout, and is remembered, so a scanned document opens with its text.
* Batch OCR can redo pages that have text, reads several pages at once, and stops when you close the document.

##### Audio Books
* Speeds up to 4x everywhere, remembered across sessions.
* Volume controls.

##### PDF Documents
* A new PDF engine: faster, uses every CPU core, and needs no pdfium library.
* Headings found in untagged pages, and better titles.
* A setting to keep repeated page headers and footers.

##### Other Documents
* Word: numbered and bulleted lists, footnotes, endnotes, comments, picture alt text, list navigation, and Word's own pages.
* OpenDocument: footnotes and comments after the text.
* Titles and authors from the document's metadata in Word, PowerPoint, OpenDocument, RTF, Markdown, and reStructuredText.
* Comics: title, writer, page types, and bookmarks from ComicInfo.xml.
* FB2: headings, a table of contents, and separate verse lines.
* Pictures in MOBI, KF8, and zipped DAISY books can be saved and read with OCR.
* Dollar-delimited math in Markdown.
* Sphinx directives in reStructuredText.
* Pictures with no description show as [Image].

##### iOS and Android
* A Language row in Settings.
* Document Info shows your progress, and an audio book's file count and running time.
* Text mode is remembered.
* Keep reading continuously after a Find.
* iOS: text mode rebuilt for VoiceOver. Read All goes through the whole book, the rotors reach all of it, lists and tables are real lists and tables, three-finger flicks turn pages, and the three-finger tap gives the page and percentage.
* iOS: a voice, rate, and pitch per book, from Speech for This Book.
* iOS: password-protected documents.
* iOS: share zipped DAISY books and MP3 audio books to Paperback.
* iOS: the sleep timer stops audio books.
* iOS: Slovak and Ukrainian.
* Android: rate and pitch changes apply to the paragraph being read, and work with the system default engine.
* Android: runs on x86_64 devices.

##### macOS
* A universal app, native on Intel and Apple silicon.
* pb is included in the app.

##### pb
* Convert by page, a whole folder, a list of files (`--files-from`), or a link.

#### Changed
* The menu bar is reorganized into eight menus.
* The status bar says "Progress" instead of "Reading".
* Menu commands announce what they did, instead of being drowned out as the menu closes.
* Updates close Paperback normally and bring it back to the front.
* Huge text files open with a fraction of the memory, and the 4 GB limit is gone.
* MOBI, Word, and HTML conversion, Find All, and All Documents search are faster.
* The Windows executable is 3 MB smaller.

#### Fixed

##### General
* Punctuation shortcuts on keyboard layouts that need Shift for them; Keyboard Shortcuts flags any your layout can't type.
* Focus returns to the document after `Win+D`.
* Crashes opening bookmarks for a new document, in Find All, and on some damaged MOBI files.
* Regex Find selects the whole match.
* An audio book's status bar no longer flips between audio and text progress.
* The word count includes text read with OCR.
* Scanned pages no longer announce their own image.
* The installer's PATH option.
* Linux updates find their downloads, and an AppImage updates as an AppImage.
* The comment line in Word and OpenDocument files is translated.

##### Documents
* Windows Write files that opened as binary.
* PDF: text repeated at page breaks in tagged PDFs, second columns read first, lost spaces and line-end hyphens, text in Type 3 fonts, and contents dot leaders.
* RTF: bare CR line endings, dash-bulleted lists, text before the first paragraph, accented and CJK text, text lost after an escaped backslash, and RTF saved as `.doc`.
* Word and PowerPoint files with damaged containers that Word still opens.
* Word text in tracked changes, fields, and table cells.
* PowerPoint links, slides with no text, and emoji.
* `<` and `&` in Word, PowerPoint, and OpenDocument table cells.
* Password-protected OpenDocument files from current LibreOffice.
* CHM files in their code page, and HTML and DAISY files in their declared encoding.
* Zipped DAISY books whose references use the wrong case, and DAISY 2.02 books reading only a section's first phrase.
* Man pages that redirect with `.so`.
* Markdown front matter read as text.

##### macOS
* Line-start navigation, keyboard activation, and copy announcements.
* VoiceOver's context menu command opens Paperback's own.
* Menu shortcuts are no longer announced over what they do.

##### iOS and Android
* iOS: launch no longer killed while restoring large books.
* iOS: reopens on the tab you were reading, closing a tab no longer reads the previous book, and Recent Documents keep their order.
* iOS: audio books are no longer extracted again at every launch.
* iOS: speech dictionary regex rules take `\1`.
* Android: reading aloud from password-protected documents.
* Android: Previous at the top no longer re-reads the first paragraph, and text mode no longer snaps its scroll.
* Android: less battery use while reading and paused.

### Version 1.0

1.0 is the first release on all five platforms: Windows, macOS, Linux, iOS, and Android, with the iOS and Android apps in the App Store and Google Play.

#### Added

##### General
* Linux support, as an AppImage or a tar.gz, with desktop integration so documents open from your file manager.
* Mark the beginning of a selection with `Alt+F9`, copy everything from there to wherever you have got to with `Alt+F10`, and go back to the mark with `Alt+Shift+F9`, for copying a long span of text without shift-arrowing through it. All three are under Tools > Select and copy.
* The `=` shortcut now announces the page as well as the percentage, e.g. "15%, page 30", and stays as it was for documents with no page numbers.
* The About box now shows Paperback's license and every translator.
* A Ukrainian translation.

##### New Formats
* Comic book archives (`.cbz`).
* M4B audiobooks, split into their chapters.
* Manual pages, both `man` and BSD `mdoc`, gzipped or not.
* MP3 audiobooks, split into chapters when the file has them.
* reStructuredText documents.
* Windows Write (`.wri`) files.
* WinHelp (`.hlp`) files.
* Word 6 and Word 95 documents.

##### OCR
* Scanned PDF pages can now be recognized with the OCR built into Windows and macOS. Press `Enter` on a scanned page to recognize it, or use Batch OCR (`Ctrl+Shift+O`) for a range of pages.

##### Navigation
* MathML formulas in EPUB and HTML are rendered as AsciiMath using MathCAT. Use `M` or `Shift+M` to navigate formulas, then `Enter` or `Space` to open the original MathML in Formula View.
* A Find All button in the Find dialog, listing every line with a match so you can jump straight to the one you want.
* Tables, Lists, and Pages views in the elements list (`F7`).
* Go to Line, Go to Page, and Go to Percent now take `+n` and `-n` to move relative to where you are.
* EPUB, MOBI, and CHM books with no headings of their own now get heading navigation from their table of contents.
* KF8 (AZW3) books now support section navigation.
* EPUB pages that are only a picture now show a line for it, so you can land on them instead of skipping straight past.

##### Audio Books
* Playback speed controls, from half speed to three times as fast. Use `Ctrl+Shift+.` and `Ctrl+Shift+,`, or the Tools menu.
* Bookmarks and notes in audio-only books now remember the exact time you set them at.
* Next and previous position (`Alt+Left` and `Alt+Right`) now work in audio books.
* Progress through an audio book is now measured by its recording, so Go to Percent and the status bar match how far through it you really are.

##### Recent Documents
* A Clear Recent Documents item in the Recent Documents submenu.

##### PDF Documents
* A setting to keep every line of a PDF separate, rather than joining them into paragraphs.
* Images and figures in PDFs are now announced.
* PDFs that carry reading structure but tag none of their pictures now announce those pictures, rather than leaving them out of the book entirely.

##### Web View
* Any document can now be opened in the web view, not only EPUB, HTML, and Markdown.

##### Readability
* Headings are now drawn at a size that matches their level, and images and tables are set apart from the text around them.

##### pb
* `pb --list-formats` lists every format pb can read.
* pb now says which file it could not read, and why.

#### Fixed

##### General
* A book reopened at startup now reads straight away, rather than staying silent until it was closed and opened again.
* A document whose file has gone missing can now be removed from All Documents, instead of staying in the list however often you confirm.
* Fixed a crash when closing Paperback.
* Closing Paperback now hides the window straight away, rather than leaving it on screen while it saves.
* Large books with little formatting in them now open in about half the time.
* Messages chosen from a menu, such as "This document has no audio", are no longer cut off by the screen reader before you hear them.
* Opening a document no longer leaves Reopen Last Closed enabled when there is nothing to reopen.
* Paperback no longer keeps retrying documents in your recent list that have gone missing, and caps how many recent documents it stores.
* The old INI settings file is now deleted once it has been moved over to the new format.
* The font and color dialogs' titles, and the Export As menu in Vietnamese, are now translated.
* Updating now brings the relaunched window to the front, instead of leaving it behind every other window in Alt+Tab.
* Word wrap now applies straight away on large documents, rather than reloading the whole thing.

##### Navigation
* `Alt+Left` now goes back to where you jumped from, rather than to an older position.
* Bookmark sounds now only play when you move over a bookmark, not when you land on the line it is on.
* Closing the table of contents, the elements list, and the Go dialogs now takes you straight to the line you land on, rather than making you sit through the screen reader reading out the window again.
* Go to Line, Go to Page, and Go to Percent now refuse numbers outside the document instead of quietly going somewhere else.
* NVDA no longer cuts off the announcement when a document has no pages.
* Pressing OK in the table of contents without moving now goes to the entry that was already selected.
* The table of contents, the elements list, and the bookmarks list no longer lag or freeze on books with thousands of entries.
* Up and Down arrow now remember their column per document, instead of carrying it over when you switch tabs.

##### Audio Books
* Audio playback now uses `Control+Space` on macOS, since `Command+Space` belongs to Spotlight.

##### PDF Documents
* Fixed PDFs exported from Apple Pages reading as plain text, with none of the headings and lists they were written with.
* Fixed PDF paragraphs and headings splitting at every line, and words splitting apart at spaces.
* Fixed numbered PDF headings running together into one heading.
* Fixed PDFs whose structure tree leads to no text opening empty.
* Lines set in a monospaced font, like code, are no longer joined into paragraphs.
* Page headers and footers are no longer read out on every page of untagged PDFs.
* PDFs that tag their page headers and footers as ordinary text no longer repeat the title and the page number between two paragraphs on every page.
* PDFs now show their real title, rather than their file name.

##### MOBI/AZW3 Books
* Large MOBI books no longer run out of memory, and are no longer cut off after 20 MB.
* MOBI and AZW3 books now open much faster.
* Fixed MOBI books losing their chapter list.
* Fixed garbled text where MOBI books cross from one record to the next.

##### Web View
* The web view no longer loads the whole of a huge book at once.
* The web view now shows documents whole when the reader shows them whole, rather than only a slice of them.

##### Other Formats
* FictionBook (.fb2) books written in windows-1251, which is most of them, now open instead of failing to read at all.
* FictionBook books that use a namespace or an HTML entity they never declared now open, rather than being refused as broken.
* Books in legacy encodings now open much faster.
* Fixed some Chinese text files opening as garbled text.
* Password-protected OpenDocument files now ask for their password, rather than being reported as broken.
* Password-protected legacy PowerPoint files now open, and legacy PowerPoint slides no longer lose their text.
* Plain text files saved with an `.rtf` extension now open as text, rather than failing with an error.
* RTF control words no longer show up as text.

#### iOS and Android

The iOS and Android apps open every format the desktop does, and include:

* Read aloud, with your choice of voice, rate, and pitch; a speech rate control right on the reading bar; and an optional pause between paragraphs.
* Playback of DAISY, M4B, and MP3 audio books, which keeps going in the background and from the lock screen.
* Navigation by headings, pages, links, tables, lists, and more from the reading bar, plus the table of contents and Find.
* A sleep timer, word count, and document export, plus a speech dictionary on iOS. On iOS, export goes through the share sheet, so a book can go to another app or to Files, in another format or exactly as it is.
* Text size, spacing, and high contrast text options.
* Keyboard shortcuts that match the desktop.

### Version 0.9.2
* Audio books no longer make your screen reader read out a run of spaces when you focus the text field.
* Audio books now name the file as you step through them by section.
* Audio books now report their real length, rather than claiming every file in them runs for 24 hours.
* Closing the Web View with Escape no longer throws up a debug alert after you have followed a link inside it.
* Copying after Select All now gives you the whole document, instead of only the part of it currently loaded.
* Find now cuts straight to the line it found, rather than making you sit through the screen reader reading out the window again as focus returns to the book.
* Fixed EPUB's that carry a stray ZIP64 block refusing to open with "Invalid local file header".
* Fixed long documents walking back to their start while a screen reader read continuously through them.
* Links in the WebView now take you to the section they point at, rather than failing with "File not found".
* The automatic "Document reloaded" announcement no longer cuts your screen reader off mid sentence, instead waiting for it to finish what it was saying.
* The Settings dialog's General tab now tabs through its options in the order they appear on screen, with the update channel directly after the check for updates option.
* Windows will now always show "Paperback" in the Open With menu, rather than the program's full tagline.
* Word Count and Document Info now show how many files an audio book holds, and how long it runs in total.

### Version 0.9.1
* Bookmark and note sounds now play on macOS.
* DAISY books now play their audio on macOS, rather than opening and tracking their timeline in silence.
* Fixed curly quotes, em dashes, and similar characters vanishing from RTF documents, running the surrounding words together as they went.
* Fixed RTF pictures leaking their raw data into the document as garbled text.
* Fixed the Recent Documents submenu keeping stale entries until something else happened to rebuild it.
* Keyboard accelerators are back in every translation, so Russian's menus have keyboard access again.
* Large CHM documents now open up to seven times faster.
* Opened documents are now registered with Windows, so they show up in the taskbar jump list and the Start menu's recent list.
* Options has been renamed to Settings, matching the mobile apps and, on macOS, the platform convention.
* Paperback now remembers its window position, size, and maximized state between runs.
* Plural forms are now translated, so messages that count things read properly in languages that need more than one form.
* Selecting a DAISY book's ncc.html now opens the complete audio book instead of just its text.
* The Customize Keyboard Shortcuts dialog's action names can now be translated.
* The document title now comes first in the title bar, so open books can be told apart in the taskbar and Alt+Tab.
* The update dialog is now translated.

### Version 0.9.0

#### Added

##### General
* A CLI tool, called pb, to quickly convert any of Paperback's supported formats to HTML, Markdown, or plain text.
* An option to reload documents that have been modified by other programs on disk.
* A View Source option to open a document's source in a new tab, useful for editing Markdown for example.
* Document text is now paginated, meaning you can load books with tens of millions of words in only a couple seconds now. Please report any weirdness found with this.

##### Platform Support
* ARM64 Windows support!
* Native macOS support!
* A full screen toggle.

##### All Documents Dialog
* A locate button to locate missing books that just changed their path.
* A status filter and status bar, so you can filter by document status and see how many documents are shown and selected.
* The `Ctrl+Shift+A` shortcut to deselect all documents.

##### Options and Readability
* A readability tab, with the following options:
    * Word wrap (moved from general);
    * Render tables inline (new in this release, see below);
    * Font;
    * Background color;
    * Line spacing;
    * Paragraph spacing;
    * Letter spacing;
    * Text alignment.
* A word wrap menu item and subsequent hotkey.
* A toggle to determine how you want tables displayed, and unified how tables are displayed across documents.

##### Navigation
* Support for navigating by container.
* An option to automatically move the cursor to the start of the line when navigating between lines, similar to browse mode in screen readers.
* The equals keyboard shortcut to announce your current percentage through a document.

##### Bookmarks
* Temporary bookmarks: you can have one per document, and they do persist. Use slash to set one and backslash to jump to it.

##### Word Count
* Estimated reading time in the word count dialog, as well as the ability to set your reading speed to make this metric actually useful.
* If a selection is active when you open the word count dialog, how many words you have selected will now be shown.

##### Keyboard Shortcuts
* The ability to customize every keyboard shortcut in the app through a simple dialog.
* A configurable keyboard shortcut to restore Paperback from the system tray.

##### Languages
* Dutch, Finnish, and Polish.

##### Export
* Expanded the export menu item to allow exporting to HTML and Markdown, in addition to plain text.

##### Updater
* A cancel button to the update-in-progress dialog.
* The updater now validates the downloaded file hasn't been tampered with.

##### Web View
* The webview is now opened at your current reading position.

##### DAISY Books
* Support for DAISY 2.0 books.
* Support for DAISY 2.02 audio playback.

##### Audio Books
* The ability to play audio books, currently supporting both DAISY audio (including DAISY audio + text) and zips of audio files.
* Keyboard shortcuts and menu items to play/pause narration, seek forward and backward, and adjust the seek amount.
* Options to sync the reading caret to audio playback, set the audio seek amount, and choose whether seeking past the end of a chapter continues into the next.

##### CHM Documents
* Support for lists, list items, figures, and images.

##### PowerPoint
* PowerPoint documents now support tables.

#### Fixed

##### General
* Documents encoded in legacy CJK encodings, such as GBK, Big5, and Shift_JIS, will now render properly instead of as a bunch of mojibake.
* "Reopen last closed" attempting to reopen the bundled readme.
* Your selected tab not getting properly focused after restarting Paperback.
* Paperback's handling of files on Windows network drives: pressing show file in folder now properly focuses the file on the network storage, and the paths no longer contain strange characters.
* .paperback files will no longer be forcefully loaded on document restoration; instead, you'll be asked for confirmation when one is found.
* Open containing folder now focuses the given file in explorer.
* Opening the readme will now respect your selected language.
* Paperback's user interface will now scale properly on high-DPI displays.
* The menu now properly updates, and focus moves to the text control, when opening help in Paperback.
* Switched to a much more secure method of IPC on Windows.
* The active document title will now be read when switching between tabs.
* Reduced memory usage on large documents by halving the size of the internal per-character index tables.

##### All Documents Dialog
* Escape not closing the Document Info and All Documents dialogs.
* The title bar not updating after closing a document from the all documents dialog.
* Readme.html will no longer be added to your all documents list when opened via Shift+F1.
* Removing documents from the recents dialog will now also close their active tab.
* Your search filter is now preserved after removing a document.

##### Navigation
* Page navigation announcing incorrect line text in some situations.
* Go to Line, Go to Page, and Go to Percent placing your cursor at the wrong position in large documents.
* Find and Find Next not respecting the loaded document window in large documents.

##### Bookmarks
* Bookmark/note sounds should now properly play exclusively when you navigate over a word containing one.

##### Readability
* Applying word wrap shooting you to the start of your document.

##### Web View
* The webview dialog not being resizable and popping up at a very small initial size.
* Images should now properly display in the embedded webview.

##### Updater
* The updater now properly shows the content of markdown code tags in release notes.

##### DAISY Books
* DAISY books showing incorrect info in the status bar.
* Loading DAISY books with bogus encoding declarations.

##### RTF Documents
* Parsing RTF documents with non-Latin characters in them.
* RTF `\pict` groups so embedded image data no longer leaks into the document text.

##### Mobi/AZW3 Books
* Filepos anchors in Mobi books splitting HTML tags and putting garbage in the book text.
* Links in legacy Mobi books.
* Majorly improved AZW3 parsing.

##### Word Documents
* Word documents with locale-specific style names not rendering their headings properly.

##### HTML/XHTML Documents
* dl, dt, and dd elements not producing line breaks in XHTML documents.

##### PDF Documents
* Paperback now falls back to plain text extraction for falsely-tagged PDFs.
* PDF documents containing control characters in their titles and/or bookmarks will no longer crash Paperback on open.

### Version 0.8.5
* Added page support to epub books.
* Added support for encrypted Microsoft Office documents. Currently legacy Word, modern Word, and modern PowerPoint are supported, with legacy PowerPoint planned for the future.
* Added support for legacy Microsoft Word documents!
* Added support for legacy PowerPoint presentations!
* Added support for mobi and AZW3 books!
* Added support for tagged PDF files!
* Added the ctrl+q shortcut to exit the app.
* Added support for zipped books from Bookshare (both DAISY and Word)!
* Alt text for embedded images should now be properly shown.
* CHM documents now properly support internal link navigation.
* Fixed go to page being off by 1.
* Fixed the escape key not working to close the open as dialog.
* Fixed the reader context menu not showing up on right-click or the Applications key.
* Fixed the wrong document sometimes being focused when opening documents from the command line.
* Image only PDFs are once again detected and alert you of their existence.
* It is now possible to navigate through images and figures with g/shift+g and f/shift+f, respectively.
* Paperback will now respect your application dark mode setting.
* Removed DAISY XML support, as its no longer needed.
* Switched back to the native Win32 first letter navigation in the table of contents tree.
* The error loading dialog now shows more detailed error messages.
* The webview will now open much faster and smoother.

### Version 0.8.2
* Added page support to RTF documents!
* Fixed a bug where opening the webview in epubs containing external links would automatically activate them.
* Fixed a bug where the RTF parser wouldn't put a space between words in rare cases.
* Fixed paragraphs being split into multiple short lines in some PDF documents.
* PDF documents now have basic link and heading navigation support!
* RTF tabs and line feeds are now rendered exactly as they appear in the document.
* Switched back to the tried and true pdfium library for parsing PDF's, making PDF rendering much more reliable once again.

### Version 0.8.1
* Added Ctrl+Shift+T to reopen the last closed document.
* The All Documents dialog now supports selecting multiple documents to open at once.
* Fixed a few bugs with the RTF parser.
* Fixed file paths containing non-ASCII characters (such as Bosnian š, č, ć, ž) becoming corrupted when opening a file via a second Paperback instance.
* Fixed PDF text being read in the wrong order, and incorrect spacing around capitalized words.
* Fixed slow document loading when opening large files.
* Fixed the localization of the Yes/No buttons in confirmation dialogs.

### Version 0.8.0
* Added Japanese, simplified Chinese, and Vietnamese translations!
* Added an automatic updater that will now replace your currently installed version of Paperback instead of just downloading the new version!
* Added optional sound feedback for reaching a bookmark or a note, thanks Andre Louis for the sounds!
* Added RTF document support!
* Added support for DAISY XML documents.
* Added support for Flat Open Document Text files!
* Added support for Flat Open Document presentations!
* Added support for separators with s and shift+s.
* Any movement of greater than 300 characters will now automatically add to your navigation history.
* Fixed restoring Paperback's window from the system tray.
* Fixed Markdown documents showing raw text instead of rendered HTML in the Web View.
* Fixed tables not rendering properly in Markdown files.
* Image only PDFs will now warn you of their existence when you attempt to load one.
* Properly embed version information in the Paperback executable.
* Split the options dialog into tabs for ease of use and navigation.
* Switched to Hayro for parsing PDFs, leading to more reliability, speed, and fewer DLLs.
* Rewrote the entire app in Rust. The new codebase is safer, loads documents faster, and is easier to maintain and extend.
* The text control's context menu will now include reader-specific actions instead of generic items such as cut and paste.

### Version 0.7.0
* Added table support for HTML and XHTML-based documents! Navigate between tables using T and Shift+T, and press Enter to view one in a webview.
* Added a basic web rendering feature! Press Ctrl+Shift+V to open the current section of your document in a web-based renderer, useful for content like complex formatting or code samples.
* Added a Russian translation, thanks Ruslan Gulmagomedov!
* Added a Clear All button to the All Documents dialog.
* The update checker now displays release notes when a new version is available.
* Fixed restoring the window from the system tray.
* Fixed Yes/No button translations in confirmation dialogs.
* Fixed loading configs when running as administrator.
* Fixed comment handling in XML and HTML documents.
* Fixed TOC parsing in Epub 2 books.
* Fixed navigating to the next item with the same letter in the table of contents.
* Fixed the find dialog not hiding properly when using the next/previous buttons.
* Fixed epub TOC's occasionally throwing you to the wrong item.
* Fixed various whitespace handling issues in XML, HTML, and pre tags.
* Fixed off-by-one error in link navigation.
* Fixed some books having trailing whitespace on their lines.
* Fixed various parser issues.
* Bookmark-related menu items as well as the elements list are now properly disabled when no document is open.
* Improved list handling in various document formats.
* Improved the translation workflow for contributors.
* Many internal refactors, moving the majority of the application's business logic from C++ to Rust for improved performance and maintainability.

### Version 0.6.1
* Added password-protected PDF support!
* Added a very basic go to previous/next position feature. If you press enter on an internal link and it moves your cursor, that position will now be remembered, and can be navigated to with alt+left/right arrows.
* Added an elements list! Currently it only shows a tree of all the headings in your document or a list of links, but there are plans to expand it in the future.
* Added an option to start Paperback in maximized mode by default.
* Fixed links in some Epub documents not working properly.
* Fixed parsing Epub TOCs containing relative paths.
* Fixed some epub documents not showing a title or author.
* Fixed the titles of some epub chapters not showing up properly in the TOC dialog.
* Fixed you not being able to use the space bar to activate the OK/cancel buttons in the TOC dialog.
* Improved the handling of headings in Word documents.
* You will now get spoken feedback if the recent documents list is empty when you try to bring up the dialog.

### Version 0.6.0
* A new option to show the go menu in a far more compact form has been added to the options dialog, checked by default.
* Added an option to make navigation by structural elements wrap.
* Added an option to the tools menu to open the containing folder of the currently focused document.
* Added a quite simple, but very effective, updating system.
* Added a basic sleep timer feature, accessible with Ctrl+Shift+S.
* Added support for parsing FB2 ebooks!
* Added support for parsing OpenDocument presentations!
* Added support for parsing OpenDocument Text files!
* Bookmarks can now be made to bookmark an entire line, or to mark only some specified text. If you have no selection active when placing a bookmark, the behavior is like pre-0.6, and it'll mark the entire line. However, if you select some text, only that text will be included in the bookmark.
* Bookmarks can now have optional text notes attached to them! Navigate between bookmarks containing notes with N and Shift+N, or pop up the bookmarks dialog with all bookmarks, only notes, or only non-notes selected with specific hotkeys.
* Bookmarks in the bookmarks dialog will no longer have an annoying "bookmark x" prefix.
* Epub books containing HTML content pretending to be XML will now be handled properly.
* Fixed loading large Markdown documents.
* Fixed pressing space in the table of contents tree view activating the OK button.
* Fixed whitespace handling at the beginning of pre tags in both HTML and XHTML documents.
* Fixed the text control not regaining focus sometimes when returning to Paperback's window.
* Fixed the text field in the go to percent dialog not updating the slider's value.
* Fixed the rendering of custom HTML IDs in Markdown documents.
* HTML inside Markdown code blocks will now be rendered properly.
* If loading a book with a command line parameter while an existing Paperback instance is running, you'll no longer get an error if loading your document takes more than 5 seconds.
* If running Paperback as administrator, the configuration will now be properly loaded and saved.
* It is now possible to delete a bookmark directly from within the bookmarks dialog.
* It is now possible to import and export your bookmarks and reading position for a particular document. The generated file is named after the file with a .paperback extension. If such a file is found in the same directory as a file while loading it, it will be automatically loaded. Otherwise, you can manually import them using an item in the tools menu.
* Links inside documents are now fully supported! Use k and shift+k to move forward and backward through them, and press enter to open/activate one.
* Many internal refactors, making the app faster and the binary smaller.
* Markdown content is now preprocessed in order to be CommonMark compliant before rendering.
* Navigation by lists and their items is now fully supported! Use L and Shift+L to go by lists themselves, and I and Shift+I to go through list items.
* Numpad delete now works to remove documents from the tab bar in addition to normal delete.
* Paperback can now optionally minimize to your system tray! This option is off by default, but turning it on will make the minimize option in the system menu put Paperback in your tray, able to be restored by clicking on the spawned icon.
* Paperback is now fully translatable! The list of languages it supports is currently fairly small, but it's constantly growing!
* Paperback now has an official website, at [paperback.dev](https://paperback.dev)!
* PPTX documents will now show a basic table of contents, containing all of the slides.
* The full path to the opened document will now be shown in the document info dialog.
* The installer now includes an option to view the readme in your browser after installation.
* The recent documents list has been dramatically expanded! Instead of simply showing you the last 10 documents you opened, it'll now show you a customizable number, with the rest of the documents you've ever opened being accessible through a small dialog.
* Various small improvements to the parsers across the board, including putting a blank line between slides in PPTX presentations, fixing the newline handling inside of paragraphs in word documents, and adding bullet points to list items.

### Version 0.5.0
* Added Microsoft Word document support!
* Added support for PowerPoint presentations!
* Fixed certain menu items not being disabled with no documents open.
* Fixed the orientation of the go to percent slider.
* Fixed the table of contents in Epub books with URL-encoded file paths and/or fragment IDs.
* Fixed whitespace being stripped from XHTML headings in weird ways.
* Fixed whitespace handling inside of nested pre tags in HTML documents.
* HTML and Markdown documents now support the table of contents feature! When you load an HTML/Markdown document, Paperback will build its own table of contents out of the structure of the headings in your document, and it will show that to you in the ctrl+t dialog.
* HTML documents will now have the title as set in the title tag, if it exists. Otherwise, they'll continue to use the filename without the extension.
* Switched from UniversalSpeech to using a live region to report speech. This means no screen reader DLLs are shipped alongside the program anymore, and more screen readers will now be supported, such as Microsoft Narrator.
* Switched zip libraries to allow for opening a wider array of epub books.
* The dialog asking you if you want to open your document as plain text has been completely redone, and it now allows you to open your document as plain text, HTML, or Markdown.
* The go to percent dialog now includes a text field allowing you to manually input a percentage to jump to.
* The HTML parser will now recognize dd, dt, and dl as list elements.
* The table of contents in Epub books will once again be preserved exactly.
* The unicode non-breaking space is now considered when stripping blank lines.
* You will no longer be asked how you want to open an unrecognized file every single time you load it, only the first time.

### Version 0.4.1
* Added an optional start menu icon to the installer.
* The table of contents should now be cleaner in a few cases, for example if you have a child and parent item with the same text at the same position you'll now only see the parent item.
* Fixed the table of contents in certain CHM documents.
* Fixed the table of contents in Epub 3 books with absolute paths in them.
* CHM documents should now show their title as set in the metadata file.

### Version 0.4.0
* Added CHM file support!
* Added bookmark support! You can have as many bookmarks throughout as many documents as you like. You can jump forward and backward through them with b and shift+b, set one with control+shift+b, and bring up a dialog to jump to a specific bookmark with control+b.
* Added an installer alongside the portable zip file! The installer will install Paperback into your Program Files directory, and automatically set up file associations for you.
* Text files with BOMs should now be decoded properly, and the BOM will no longer be displayed at the beginning of the text either.
* Added far more information to the status bar. It'll now show you your current line, character, and reading percentage.
* HTML comments, as well as the contents of script and style tags, will no longer be shown in text output.
* If passing a relative path to Paperback on the command line, it will now resolve it properly.
* Percentage movement is now handled by its own slider-based dialog, accessible with control+shift+g.
* Documents without known titles or authors will now always have a default.
* The position saving logic is now much smarter and should only write to the disk when absolutely necessary.
* The document you had focused when you closed Paperback is now remembered across application restarts.
* Input into the go to line and go to page dialogs should now be sanitized more strictly.
* Fixed table of contents navigation in epub 3 books with relative paths in their manifests.

### Version 0.3.0
* Fixed the table of contents in epub books with URL-encoded manifests.
* Fixed heading navigation in HTML documents containing multi-byte Unicode characters.
* Fixed high CPU usage in documents with long titles due to a regression in wxWidgets.
* Fixed loading UTF-8 text files.
* Fixed nested TOC items in Epub books putting your cursor at the wrong position.
* Fixed a crash on application exit in certain cases.
* Added a checkbox in the options dialog to enable or disable word wrap!
* It is now possible to donate to Paperback's development, either through the new donate item in the help menu or through the sponsor this project link at the bottom of the GitHub repository's main page.
* Markdown documents will now always have a title, and Paperback should now be able to load virtually any Markdown file.
* PDF documents will now always have a title, even if the metadata is missing.
* Switched PDF libraries to the one used in Chromium, leading to far more reliable PDF parsing across the board.
* You can now only have one instance of Paperback running at a time. Running paperback.exe with a filename while it's already running will open that document in the already running instance.
* You can now press delete on a document in the tab control to close it.

### Version 0.2.1
* Added the total number of pages to the page label in the go to page dialog.
* Allow tabbing from the document content to your list of opened documents.
* Fixed the heading keystrokes sometimes opening recent documents if you had enough of them.
* Paperback will now remove unnecessary soft hyphens from text output.
* Fixed heading navigation sometimes putting you on the wrong character.

### Version 0.2.0
* Added markdown document support!
* Added PDF document support, including the ability to navigate between pages!
* Added keystrokes for navigating by headings in HTML content, including epub books and markdown documents. These keystrokes were designed to work similar to a screen reader.
* Fixed loading epubs with URL-encoded filenames in their manifests.
* Fixed loading epub 3 books with XHTML embedded inside of them.
* A message is now spoken if the document doesn't support a table of contents or sections, as opposed to the menu items being disabled.
* Added a recent documents menu! It currently stores your last 10 opened documents, and pressing enter on one will open it for reading.
* Completely rewrote the Find dialog, making it much simpler to use, while also adding a history of your last 25 searches and regular expression support!
* Previously opened documents are now remembered across application restarts. This is configurable through the new options item in the tools menu.
* Added shift+f1 to open the readme directly in Paperback itself.

### Version 0.1.0
* Initial release.
