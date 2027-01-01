# Changelog

## Version 1.4

### Added

#### Books in Several Versions
* An EPUB that holds more than one version of its text, such as a novel and its translation, or a Bible in several, opens in the version for your language. `F8` and `Shift+F8` go to the next and previous version and keep you at the same passage, and `Ctrl+F8` (`Cmd+F8` on macOS) lists them all. Paperback remembers the version you choose, and your bookmarks and notes come along to each one.
* On iOS and Android, these books open in your phone's language.

#### Android
* A new look, in Paperback's own colors, with a warm Paper Page and a choice of serif font for book text.
* A Listen and Read switch under the tabs replaces the mode items in the menu. Listen shows the chapter and a larger passage, with a slider through the book.
* Read draws a book's pictures, with their descriptions as captions.
* With no book open, Paperback says what it does, and offers Open a Book and Try a Sample Book.

#### Math
* Show math as, in the Documents tab of Settings, and in Settings on iOS and Android, writes formulas as AsciiMath, plain words, Nemeth braille, or Unified English Braille. Read aloud always says them in words.
* On iOS and Android, tapping a formula, or the Show Formula action, opens it on its own.

#### Reading and Selecting
* `F6` selects more each time you press it: the word, sentence, line, paragraph, page, and then the whole document. `Shift+F6` goes back a step, and `Ctrl+F6` reads the selection. On macOS and Linux there is no line step.
* Tools > Export Selection saves only the text you've selected, as plain text, HTML, or Markdown.
* Limit line length, in the Appearance tab of Settings, keeps lines to about the number of characters you choose. Screen readers read the shorter lines too.
* Use Paper Color, in the background color setting, gives a warm page that suits your text color.
* Hide images and figures, in the Documents tab of Settings, and in Settings on iOS and Android, takes pictures and their descriptions out of the text.
* Remove blank lines from TXT and RTF documents, in the same places, takes out every blank line. Leave it off for books that mark paragraphs only with a blank line, such as Project Gutenberg's.
* On Windows and macOS, turning off "Mark links in the text", in the Documents tab of Settings, stops screen readers saying "link" as you read. You can still move to links and follow them.

#### Read Aloud
* On Windows, SAPI 4 synthesizers, such as Microsoft Sam, Mary and Mike, TruVoice, and IBM ViaVoice, read aloud. Once one is installed, SAPI 4 is an engine of its own in the Audio tab of Settings. If an old synthesizer crashes, your book stays open and reading goes on.
* On Windows, 32-bit SAPI 5 voices are listed with the others under SAPI 5. Each voice's name says whether it's 32-bit or 64-bit, and a check box hides the 32-bit voices that also have a 64-bit version.

#### Braille
* English braille books open in the code they're written in, EBAE or UEB. If Paperback gets one wrong, choose its code in View > Braille Code.
* Bold, italic, and underlining in braille books are shown, and kept in HTML and Markdown exports.

#### Scribe for Documents
* The status bar shows how much of a PDF has been converted.
* Save As, in My Documents, saves a converted document as an EPUB book, a Word document, a PDF, a web page, a braille file, a DAISY talking book, MP3 audio, or a MOBI book.

#### New Formats
* Kurzweil 1000 books (`.kes`), with their bookmarks, links, and notes. A book opens where Kurzweil 1000 left off the first time.
* Single FLAC, Ogg, Opus, WAV, AIFF, and M4A audio files, with the chapters in Opus, Ogg, and FLAC files.
* Braille files from Duxbury and MicroBraille (`.brl`).
* Word and OpenDocument templates, `.prc` books, and Calibre's `.htmlz`.

#### iOS
* The table of contents says how far into the book each chapter starts.
* Listen shows how far through the chapter you are, under the slider.

#### General
* A page layout that keeps every line apart in the PDF's own order, without looking for columns, so a table whose cells wrap over several lines keeps each cell together. It's in the Documents tab of Settings and in View > Page Layout, and the old setting that kept lines apart now carries over to it. `pb --layout drawn-lines` does the same.
* Reopen with Encoding, in the View menu, and in More options on iOS and Android, sets the character encoding of one text, HTML, Markdown, or reStructuredText document whose letters come out wrong. `pb --encoding` does the same, and `pb --list-encodings` lists the encodings.

