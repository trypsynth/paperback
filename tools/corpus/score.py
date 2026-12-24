"""Compares Paperback's reading of each document with another program's, to find text that Paperback loses or makes up.

A low score isn't always Paperback's fault: other programs leave out notes, read columns in another order, or get the encoding wrong. README.md has the commands.
"""

import argparse
import collections
import shutil
import subprocess
import sys
import tempfile
import threading
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from compare import CORPUS, snapshot_words, words

PANDOC = {"docx": "docx", "odt": "odt", "epub": "epub", "fb2": "fb2", "html": "html", "htm": "html", "md": "gfm", "rst": "rst"}
CALIBRE = ("mobi", "azw", "azw3", "chm")
# Pandoc reads RTF too, but takes every language for Western European.
LIBREOFFICE = ("doc", "wri", "fodt", "rtf")
SLIDES = ("ppt", "pptx", "odp", "fodp")
MINUTES = 3
PROFILES = tempfile.TemporaryDirectory(ignore_cleanup_errors=True)
WORKER = threading.local()


def run(*command):
	return subprocess.run(command, stdin=subprocess.DEVNULL, capture_output=True, timeout=MINUTES * 60, check=True).stdout


def office(source, kind, scratch):
	# LibreOffice hands a second copy's work to the first one that has its profile, so each thread has one. They take seconds to make.
	profile = getattr(WORKER, "profile", None) or Path(tempfile.mkdtemp(dir=PROFILES.name))
	WORKER.profile = None
	run("soffice", f"-env:UserInstallation={profile.as_uri()}", "--headless", "--convert-to", kind, "--outdir", str(scratch), str(source))
	WORKER.profile = profile
	return scratch / f"{source.stem}.{kind.partition(':')[0]}"


def pdf_text(source):
	return run("pdftotext", "-enc", "UTF-8", str(source), "-")


def reader_of(source):
	"""The program that reads this kind of document, and how to get its text."""
	kind = source.suffix.lstrip(".").lower()
	if kind in PANDOC:
		return "pandoc", lambda scratch: run("pandoc", "-f", PANDOC[kind], "-t", "plain", "--wrap=none", str(source))
	if kind == "pdf":
		return "pdftotext", lambda scratch: pdf_text(source)
	if kind in CALIBRE:
		def convert(scratch):
			run("ebook-convert", str(source), str(scratch / "book.txt"))
			return (scratch / "book.txt").read_bytes()
		return "ebook-convert", convert
	if kind in LIBREOFFICE:
		return "soffice", lambda scratch: office(source, "txt:Text (encoded):UTF8", scratch).read_bytes()
	if kind in SLIDES:
		return "soffice", lambda scratch: pdf_text(office(source, "pdf", scratch))
	return None, None


def reference(source, corpus):
	"""The other program's text, kept in `reference` so it is only asked once."""
	kept = corpus / "reference" / f"{source.relative_to(corpus).as_posix()}.txt"
	if not kept.exists():
		program, read = reader_of(source)
		if not program or not shutil.which(program):
			return None
		with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as scratch:
			try:
				text = read(Path(scratch))
			except (OSError, subprocess.SubprocessError):
				text = b""
		kept.parent.mkdir(parents=True, exist_ok=True)
		kept.write_bytes(text)
	return words(kept.read_text(encoding="utf-8", errors="replace"))


def score(source, corpus):
	relative = source.relative_to(corpus)
	# The corpus example names a PDF's snapshot without the extension, and every other one with it.
	name = relative.with_suffix(".txt") if source.suffix.lower() == ".pdf" else relative.with_name(f"{relative.name}.txt")
	snapshot = corpus / "snapshots" / name
	if not snapshot.exists():
		return None
	theirs = reference(source, corpus)
	if not theirs:
		return None
	ours = snapshot_words(snapshot) or collections.Counter()
	shared = (ours & theirs).total()
	return relative.as_posix(), ours.total(), theirs.total(), shared / theirs.total(), shared / max(ours.total(), 1)


def main():
	parser = argparse.ArgumentParser(description="Compares Paperback's reading of each document with another program's.")
	parser.add_argument("folder", nargs="*", type=Path, help="folders of documents to score; corpus/wild if left out")
	parser.add_argument("--corpus", type=Path, default=CORPUS, metavar="FOLDER", help="the folder the corpus example was given; corpus if left out")
	parser.add_argument("--jobs", type=int, default=4, metavar="N", help="how many documents to read at once")
	parser.add_argument("--show", type=int, default=25, metavar="N", help="how many of the lowest scores to list")
	options = parser.parse_args()
	sys.stdout.reconfigure(encoding="utf-8")
	corpus = options.corpus.resolve()
	sources = [path for folder in options.folder or [corpus / "wild"] for path in sorted(folder.resolve().rglob("*")) if path.is_file()]
	with ThreadPoolExecutor(options.jobs) as pool:
		rows = [row for row in pool.map(lambda source: score(source, corpus), sources) if row]
	with (corpus / "scores.tsv").open("w", encoding="utf-8", newline="\n") as file:
		file.write("path\twords\treference_words\trecall\tprecision\n")
		file.writelines(f"{path}\t{ours}\t{theirs}\t{recall:.3f}\t{precision:.3f}\n" for path, ours, theirs, recall, precision in rows)
	# In a few words, one missing is a low score that says nothing.
	telling = [row for row in rows if row[2] >= 50]
	for path, ours, theirs, recall, precision in sorted(telling, key=lambda row: min(row[3:]))[: options.show]:
		print(f"{path}: has {recall:.0%} of the other program's words, and {precision:.0%} of its own are in the other's. {ours:,} words against {theirs:,}")
	formats = collections.defaultdict(list)
	for row in telling:
		formats[Path(row[0]).suffix.lstrip(".").lower()].append(row)
	for name, group in sorted(formats.items()):
		print(f"{name}: {len(group):,} documents, recall {sum(row[3] for row in group) / len(group):.1%}, precision {sum(row[4] for row in group) / len(group):.1%}")
	print(f"Scored {len(rows):,} of {len(sources):,} files. The rest have no snapshot, or no program here that reads them.")
	return 0


if __name__ == "__main__":
	sys.exit(main())
