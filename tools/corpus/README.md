# Real documents to test parsers on

Paperback reads formats that real programs have written badly for forty years, and test files made by hand don't show that. The script here downloads tens of thousands of real documents, or any part of them, so you can see what a parser change does to them.

The documents themselves aren't in this repository, because most of them belong to other people. The lists in `manifests` say where each one comes from and what its SHA-256 is. Everything goes into `corpus`, which Git ignores.

> [!WARNING]
> These files come from public sites, and nobody has checked that they are safe. Paperback only reads them, but don't open them in the programs they were made for.

## Download documents

You need Python 3.12 or later.

To download a small set with some of each format, run the following command:

```
python tools/corpus/fetch.py
```

To download more, choose by set, by format, or by path:

```
python tools/corpus/fetch.py --list
python tools/corpus/fetch.py --set braille
python tools/corpus/fetch.py --format brf
python tools/corpus/fetch.py --only 'braille/pef/*'
python tools/corpus/fetch.py --all
```

Add `--dry-run` to see how much a command would download. If you stop the script, run the same command again to carry on. It skips the files you already have.

Some files can't be had anymore, or have changed since they were listed. The script names them at the end and carries on without them.

## Where the documents come from

| Set | Documents | Source |
|---|---|---|
| `braille` | BRF, PEF and eBraille books | [Bristol Braille](https://github.com/Bristol-Braille/canute-ui) and [SBS](https://github.com/sbsdev/ebraille-sample-books) |
| `epub` | EPUB books | The [IDPF's EPUB 3 samples](https://github.com/IDPF/epub3-samples) |
| `os2` | OS/2 help and books | [Discmaster](https://discmaster.textfiles.com) |

Each document keeps its own license, and many have none that lets you share them. Use them for testing, and don't commit or upload them anywhere.

## Add documents

Add a line to a manifest, with the following columns separated by tabs:

- `path`: where the file goes in `corpus/wild`.
- `url`: a link that keeps giving the same file. On GitHub, use a commit rather than a branch.
- `member`: nothing, for now.
- `sha256` and `bytes`: the file's hash and size.

To make a document part of the small set, add its path to `starter.txt` too. Don't add a document that someone sent you privately or attached to a bug report, unless they agreed to that.