#### pb
* `--lines` and `--percent` convert only part of a document, as `--pages` does.
* `--language` chooses which version of a book to convert, for one that holds versions in several languages.

### Changed
* Documents open in the background, so Paperback no longer freezes on a big one. A slow one shows a window with a Cancel button. At startup, the document you read last opens first.
* Changing a setting, or a file that changes on disk, no longer freezes Paperback while it reads your documents again.
* On macOS, Settings is a native preferences window. Each change applies as you make it, and you can leave the window open while you read.
* Dialog buttons say what they do, such as Go, Open, Save, or Start, instead of OK. On macOS, the Table of Contents has no buttons, and dialogs that only had a Close button have lost it: `Return` goes to an entry, and `Escape` closes.
* On Windows, menus show each shortcut as your keyboard layout has it.
* A shortcut that needs an open document says so when there is none, instead of doing nothing.
* Headings have more space above them, and the reading view has wider margins.
* Line drawings with no background are drawn light on a dark page, on Windows, macOS, and iOS.
* Several blank lines in a row in a TXT or RTF file are shown as one.
* Formulas are read faster, and more symbols are recognized.
* Text files in an older encoding, such as Windows-1250 or Windows-1251, are recognized more often when they're in the language Paperback or your system is set to.

### Fixed

#### General
* Bookmarks, notes, and your reading position stay on their words when a document's text changes, such as when the file is edited or a setting changes how it's read.
* A damaged document that used to close Paperback now only fails to open.
* Paperback no longer stays running after its window closes for an update while a dialog is open.
* Long PDFs with many pictures open much faster.

#### Documents
* Audible books in xHE-AAC, and some other Audible M4B files, play instead of staying silent.
* Markdown task lists say whether each item is checked.
* Markdown export writes real lists, with their nesting and numbers.
* Short words in some PDFs, such as those made with Ghostscript's `ps2pdf`, no longer run together.
* Windows help links that lead partway through a topic work.
* PDF pages read by columns: a superscript, such as the 2 in O(n²), stays in its line instead of being read on a line of its own, and a page number set beside the last line of text is taken out instead of being read mid-sentence.

#### macOS
* VoiceOver no longer makes Paperback stop responding in books with many links.
* Titles in the Table of Contents and Elements can no longer be edited by accident.

#### iOS and Android
* The table of contents shows a book's chapters right away when they're all under one entry.
* iOS: audio books sound better, both at normal speed and sped up.
* iOS: voices whose names looked the same, such as the Classic Voices, show their full names.

## Version 1.3

### Added

#### iOS
* A Listen and Read switch under the tabs replaces the mode items in the menu. Listen shows the chapter and a larger passage, with a slider through the book, and the reading bar's controls look like buttons.
* Read draws a book's pictures, with their descriptions as captions.
* Paperback's own colors, a warm Paper Page, and a choice of serif font for book text. On an iPad, lines keep a comfortable width.
* With no book open, Paperback says what it does, offers Open a Book, and offers Try a Sample Book, which opens an illustrated Alice's Adventures in Wonderland.

#### Scanning
* Save Scan As also saves a scan as JPEG images or a PDF. These keep the pictures only, not the recognized text.
* On Windows, Scan Document works with document cameras, such as Freedom Scientific's PEARL. Each press of Scan Next Page takes one picture, and the picture is brightened for OCR.

#### New Formats
* Japanese braille files from BES and the editors that write it (`.bes`, `.bet`), back-translated to kana, with the headings the transcriber marked.

#### General
* On Windows and macOS, pictures are drawn in the text, under the paragraph they belong to.
* On macOS, VoiceOver says "link" on the links in a document and lists them in its Links rotor, and clicking a link follows it, as `Enter` does.
* Kindle books bought from Amazon, and EPUB books locked by Adobe, Apple, or Readium LCP, say they're protected by DRM instead of failing as if they were broken.

