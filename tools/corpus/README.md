# Real documents to test parsers on

Paperback reads formats that real programs have written badly for forty years, and test files made by hand don't show that. The script here downloads tens of thousands of real documents, or any part of them, so you can see what a parser change does to them.

The documents themselves aren't in this repository, because most of them belong to other people. The lists in `manifests` say where each one comes from and what its SHA-256 is. Everything goes into `corpus`, which Git ignores.

> [!WARNING]
> These files come from old shareware discs and the open web. Paperback only reads them, but don't open them in the programs they were made for. Antivirus software can delete a few of them.

## Download documents

You need Python 3.12 or later. The Ubuntu manual pages need Python 3.14, and the files from CDs need [7-Zip](https://7-zip.org).

To download a small set of about 230 MB, with some of almost every format, run the following command:

```
python tools/corpus/fetch.py
```

To download more, choose by set, by format, or by path:

```
python tools/corpus/fetch.py --list
python tools/corpus/fetch.py --set braille
python tools/corpus/fetch.py --format chm --format hlp
python tools/corpus/fetch.py --only 'text/rst/linux/*'
python tools/corpus/fetch.py --all
```

Add `--dry-run` to see how much a command would download. If you stop the script, run the same command again to carry on. It skips the files you already have.

Some files can't be had anymore, or have changed since they were listed. The script names them at the end and carries on without them.

## See what a parser change does

1. Before the change, record how Paperback reads the documents:

   ```
   cargo run -p paperback-core --release --example corpus -- corpus corpus/wild
   ```

2. Make the change, and run the same command again. A document that reads differently gets a `.new` file beside its snapshot in `corpus/snapshots`.

3. List the words that each document lost and gained:

   ```
   python tools/corpus/compare.py
   ```

4. If the differences are what you wanted, run the first command with `--bless` to make them the new snapshots.

To try one folder, give its path instead of `corpus/wild`, such as `corpus/wild/epub`.

## Find text that Paperback misses

`score.py` compares the snapshots with what other programs read, and lists the documents that differ the most:

```
python tools/corpus/score.py corpus/wild/epub
```

It uses whichever of these programs are on your `PATH`: [Pandoc](https://pandoc.org) for Word, OpenDocument, EPUB, FB2, HTML, Markdown and reStructuredText files, `pdftotext` from [Poppler](https://poppler.freedesktop.org) for PDFs, [calibre](https://calibre-ebook.com) for Kindle books and CHM files, and [LibreOffice](https://www.libreoffice.org) for RTF, older Word files and presentations. A low score is a reason to look, not a bug by itself, because the other program can be the one that's wrong.

## Where the documents come from

| Set | Documents | Source |
|---|---|---|
| `archive` | Windows help, Write, Word, RTF, CHM and text files | 25 shareware and magazine CDs from the 1990s and 2000s, on the [Internet Archive](https://archive.org) |
| `archive` | Comics and audiobooks | Public domain comics and [LibriVox](https://librivox.org) recordings, on the Internet Archive |
| `archive` | DAISY books | The [DAISY Consortium](https://daisy.org)'s samples and [Pipeline](https://github.com/daisy/pipeline-modules) tests |
| `braille` | BRF, PEF and eBraille books | [Bristol Braille](https://github.com/Bristol-Braille/canute-ui) and [SBS](https://github.com/sbsdev/ebraille-sample-books) |
| `commoncrawl` | Office documents, e-books, help files and more | Web pages' files that [Common Crawl](https://commoncrawl.org) recorded in 2017, 2021 and 2026 |
| `epub` | EPUB books | The [IDPF's EPUB 3 samples](https://github.com/IDPF/epub3-samples) |
| `office` | Word, PowerPoint, RTF, PDF, HTML and text files | [Govdocs1](https://digitalcorpora.org/corpora/file-corpora/files/), a collection of files from US government sites |
| `office` | Word, PowerPoint, RTF and OpenDocument files | Files attached to [LibreOffice bug reports](https://bugs.documentfoundation.org) |
| `os2` | OS/2 help and books | [Discmaster](https://discmaster.textfiles.com) |
| `text` | Kindle books, HTML and text | [Project Gutenberg](https://www.gutenberg.org) |
| `text` | Manual pages | Ubuntu 24.04 packages, FreeBSD and OpenBSD |
| `text` | Markdown and reStructuredText | The documentation of projects on GitHub |
| `text` | FB2 books | [az.lib.ru](http://az.lib.ru) and [Wolne Lektury](https://wolnelektury.pl) |

Each document keeps its own license, and many have none that lets you share them. Use them for testing, and don't commit or upload them anywhere.

## Add documents

Add a line to a manifest, with the following columns separated by tabs:

- `path`: where the file goes in `corpus/wild`.
- `url`: a link that keeps giving the same file. On GitHub, use a commit rather than a branch.
- `member`: for a file inside a zip, a Debian package or a CD, its path there, with `!/` between the path of an archive and a path inside it. For Common Crawl, the record's offset and length, with `+` between them. Otherwise, nothing.
- `sha256` and `bytes`: the file's hash and size. Leave the hash empty for a file that its site rebuilds, as Project Gutenberg does with most of its books.

To make a document part of the small set, add its path to `starter.txt` too. Don't add a document that someone sent you privately or attached to a bug report, unless they agreed to that.
