# Paperback - version 1.3

## Introduction

Paperback opens ebooks, documents, and audiobooks, in more than thirty formats. Each one gets its own tab, and you move around, search, and bookmark them all with the same commands. Paperback can also read to you out loud, and scan paper and turn it into text. It works fully with screen readers, and if you read by sight, you can change the font, colors, and spacing.

I made it because I needed a different app for everything I read. In college, my professors sent out PowerPoint and Word files, my PDFs opened in a web browser, and my own books were mostly EPUBs, which needed yet another app. I'm blind, so that was also a different set of commands to learn each time. One summer I sat down to hack on something better for a couple of days, and it turned into the reader I wanted. If a book doesn't open right in it, [send it to me](https://paperback.dev/support), and I'll fix it.

## Getting started

### Installing Paperback

Get Paperback from [paperback.dev/downloads](https://paperback.dev/downloads). It's free on Windows 10 and later, macOS 15 and later, and most Linux systems.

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

## Scanning and OCR

OCR turns a picture of text into text you can read. Paperback uses the OCR built into Windows and macOS, which reads the languages you've added in your system settings. On Linux, install Tesseract and its language packages from your package manager.

### Scanned PDFs

Some PDFs are only pictures of their pages. Paperback shows "[Image only. Press enter to OCR.]" on each one, and pressing `Enter` there reads that page.

To read them all, press `Ctrl+Shift+O` for Batch OCR and choose OCR. You can give it a range of pages instead. It skips pages that already have text, unless you check "Include text pages too". To stop it, press `Ctrl+Shift+O` again.

Some PDFs have text that's nonsense, usually from bad OCR done by somebody else. `Ctrl+Shift+R` reads the page you're on again and replaces what was there. It works in comic books too.

Paperback saves the text it recognizes, and it's still there the next time you open the document.

### Text in pictures

Press `Enter` on a picture to read any text in it. If the picture is also a link, `Enter` follows the link, and the context menu (`Shift+F10`) has the command for reading it. The same menu saves the picture to a file.

### Scanning paper

File > Scan Document scans paper with your scanner and opens it as a document. Paperback speaks each step, and the scanner's own window never opens.

Any scanner that works in your system's own scanning app should work here, including network ones. On Linux, install `sane-utils`, and `sane-airscan` for network scanners.

The first time, Paperback looks for scanners and lists them. After that it uses the one you used last. Find Other Scanners looks again. You can choose:

* Source: the flatbed, or one or both sides of each sheet in the document feeder.
* Color: grayscale or color. OCR reads both equally well, and grayscale files are a third of the size.
* Resolution: 300 DPI is best for OCR.
* Skip blank pages: this is for the document feeder, and it's off to begin with. A page with only a faint signature on it can look blank.

Paperback remembers these for each scanner.

### Using the flatbed

Put a page face down on the glass and choose Scan. Paperback reads it, opens it as a document, and tells you what it got, such as "Page 1: 245 words." The focus is then on Scan Next Page, under the text. Put the next page down and press `Enter`, or press `Shift+Tab` to read what you have so far.

If a page looks blank, it's probably the wrong side up. Turn it over and choose Rescan, or choose Skip to leave it out. If a page has very little text, or its text runs off the edge, it probably isn't straight, and Paperback offers Rescan for that too.

### Using the document feeder

Load your pages and choose Scan. The document opens once the first page has been read, and you can start reading while the rest are scanned. New pages are added at the end and don't move you. When the feeder is empty, Paperback says how many pages it scanned and which ones had problems. To add more, load them, press `Tab` to get to Scan More under the text, and press `Enter`. Stop is in the same place while pages are being scanned.

Pages that were upside down or sideways are turned the right way up, from the flatbed or the feeder.

With "Skip blank pages" on, a page with ink on it is always kept, even when OCR can't read it. Photos and handwriting stay in. Without it, blank pages are kept, and Paperback tells you which ones they were.

You can't save or close a scan until its last page has been read.

### Adding pages later

Any document you scanned with Paperback has a Scan More button under its text, even one you saved and opened again. You can keep a whole pile of mail in one document this way. Pages added to a saved scan are saved as they're scanned.

File > Scan More Pages does the same from anywhere in the document. It has no shortcut until you give it one with Customize Keyboard Shortcuts, on the General tab of Settings.

### Saving a scan

File > Save Scan As, or Save under the text, saves a comic book archive (`.cbz`) of the pages, with their text inside. Paperback opens it on any computer without running OCR again, and other comic book readers show the pages.

You can also save a PDF, or a JPEG of each page, to print or send to somebody. Those have only the pictures and not the text, so Paperback still treats the scan as unsaved. For only the text, use File > Export.

Paperback asks before it closes a scan you haven't saved. If you quit with one open, or Paperback crashes, the scan is still there the next time you start it.

## Braille books

Paperback opens BRF, PEF, eBraille, and BES files, and braille books from BARD, and turns them back into print. They work with speech, Find, and everything else, like any other book.

English BRF files don't say whether they're in EBAE or UEB, so Paperback works it out from the text. If it gets a book wrong, choose the right one from View > Braille Code. For other languages, choose the code under "Braille code of BRF and PEF books" on the Documents tab of Settings. eBraille and BARD books say which code they're in.

Japanese books come back as kana, because braille doesn't record the kanji.

If you read on a braille display, turn on "Keep braille books in braille, for reading on a braille display" on the Documents tab. You then get the braille as it was written.

## Changing how books look

These are all on the Appearance tab of Settings:

* Font, with its size and color. Choose Font opens your system's font window.
* Background color. Use Paper Color gives you a warm off-white, or a warm near-black if your text is light.
* Word wrap, which you can also turn on and off with `Ctrl+Alt+W`.
* Limit line length keeps lines to about the number of characters you choose, from 20 to 200. It needs word wrap on. Your screen reader reads the shorter lines too.
* Line, paragraph, and letter spacing.
* Text alignment.

`F11` (`Control+Cmd+F` on macOS) is full screen.

## Changing how documents are read

### PDFs that read out of order

A PDF can store its text in any order, and some put the second column in the middle of the first. Open View > Page Layout and try these:

* Automatic follows the order the PDF gives, and joins its lines into paragraphs. This is the default.
* By Columns ignores that order and works out the columns from where the text is on the page.
* By Columns, Every Line Apart does the same, without joining lines. It's good for poetry and code.
* Every Line Apart, in the Document's Order follows the PDF's order without joining lines.

Paperback remembers your choice for that document. To change it for all of them, use the Documents tab of Settings. XPS files work the same way.

Paperback also takes out headers and footers that repeat on every page. If that removes something you wanted, turn off "Remove repeated page headers and footers" on the Documents tab.

### Text files full of the wrong letters

An old text file may not say which character encoding it uses, and Paperback sometimes guesses wrong. Choose the right one from View > Reopen with Encoding, and Paperback remembers it for that file. This works for plain text, HTML, Markdown, and reStructuredText.

### Blank lines in text files

Where a TXT or RTF file has several blank lines in a row, Paperback shows one. To have none at all, turn on "Remove blank lines from TXT and RTF documents" on the Documents tab. Leave it off for books whose lines are broken at a fixed width, such as Project Gutenberg's, where a blank line is what ends a paragraph.

### Math

"Show math as" on the Documents tab of Settings chooses how formulas are written in the text: AsciiMath (`x^2 + 1/2`), plain words, Nemeth braille, or Unified English Braille. Read aloud always says them in words. `Enter` on a formula opens it for your screen reader's own math commands.

Paperback reads text between dollar signs in Markdown as math. If your files use dollar signs for prices, turn that off on the same tab.

### Links, pictures, and tables

These are on the Documents tab too:

* "Mark links in the text" is what makes your screen reader say "link". It's on to begin with, on Windows and macOS.
* "Hide images and figures" takes pictures and their descriptions out of the text. Scanned pages and comics keep theirs.
* "Render tables inline" puts a table's text in the document. Turn it off to have a link to each table instead.

### Books with more than one version

Some EPUB books hold more than one version of the same text, such as the original and a translation. `F8` goes to the next version, and `Shift+F8` to the previous one. You stay at the passage you were reading, and Paperback says which version it is.

`Ctrl+F8` (`Cmd+F8` on macOS) lists the versions. Uncheck one there, and `F8` passes over it in this book.

Paperback opens a book in the version that's marked for your language, or else in the first one. Once you've chosen a version, it opens the book in that one.

### Files that change, and files from the web

If a file changes while you have it open, Paperback reads it again and keeps your place. You can turn that off on the General tab of Settings, and press `F5` to do it yourself.

`Ctrl+L` (`Cmd+Option+O` on macOS) opens a document from a web link. `F5` downloads it again. When Paperback starts, it downloads the ones you had open again if they were 2 MB or smaller.

### The original document

`Ctrl+Shift+V` opens what you're reading in Web View, a small browser window. `Escape` closes it. `Ctrl+U` opens the document's source in a new tab.

## Exporting

`Ctrl+E` exports the document as plain text. File > Export also has HTML and Markdown, which keep headings, links, and lists. Tools > Export Selection exports only the text you've selected, in any of the three.

File > Export > Export to Braille makes a BRF file, for an embosser or a braille display. Choose the braille code, how many cells fit on a line, and how many lines fit on a page. Next time, Paperback starts from what you chose last. If the code has no braille for many of the document's letters, as when you export a Russian book in an English code, Paperback asks before it exports. Braille books keep the braille they came in, so for those you only choose the page size.

File > Export > Export to eBraille makes an eBraille book, which also has the document's headings, links, tables, and page numbers, and leaves the page size to whatever you read it on. An eBraille book has to say what it is, so you're asked for its title, its author, its copyright year, and who is making the braille. Paperback fills in what the document says, and remembers who made the last one. If you're exporting only part of a book, uncheck "This is the whole book". If the braille book you're exporting already says which code it's in, you aren't asked for one.

To convert a lot of files at once, use [pb](#pb-the-command-line-tool).

## Scribe for Documents

Scribe for Documents is Pneuma Solutions' online service for making documents accessible. It reads scanned pages and describes pictures. You need an account, and each page you convert uses one of your Scribe pages. Paperback works with it on Windows and macOS.

### Signing in

Choose Sign In on the Scribe tab of Settings, sign in with your browser, and come back to Paperback. The tab then shows how many pages you have left, and has your account's settings for new conversions, such as language, voice, and braille table. They're shared with the Scribe website.

### Converting a document

Services > Scribe > Convert Document converts the open document, or another one you choose. Paperback tells you how many pages it will use before it starts. If you don't have enough, Scribe converts a free preview of the first few.

You can start reading while the rest is being converted. For a PDF, the status bar shows how much is done.

### Your Scribe documents

Services > Scribe > My Documents lists everything in your account. You can open a document, move it to the trash, or save it as EPUB, Word, PDF, HTML, braille, DAISY, MP3, or MOBI. Making the file can take a while. If you cancel, Scribe keeps working on it, and choosing Save As again picks it up.

A conversion stays in your Scribe account, and Paperback doesn't keep a copy. Save it as a file if you want to keep your place and bookmarks in it. Scribe deletes documents in the trash for good after 7 days.

## iPhone, iPad, and Android

Paperback is on the App Store for iPhone and iPad (iOS 17 and later) and on Google Play for Android (7 and later). It opens the same formats as on a computer.

### Opening a book

Tap Open Book, or open a file from another app and choose Paperback. If you don't have a book handy, Try a Sample Book opens an illustrated *Alice's Adventures in Wonderland*.

Long-press Open Book, or use its screen reader actions, to import and export `.paperback` files. Recent Documents is there too on iOS, and Android has a command for opening a web link.

Android also has a file browser of its own, which you can turn on in Settings. It needs the All Files Access permission, and opens big files without copying them first.

### Listen and Read

The switch under the tabs has two choices. In Read, you read the text with your screen reader, or by sight. In Listen, Paperback reads to you, and carries on in the background and with the screen locked. Audiobooks play their own recording in Listen.

Listen shows the chapter you're in and a Book progress slider, which moves through the book a percent at a time. On Android, Show Chapter Progress adds how far you are through the chapter.

### The reading bar

The bar at the bottom of the screen has:

* What to move by, such as paragraph, heading, or page. Swipe up or down on it to change it.
* Previous, play, and next.
* The speech rate. Swipe up or down to change it.

You can also swipe up or down on the play button to move. If you do that all the time, turn on "Hide previous and next buttons" in Settings. "Swipe up moves forward" changes which way the swipes go.

### Bookmarks and notes

The bookmark button at the top bookmarks your paragraph, or removes the bookmark it has. In an audiobook with no text, it keeps the exact time. Long-press it, or use its screen reader actions, to write a note or open the list of bookmarks.

In Read, every paragraph has screen reader actions for its bookmark and note. On iOS, VoiceOver's rotor has Bookmarks as well. In Listen, a paragraph's note is shown under it, and you tap it to edit it.

Swipe on a bookmark in the list on iOS, or long-press it on Android, to edit its note or delete it. Screen reader actions do the same.

Once a book has bookmarks, you can move by them on the reading bar.

### Versions of a book

You can switch between the versions of a book that has more than one. You stay at the passage you were reading.

* To choose from a list, pick Versions in More Options. Tap Edit there to turn a version off. Flicks and swipes then pass over it in this book, but you can still choose it from the list.
* In Listen, the version is just above the Book progress slider. Swipe up or down on it to change it, or double-tap it for the list.
* In Read on iOS, flick left with three fingers for the next version, and right for the previous one. VoiceOver says which version it is.

### More Options

This menu has everything else:

* Table of Contents opens at the chapter you're reading.
* Versions lists the versions of a book that has more than one.
* Elements lists the document's headings or links.
* Find works as it does on a computer. After a search in Listen, you can also move by matches on the reading bar. Paperback stops after reading a match, unless you turn off "Stop reading after search matches" in Settings.
* Go To jumps to a line, page, or percentage.
* Recent Documents lists everything you've opened. If you've moved a file, use Locate to find it again.
* Document Info has the title, the author, your progress, and word counts.
* Export saves the document as plain text, HTML, Markdown, braille, or eBraille. The two braille formats ask the same questions as [on a computer](#exporting), and Search helps you find a braille code in the list.
* Sleep Timer stops reading after the time you choose. Open it again to see how long is left, or to cancel it.
* Speech for This Book, on iOS, gives this book its own voice, rate, or pitch.
* Reopen with Encoding, on Android, fixes text files with the wrong letters.

To close every document on iOS, long-press any tab. On Android, Close All is in this menu.

### Settings on phones

Voices, speech rate, pitch, the pause between paragraphs, and the speech dictionary are under text to speech. Android has a choice of speech engine there too.

Readability has the text size, spacing, alignment, a serif font, high contrast text, and Paper Page, a warm background that's on to begin with. iOS can also be set to light or dark.

You can also change the page layout of PDFs, how math is written, and whether to hide pictures. These work the way they do [on a computer](#changing-how-documents-are-read).

### Keyboards and headsets

If you connect a keyboard, the letters for moving around and the shortcuts for bookmarks, Find, Go To, the table of contents, and the sleep timer are the same as on a computer. Use `Cmd` in place of `Ctrl` on iOS. `Space` plays and pauses. `F8` and `Shift+F8` go to the next and previous version of a book, and on Android `Ctrl+F8` lists the versions. On iOS, the letters only work with VoiceOver's single-letter Quick Nav off.

On Android, press the button on your headset once to play or pause, twice to go forward, and three times to go back.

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

## Keyboard shortcuts

You can change all of these with Customize Keyboard Shortcuts, on the General tab of Settings. On a Mac, use `Cmd` for `Ctrl`, except where a different key is given.

Punctuation is named after the keys on a US keyboard. On another layout, press the key in the same place. On a Hungarian keyboard, for example, the key labelled `é` works as `;`.

One shortcut works from any program on Windows and Linux: `Ctrl+Alt+P` shows or hides Paperback. You can change it on the System-Wide tab of Customize Keyboard Shortcuts.

### File

* `Ctrl+O`: Open a document.
* `Ctrl+L` (`Cmd+Option+O` on macOS): Open a document from a web link.
* `Ctrl+F4` (`Cmd+W` on macOS): Close the document.
* `Ctrl+Shift+F4` (`Cmd+Shift+W` on macOS): Close all documents.
* `Ctrl+Shift+T`: Reopen the last document you closed.
* `Ctrl+R`: List every document you've opened.
* `Ctrl+Shift+C`: Show the file in its folder.
* `Ctrl+E`: Export to plain text.
* `Ctrl+Shift+E`: Export bookmarks, notes, and reading position to a `.paperback` file.
* `Ctrl+Shift+I`: Import a `.paperback` file.
* `Ctrl+Alt+E`: Export bookmarks and notes as text or HTML.
* `Ctrl+Q`: Exit.

Scan Document, Save Scan As, and exporting to HTML, Markdown, braille, and eBraille don't have shortcuts until you give them some.

### Edit

* `Ctrl+F`: Find.
* `F3` (`Cmd+G` on macOS): Find next.
* `Shift+F3` (`Cmd+Shift+G` on macOS): Find previous.
* `F6`: Select more: word, sentence, line, paragraph, page, then the whole document. macOS and Linux skip the line.
* `Shift+F6`: Select less.
* `Ctrl+F6`: Read what's selected.
* `Alt+F9` (`Cmd+F9` on macOS): Mark the start of a selection.
* `Alt+F10` (`Cmd+F10` on macOS): Copy from the mark to the cursor.
* `Alt+Shift+F9` (`Cmd+Shift+F9` on macOS): Jump back to the mark.

### View

* `F5`: Reload the document.
* `F8` / `Shift+F8`: Next or previous version of a book that holds more than one.
* `Ctrl+F8` (`Cmd+F8` on macOS): List the versions of the book.
* `Ctrl+Alt+W`: Turn word wrap on or off.
* `F11` (`Control+Cmd+F` on macOS): Full screen.
* `Ctrl+Shift+V`: Open in Web View.
* `Ctrl+U`: View the source.

### Go

Add `Shift` to the letters and numbers to go to the previous one.

* `Ctrl+T`: Table of contents.
* `F7`: Elements list.
* `Ctrl+G` (`Cmd+L` on macOS): Go to a line.
* `Ctrl+Shift+G` (`Cmd+Shift+L` on macOS): Go to a percentage.
* `Ctrl+P`: Go to a page.
* `=`: Say how far through the document you are, and the page or time.
* `Alt+Left` (`Cmd+[` on macOS): Go back.
* `Alt+Right` (`Cmd+]` on macOS): Go forward.
* `[` and `]`: Previous and next section.
* `H`: Next heading.
* `1` to `6`: Next heading at that level.
* `P`: Next page.
* `K`: Next link.
* `L`: Next list.
* `I`: Next list item.
* `T`: Next table.
* `G`: Next image.
* `F`: Next figure.
* `M`: Next formula.
* `S`: Next separator.
* `,`: Go past the end of a list or table. `Shift+,` goes to its start.

### Bookmarks

* `Ctrl+Shift+B`: Add or remove a bookmark.
* `Ctrl+Shift+N`: Add or edit a note.
* `Ctrl+Shift+W` (`Control+Shift+W` on macOS): Read the note in its own window.
* `B` and `Shift+B`: Next and previous bookmark.
* `N` and `Shift+N`: Next and previous note.
* `Ctrl+B`: List bookmarks and notes.
* `Ctrl+Alt+B`: List only bookmarks.
* `Ctrl+Alt+M`: List only notes.
* `/`: Set your temporary bookmark.
* `\`: Go to your temporary bookmark.

### Audio

* `Ctrl+Space` (`Control+Space` on macOS): Play or pause.
* `'` and `;`: Skip forward and back.
* `Shift+'` and `Shift+;`: Skip by more or less each time.
* `Ctrl+Shift+.` and `Ctrl+Shift+,`: Faster and slower.
* `Ctrl+'` and `Ctrl+;`: Louder and quieter.
* `Ctrl+J`: Go to a time in an audiobook.
* `Shift+=`: Say how far through the chapter you are, and how much is left.

### Tools and Help

* `Ctrl+W` (`Control+W` on macOS): Word count and reading time, for the selection if there is one.
* `Ctrl+I`: Document info.
* `Ctrl+Shift+O`: Batch OCR.
* `Ctrl+Shift+R`: Recognize the current page with OCR.
* `Ctrl+Shift+S`: Set or cancel the sleep timer.
* `Ctrl+,`: Settings.
* `F1`: Open this manual in your browser.
* `Shift+F1`: Open this manual in Paperback.
* `Ctrl+Shift+U`: Check for updates.
* `Ctrl+D`: Donate.
* `Ctrl+F1`: About Paperback.

### Tabs and the document

* `Ctrl+Tab` and `Ctrl+Shift+Tab`: Next and previous document.
* `Ctrl+1` to `Ctrl+9`: Go to one of the first nine documents.
* `Delete`, on the row of tabs: Close that document.
* `Enter` or `Space`: Follow a link, or open a table or formula.
* `Enter` on a scanned page or a picture: Read its text with OCR.
* `Shift+F10`: Open the context menu.

## Settings

Press `Ctrl+,` for Settings. On macOS, changes apply as you make them. Everywhere else, they apply when you press OK.

### General

* "Restore previously opened documents on startup" is on to begin with.
* "Automatically reload changed documents" is on to begin with.
* "Number of recent documents to show" is how many are in the Recent Documents menu. Show All, in that menu, always has all of them.
* "Start maximized" opens Paperback's window at full size.
* "Minimize to system tray" is for Windows.
* "Check for updates on startup", and how long to wait before asking again if you say no.
* "Language" is the language Paperback itself is in.
* Customize Keyboard Shortcuts.

### Reading

* "Show compact Go menu" puts the commands for headings, links, and so on in submenus. Turn it off to have them all in one long menu.
* "Wrap navigation" starts again from the other end when there are no more headings, links, and so on.
* "Move to start of line" puts the cursor at the start of each line you arrow to. It's for Windows.
* "Highlight found text" selects what Find finds.
* "Expand selection from original cursor position" makes each press of `F6` start from where the cursor was, and not from what's already selected.
* "Reading speed (words per minute)" is for the reading time in Word Count.

### Audio

The [Listening](#listening) chapter covers the voices and the speech dictionary.

* "Bookmark and note sounds" chooses when they play.
* "Sync caret to audio playback" moves the cursor along with the narration.
* "Audio seek amount" is how far `'` and `;` skip in audiobooks.
* "Seeking past the end of a chapter continues into the next".

### Appearance and Documents

See [Changing how books look](#changing-how-books-look), [Changing how documents are read](#changing-how-documents-are-read), and [Braille books](#braille-books).

### Scribe

See [Scribe for Documents](#scribe-for-documents). This tab is on Windows and macOS.

### Advanced

* "Update Channel" can be Stable or Dev. Dev gives you every change as soon as I make it, bugs included.
* "Log Level" is how much Paperback writes in its log. Leave it on Debug, because that's what helps me fix a problem you report.

## pb, the command line tool

`pb` converts any document Paperback can open to plain text, HTML, Markdown, or braille. It comes with Paperback. On Windows, the installer can add it to your `PATH`. On Linux, the setup dialog does it.

This shows a book as text:

```
pb book.epub
```

This converts every PDF in a folder to Markdown, and puts the results in a folder called `out`:

```
pb *.pdf --format markdown --output-dir out
```

This translates a book to braille, for an embosser or a braille display:

```
pb book.epub --format brf --output book.brf
```

This makes an eBraille book, which has headings, links, and page numbers as well as the braille. It has to say who made the braille and when the book was copyrighted:

```
pb book.epub --format ebraille --producer "Your Name" --copyright-date 2004 --output book.ebrl
```

These are the options you're most likely to want, and `pb --help` has the rest:

* `-f` or `--format`: `text`, `html`, `markdown`, `brf`, or `ebraille`.
* `-o` or `--output`: The file to write, for one document.
* `--output-dir`: The folder to write to, for several.
* `--force`: Replace files that are already there.
* `--files-from`: Convert the documents listed in a file.
* `--pages`, `--lines`, or `--percent`: Convert only part, such as `--pages 5-10,55`.
* `--ocr-image-pages`: Read scanned pages with OCR.
* `--layout`: How to read PDF pages: `automatic`, `columns`, `lines`, or `drawn-lines`.
* `--braille-table`: The braille table to use, if you don't want Unified English Braille grade 2. `pb --list-braille-tables` lists them.
* `--cells-per-line` and `--lines-per-page`: The size of a page of braille, which is 40 by 25 unless you change it. `--cells-per-line 0` puts each paragraph on one line, for a braille display that wraps lines itself.
* `--title` and `--author`: What an eBraille book is called and who wrote it, if the document doesn't say or has it wrong.
* `--incomplete`: Say that an eBraille book holds only part of the original.
* `--metadata`: Show the title, author, and so on.
* `--password`: The document's password.
* `--no-prompt`: Never stop to ask for a password. This is for scripts.
* `--list-formats`: List every format `pb` can read.

You can give it web links too. Put quotes around a link with `?` or `&` in it.

## If something goes wrong

### Reporting a problem

Choose Report a Problem from the Help menu, and tell me what you were doing when it happened. It sends Paperback's log unless you uncheck "Include the log", and Preview shows you everything that will be sent. Add your email address if you'd like a reply. If Paperback crashes, it offers to do this the next time you start it.

You can also write to me from the [support page](https://paperback.dev/support). If a particular book is the problem, send it along if you can.

### JAWS and braille displays

If you use JAWS with a braille display, you may find that long paragraphs are cut off when you pan forward. The command that reads the current paragraph is affected too. This is a bug in JAWS's handling of the RICHEDIT50W text control, not something in Paperback itself, and one that took quite a while to surface a fix for given Vispero's enthusiasm for responding to issues with open source software.

The workaround came from the JAWS discussion group, after months of waiting. Edit `paperback.jcf` and set "Braille Presentation and Panning" to "Always use DOM if available". Turn on "Pan Text by Paragraph" as well, or your display stays on the same paragraph.

### JAWS doesn't say Paperback's messages

If JAWS says nothing when you press `H` in a document without headings, press `Insert+6` with Paperback open to get to Settings Center. Search for "notification" and check "Enable accessible notification events". This changes the setting only for Paperback.

### A file won't open

* If Paperback doesn't know what kind of file it is, it asks how you'd like to open it.
* If a document has a password, Paperback asks for it.
* Paperback can't open books with DRM, which includes most Kindle books.

### Updates

Paperback checks for updates when it starts. If you say no to one, it waits 12 hours before asking again. You can change that, or turn it off, on the General tab of Settings. Help > Check for Updates always checks.

## Supported languages

Paperback is in English and the languages below. If you'd like to add yours or improve one, read the [translation guide](https://paperback.dev/translations).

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