### Changed
* The reading view has a new default look: word wrap, a larger font, bold headings, margins, and a gap between paragraphs.
* After you say No to an update, Paperback waits 12 hours before it asks again, instead of asking at every start. Choose 1 hour, 1 day, or the next start in the General tab of Settings. Check for Updates still always checks.
* iOS: More options is grouped, Recent Documents is in Open Book, Close All is in the tabs, and Word Count is gone from the menu. Document Info still shows the words.
* iOS: speech rate and pitch in Settings, and the reading bar's speed, are each one adjustable control for VoiceOver, and the progress slider says only its percentage.
* Linux: setup asks the same questions as the Windows installer, Paperback shows in Open with for every format it reads, and file managers now know braille, Info, OS/2, and Kindle files.

### Fixed
* Chinese and Japanese books count each character and kana as a word, so their word counts and reading times are no longer far too low.
* A zip of audio book parts made on a Mac no longer lists the Mac's hidden files as tracks, and opens much faster.
* iOS: long paragraphs are read to the end on iOS 27.2, instead of skipping to the next paragraph.
* iOS: the lock screen shows how far into an audio book you are and how long it runs.
* iOS: the books reopened at launch show as open in Recent Documents, each book is listed once, and a book in Paperback's own folder is found again after a reinstall.
* Linux: line and paragraph spacing work.

## Version 1.2

### Added

#### Scanning
* File > Scan Document scans paper from a flatbed or document feeder scanner, one side or both, through the system's own scanning support, network scanners included. Paperback says each step out loud, reads every page with OCR as it arrives, turns pages that went in upside down or sideways, and opens the scan as a document you can read, search, and export.
* Rescan replaces a page that came out badly, blank sides can be left out of two-sided scans, and Save Scan As keeps the scan, with its text, where you choose. A scan cut short by a crash is recovered up to its last complete page.

#### Read Aloud
* Read any document aloud, with OneCore or SAPI 5 voices on Windows and the system's own voices on macOS. `Ctrl+Space` starts and stops reading, the seek keys skip paragraphs, and the speed and volume keys work as they do for audio books.
* Choose the voice, rate, pitch, and pause between paragraphs in the Audio tab of Settings, try them with a sample button, and give one book its own voice.
* Reading starts at the caret, starts again wherever you move it, and moves the caret to each word as it's spoken.
* A speech dictionary, from the Audio tab of Settings, changes how words are read aloud: each rule replaces a word or a pattern, can match whole words only or be a regular expression, and can be turned on and off.

#### Braille
* Braille Ready Files (`.brf`) and PEF books open back-translated to print, in the braille code you choose in Settings.
* eBraille books (`.ebrl`) open in print when they carry it, and are otherwise back-translated with the braille code they name.
* NLS BARD braille books, from the zip or its `.bopf`, open as one book of all their volumes, in the braille code their package names.
* To read braille books on a braille display, a setting in the Documents tab of Settings keeps them in braille, as Unicode braille, so the screen reader shows the transcriber's braille instead of translating print back into braille. `pb --keep-braille` does the same.
* Braille files written in another country's braille ASCII, such as Norwegian, Danish, French, Spanish, Slovak, Czech, or Hungarian, are recognized.

#### Scribe for Documents
* Convert documents with Pneuma Solutions' Scribe for Documents, on Windows and macOS, from Services > Scribe > Convert Document, and start reading while the pages arrive. A conversion of the open document appears in its tab.
* Sign in to Scribe on the Scribe tab of Settings, where you can also see the pages you have left and set your account's conversion defaults.
* Services > Scribe > My Documents opens your earlier conversions again, or moves them to the trash.

#### New Formats
* XPS and OpenXPS documents.
* RAR archives and RAR comics (`.cbr`).
* GNU Info manuals, gzipped or split, with their menus, cross-references, and index.
* OS/2 help files and books (`.inf`, `.hlp`), with their pictures and links.
* PalmDOC books.
* `.shtml` pages, and EPUB books that aren't zipped, opened by their `.opf`.
* A zip of MP3 or M4B parts opens as one audio book.
* Qt help files (`.qch`), the documentation Qt Assistant and Qt Creator read, such as Qt's and CMake's own.
* QRead books (`.qrd`), the copies QRead saved of each book it opened, which open where QRead left off the first time.

#### Audio Books
* Go to Time (`Ctrl+J`) jumps to a time, such as `1:23:45` or `+5:00`.
* `=` also says how far into the book you are and how long it runs, and `Shift+=` says the same for the chapter, also in the Audio menu as Announce Chapter Time.
* Go to Percent plays from that point, not the start of the chapter it falls in.
* A headset's play, pause, and skip buttons control the book, and playback moves to a new default output device when it changes.

#### General
* Report a Problem, in the Help menu, sends a report of what went wrong, and is offered at the next start after Paperback closes unexpectedly.
* `Shift+=` in a text book says how far through the chapter you are and how many words are left.
* Pictures with an empty description in EPUB and HTML books show when they're big enough to be content, such as scanned letters and figures.
* Formulas inside links and table cells can be navigated to.
* HTML export keeps block quotes, figures, definition lists, asides, line breaks, superscripts, and subscripts.
* On Windows, screen readers say "link" on the links in a document as you read, and clicking a link follows it, as `Enter` does.
* A page layout setting for PDFs read out of order, in the Documents tab of Settings and for one document in View > Page Layout: by columns finds the columns from where the text sits instead of following the document, and can keep every line apart. It replaces the setting that kept lines apart. `pb --layout` does the same.

#### iOS and Android
* Go To has a Time mode for audio books, with `Cmd+J` on an iPad keyboard, and the playing screen shows how far in you are and how long the book runs.
* Each book remembers its navigation unit.
* Close All, in the More options menu, closes every open document.
* Bookmarks and notes, from a button in the reader's top bar: hold it, or use the screen reader's actions, to add a note or open the Bookmarks list. They are the same bookmarks the desktop keeps, so they travel in `.paperback` files, and the desktop's bookmark keys work with a keyboard.
* Tapping the progress under the read-aloud bar switches it to the chapter's: its name, percentage, and words left, or its times in an audio book.
* The page layout setting for PDFs read out of order is in Settings, and in the More options menu for one PDF or XPS document.
* Android has a speech dictionary, in Settings, and both apps now read their rules exactly as the desktop does. Rules saved on iOS move over the first time it opens.

#### pb
* pb is two to four times faster on most text formats, and converts as many documents at once as there are processors, or as many as `--jobs` says.
* `--braille-table` chooses a braille book's code, `--list-braille-tables` lists the codes, and `--version` says which pb it is.

### Changed
* Settings is split into six tabs, one for each kind of setting.
* PDFs, big CHM references, and MOBI books open faster.
* The Windows installer asks about less: Paperback shows in Open with for every format it reads, and setup only offers to make it the default app for EPUB books and PDFs. The Start Menu shortcut is now on by default.
* The Windows installer opens in your Windows display language when Paperback is translated into it, and asks which language to use when it isn't.

### Fixed

#### General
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

#### Documents
* Pages that use a table for their layout read as text, so Find, `Enter`, and headings work in them.
* Word lists that restart their numbering number the same every time, from their restart value.
* OpenDocument table rows inside header rows and row groups are no longer dropped.
* Nested lists in DTBook books keep their levels.
* Damaged MOBI files no longer crash.
* A man page that redirects to one that isn't installed says which page.
* Text files in a Central European or other national code page, and DOS text files, open with the right characters instead of symbols inside words.
* A contents entry whose anchor falls inside its title line, as after a drop cap, lands at the start of that line, and its heading reads as the line is written.
* Markdown export no longer writes empty bold or italic markers.

#### iOS and Android
* iOS: reading aloud no longer stops after the first paragraph on iOS 27.3.
* iOS: closing a downloaded book keeps it closed.
* Android: links, pictures, and tables are no longer placed wrongly after an emoji in the same line.
* Removing an open document from Recent Documents closes it, as on Windows.
* iOS: VoiceOver no longer offers Remove twice in Recent Documents, and Text Size and Paragraph Pause in Settings are each one adjustable control.

#### Linux
* The Linux build runs on Ubuntu 24.04, and other systems with its glibc, again.
* A file sent to a running copy opens at once.

## Version 1.1

### Added

#### General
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

#### New Formats
* Word for Windows 1 and 2, Word for DOS, Word for Mac 4 and 5, and the Unicode editions of Word 6 and 95.
* PowerPoint 95.
* Zipped FictionBook (`.fb2.zip`).
* DAISY 3 books that are only a DTBook in a zip, or only audio.

#### OCR
* OCR on Linux, through Tesseract.
* Recognize Current Page (`Ctrl+Shift+R`) reads the page you're on again, even if it has text.
* `Enter` on a picture reads its text.
* Recognized text follows the page's layout, and is remembered, so a scanned document opens with its text.
* Batch OCR can redo pages that have text, reads several pages at once, and stops when you close the document.

#### Audio Books
* Speeds up to 4x everywhere, remembered across sessions.
* Volume controls.

#### PDF Documents
* A new PDF engine: faster, uses every CPU core, and needs no pdfium library.
* Headings found in untagged pages, and better titles.
* A setting to keep repeated page headers and footers.

#### Other Documents
* Word: numbered and bulleted lists, footnotes, endnotes, comments, picture alt text, list navigation, and Word's own pages.
* OpenDocument: footnotes and comments after the text.
* Titles and authors from the document's metadata in Word, PowerPoint, OpenDocument, RTF, Markdown, and reStructuredText.
* Comics: title, writer, page types, and bookmarks from ComicInfo.xml.
* FB2: headings, a table of contents, and separate verse lines.
* Pictures in MOBI, KF8, and zipped DAISY books can be saved and read with OCR.
* Dollar-delimited math in Markdown.
* Sphinx directives in reStructuredText.
* Pictures with no description show as [Image].

#### iOS and Android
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

#### macOS
* A universal app, native on Intel and Apple silicon.
* pb is included in the app.

#### pb
* Convert by page, a whole folder, a list of files (`--files-from`), or a link.

### Changed
* The menu bar is reorganized into eight menus.
* The status bar says "Progress" instead of "Reading".
* Menu commands announce what they did, instead of being drowned out as the menu closes.
* Updates close Paperback normally and bring it back to the front.
* Huge text files open with a fraction of the memory, and the 4 GB limit is gone.
* MOBI, Word, and HTML conversion, Find All, and All Documents search are faster.
* The Windows executable is 3 MB smaller.

### Fixed

#### General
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

#### Documents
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

#### macOS
* Line-start navigation, keyboard activation, and copy announcements.
* VoiceOver's context menu command opens Paperback's own.
* Menu shortcuts are no longer announced over what they do.

#### iOS and Android
* iOS: launch no longer killed while restoring large books.
* iOS: reopens on the tab you were reading, closing a tab no longer reads the previous book, and Recent Documents keep their order.
* iOS: audio books are no longer extracted again at every launch.
* iOS: speech dictionary regex rules take `\1`.
* Android: reading aloud from password-protected documents.
* Android: Previous at the top no longer re-reads the first paragraph, and text mode no longer snaps its scroll.
* Android: less battery use while reading and paused.

## Version 1.0

1.0 is the first release on all five platforms: Windows, macOS, Linux, iOS, and Android, with the iOS and Android apps in the App Store and Google Play.

### Added

#### General
* Linux support, as an AppImage or a tar.gz, with desktop integration so documents open from your file manager.
* Mark the beginning of a selection with `Alt+F9`, copy everything from there to wherever you have got to with `Alt+F10`, and go back to the mark with `Alt+Shift+F9`, for copying a long span of text without shift-arrowing through it. All three are under Tools > Select and copy.
* The `=` shortcut now announces the page as well as the percentage, e.g. "15%, page 30", and stays as it was for documents with no page numbers.
* The About box now shows Paperback's license and every translator.
* A Ukrainian translation.

#### New Formats
* Comic book archives (`.cbz`).
* M4B audiobooks, split into their chapters.
* Manual pages, both `man` and BSD `mdoc`, gzipped or not.
* MP3 audiobooks, split into chapters when the file has them.
* reStructuredText documents.
* Windows Write (`.wri`) files.
* WinHelp (`.hlp`) files.
* Word 6 and Word 95 documents.

#### OCR
* Scanned PDF pages can now be recognized with the OCR built into Windows and macOS. Press `Enter` on a scanned page to recognize it, or use Batch OCR (`Ctrl+Shift+O`) for a range of pages.

#### Navigation
* MathML formulas in EPUB and HTML are rendered as AsciiMath using MathCAT. Use `M` or `Shift+M` to navigate formulas, then `Enter` or `Space` to open the original MathML in Formula View.
* A Find All button in the Find dialog, listing every line with a match so you can jump straight to the one you want.
* Tables, Lists, and Pages views in the elements list (`F7`).
* Go to Line, Go to Page, and Go to Percent now take `+n` and `-n` to move relative to where you are.
* EPUB, MOBI, and CHM books with no headings of their own now get heading navigation from their table of contents.
* KF8 (AZW3) books now support section navigation.
* EPUB pages that are only a picture now show a line for it, so you can land on them instead of skipping straight past.

#### Audio Books
* Playback speed controls, from half speed to three times as fast. Use `Ctrl+Shift+.` and `Ctrl+Shift+,`, or the Tools menu.
* Bookmarks and notes in audio-only books now remember the exact time you set them at.
* Next and previous position (`Alt+Left` and `Alt+Right`) now work in audio books.
* Progress through an audio book is now measured by its recording, so Go to Percent and the status bar match how far through it you really are.

#### Recent Documents
* A Clear Recent Documents item in the Recent Documents submenu.

#### PDF Documents
* A setting to keep every line of a PDF separate, rather than joining them into paragraphs.
* Images and figures in PDFs are now announced.
* PDFs that carry reading structure but tag none of their pictures now announce those pictures, rather than leaving them out of the book entirely.

#### Web View
* Any document can now be opened in the web view, not only EPUB, HTML, and Markdown.

#### Readability
* Headings are now drawn at a size that matches their level, and images and tables are set apart from the text around them.

#### pb
* `pb --list-formats` lists every format pb can read.
* pb now says which file it could not read, and why.

### Fixed

#### General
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

#### Navigation
* `Alt+Left` now goes back to where you jumped from, rather than to an older position.
* Bookmark sounds now only play when you move over a bookmark, not when you land on the line it is on.
* Closing the table of contents, the elements list, and the Go dialogs now takes you straight to the line you land on, rather than making you sit through the screen reader reading out the window again.
* Go to Line, Go to Page, and Go to Percent now refuse numbers outside the document instead of quietly going somewhere else.
* NVDA no longer cuts off the announcement when a document has no pages.
* Pressing OK in the table of contents without moving now goes to the entry that was already selected.
* The table of contents, the elements list, and the bookmarks list no longer lag or freeze on books with thousands of entries.
* Up and Down arrow now remember their column per document, instead of carrying it over when you switch tabs.

#### Audio Books
* Audio playback now uses `Control+Space` on macOS, since `Command+Space` belongs to Spotlight.

#### PDF Documents
* Fixed PDFs exported from Apple Pages reading as plain text, with none of the headings and lists they were written with.
* Fixed PDF paragraphs and headings splitting at every line, and words splitting apart at spaces.
* Fixed numbered PDF headings running together into one heading.
* Fixed PDFs whose structure tree leads to no text opening empty.
* Lines set in a monospaced font, like code, are no longer joined into paragraphs.
* Page headers and footers are no longer read out on every page of untagged PDFs.
* PDFs that tag their page headers and footers as ordinary text no longer repeat the title and the page number between two paragraphs on every page.
* PDFs now show their real title, rather than their file name.

#### MOBI/AZW3 Books
* Large MOBI books no longer run out of memory, and are no longer cut off after 20 MB.
* MOBI and AZW3 books now open much faster.
* Fixed MOBI books losing their chapter list.
* Fixed garbled text where MOBI books cross from one record to the next.

#### Web View
* The web view no longer loads the whole of a huge book at once.
* The web view now shows documents whole when the reader shows them whole, rather than only a slice of them.

#### Other Formats
* FictionBook (.fb2) books written in windows-1251, which is most of them, now open instead of failing to read at all.
* FictionBook books that use a namespace or an HTML entity they never declared now open, rather than being refused as broken.
* Books in legacy encodings now open much faster.
* Fixed some Chinese text files opening as garbled text.
* Password-protected OpenDocument files now ask for their password, rather than being reported as broken.
* Password-protected legacy PowerPoint files now open, and legacy PowerPoint slides no longer lose their text.
* Plain text files saved with an `.rtf` extension now open as text, rather than failing with an error.
* RTF control words no longer show up as text.

### iOS and Android

The iOS and Android apps open every format the desktop does, and include:

* Read aloud, with your choice of voice, rate, and pitch; a speech rate control right on the reading bar; and an optional pause between paragraphs.
* Playback of DAISY, M4B, and MP3 audio books, which keeps going in the background and from the lock screen.
* Navigation by headings, pages, links, tables, lists, and more from the reading bar, plus the table of contents and Find.
* A sleep timer, word count, and document export, plus a speech dictionary on iOS. On iOS, export goes through the share sheet, so a book can go to another app or to Files, in another format or exactly as it is.
* Text size, spacing, and high contrast text options.
* Keyboard shortcuts that match the desktop.

## Version 0.9.2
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

## Version 0.9.1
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

## Version 0.9.0

### Added

#### General
* A CLI tool, called pb, to quickly convert any of Paperback's supported formats to HTML, Markdown, or plain text.
* An option to reload documents that have been modified by other programs on disk.
* A View Source option to open a document's source in a new tab, useful for editing Markdown for example.
* Document text is now paginated, meaning you can load books with tens of millions of words in only a couple seconds now. Please report any weirdness found with this.

#### Platform Support
* ARM64 Windows support!
* Native macOS support!
* A full screen toggle.

#### All Documents Dialog
* A locate button to locate missing books that just changed their path.
* A status filter and status bar, so you can filter by document status and see how many documents are shown and selected.
* The `Ctrl+Shift+A` shortcut to deselect all documents.

#### Options and Readability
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

#### Navigation
* Support for navigating by container.
* An option to automatically move the cursor to the start of the line when navigating between lines, similar to browse mode in screen readers.
* The equals keyboard shortcut to announce your current percentage through a document.

#### Bookmarks
* Temporary bookmarks: you can have one per document, and they do persist. Use slash to set one and backslash to jump to it.

#### Word Count
* Estimated reading time in the word count dialog, as well as the ability to set your reading speed to make this metric actually useful.
* If a selection is active when you open the word count dialog, how many words you have selected will now be shown.

#### Keyboard Shortcuts
* The ability to customize every keyboard shortcut in the app through a simple dialog.
* A configurable keyboard shortcut to restore Paperback from the system tray.

#### Languages
* Dutch, Finnish, and Polish.

#### Export
* Expanded the export menu item to allow exporting to HTML and Markdown, in addition to plain text.

#### Updater
* A cancel button to the update-in-progress dialog.
* The updater now validates the downloaded file hasn't been tampered with.

#### Web View
* The webview is now opened at your current reading position.

#### DAISY Books
* Support for DAISY 2.0 books.
* Support for DAISY 2.02 audio playback.

#### Audio Books
* The ability to play audio books, currently supporting both DAISY audio (including DAISY audio + text) and zips of audio files.
* Keyboard shortcuts and menu items to play/pause narration, seek forward and backward, and adjust the seek amount.
* Options to sync the reading caret to audio playback, set the audio seek amount, and choose whether seeking past the end of a chapter continues into the next.

#### CHM Documents
* Support for lists, list items, figures, and images.

#### PowerPoint
* PowerPoint documents now support tables.

### Fixed

#### General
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

#### All Documents Dialog
* Escape not closing the Document Info and All Documents dialogs.
* The title bar not updating after closing a document from the all documents dialog.
* Readme.html will no longer be added to your all documents list when opened via Shift+F1.
* Removing documents from the recents dialog will now also close their active tab.
* Your search filter is now preserved after removing a document.

#### Navigation
* Page navigation announcing incorrect line text in some situations.
* Go to Line, Go to Page, and Go to Percent placing your cursor at the wrong position in large documents.
* Find and Find Next not respecting the loaded document window in large documents.

#### Bookmarks
* Bookmark/note sounds should now properly play exclusively when you navigate over a word containing one.

#### Readability
* Applying word wrap shooting you to the start of your document.

#### Web View
* The webview dialog not being resizable and popping up at a very small initial size.
* Images should now properly display in the embedded webview.

#### Updater
* The updater now properly shows the content of markdown code tags in release notes.

#### DAISY Books
* DAISY books showing incorrect info in the status bar.
* Loading DAISY books with bogus encoding declarations.

#### RTF Documents
* Parsing RTF documents with non-Latin characters in them.
* RTF `\pict` groups so embedded image data no longer leaks into the document text.

#### Mobi/AZW3 Books
* Filepos anchors in Mobi books splitting HTML tags and putting garbage in the book text.
* Links in legacy Mobi books.
* Majorly improved AZW3 parsing.

#### Word Documents
* Word documents with locale-specific style names not rendering their headings properly.

#### HTML/XHTML Documents
* dl, dt, and dd elements not producing line breaks in XHTML documents.

#### PDF Documents
* Paperback now falls back to plain text extraction for falsely-tagged PDFs.
* PDF documents containing control characters in their titles and/or bookmarks will no longer crash Paperback on open.

## Version 0.8.5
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

## Version 0.8.2
* Added page support to RTF documents!
* Fixed a bug where opening the webview in epubs containing external links would automatically activate them.
* Fixed a bug where the RTF parser wouldn't put a space between words in rare cases.
* Fixed paragraphs being split into multiple short lines in some PDF documents.
* PDF documents now have basic link and heading navigation support!
* RTF tabs and line feeds are now rendered exactly as they appear in the document.
* Switched back to the tried and true pdfium library for parsing PDF's, making PDF rendering much more reliable once again.

## Version 0.8.1
* Added Ctrl+Shift+T to reopen the last closed document.
* The All Documents dialog now supports selecting multiple documents to open at once.
* Fixed a few bugs with the RTF parser.
* Fixed file paths containing non-ASCII characters (such as Bosnian š, č, ć, ž) becoming corrupted when opening a file via a second Paperback instance.
* Fixed PDF text being read in the wrong order, and incorrect spacing around capitalized words.
* Fixed slow document loading when opening large files.
* Fixed the localization of the Yes/No buttons in confirmation dialogs.

## Version 0.8.0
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

## Version 0.7.0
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

## Version 0.6.1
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

## Version 0.6.0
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

## Version 0.5.0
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

## Version 0.4.1
* Added an optional start menu icon to the installer.
* The table of contents should now be cleaner in a few cases, for example if you have a child and parent item with the same text at the same position you'll now only see the parent item.
* Fixed the table of contents in certain CHM documents.
* Fixed the table of contents in Epub 3 books with absolute paths in them.
* CHM documents should now show their title as set in the metadata file.

## Version 0.4.0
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

## Version 0.3.0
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

## Version 0.2.1
* Added the total number of pages to the page label in the go to page dialog.
* Allow tabbing from the document content to your list of opened documents.
* Fixed the heading keystrokes sometimes opening recent documents if you had enough of them.
* Paperback will now remove unnecessary soft hyphens from text output.
* Fixed heading navigation sometimes putting you on the wrong character.

## Version 0.2.0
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

## Version 0.1.0
* Initial release.
