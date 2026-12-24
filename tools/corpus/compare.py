"""Says what a parser change did to the text of every document it touched: the words lost, the words gained, and the documents that no longer open.

Run the `corpus` example before the change and again after it, and then this. README.md has the commands.
"""

import argparse
import collections
import re
import sys
import unicodedata
from pathlib import Path

HERE = Path(__file__).resolve().parent
CORPUS = HERE.parents[1] / "corpus"
TAGS = re.compile(r"⟦[^⟧]*⟧|\[(?:Image|Figure)[^\]\n]*\]")
# Chinese, Japanese and Korean are counted by the character, since they put no spaces between words.
WORDS = re.compile(r"[\u3040-\u30ff\u3400-\u4dbf\u4e00-\u9fff\uac00-\ud7af\uf900-\ufaff]|[^\W_]+")


def words(text):
	return collections.Counter(WORDS.findall(unicodedata.normalize("NFKC", text).casefold()))


def snapshot_words(path):
	"""The words of a snapshot's text, or `None` if the document didn't open."""
	_, found, text = path.read_text(encoding="utf-8", errors="replace").partition("\ntext:\n")
	return words(TAGS.sub(" ", text)) if found else None


def sample(counter):
	return " ".join(word for word, _ in counter.most_common(8))


def main():
	parser = argparse.ArgumentParser(description="Says what a parser change did to the text of every document it touched.")
	parser.add_argument("folder", nargs="?", type=Path, default=CORPUS / "snapshots", help="the snapshots, or a folder of them; corpus/snapshots if left out")
	parser.add_argument("--show", type=int, default=25, metavar="N", help="how many of the most changed documents to list")
	options = parser.parse_args()
	sys.stdout.reconfigure(encoding="utf-8")
	rows, broken, fixed, unchanged = [], [], [], 0
	for new in sorted(options.folder.rglob("*.new")):
		name = new.relative_to(options.folder).with_suffix("").as_posix()
		before, after = snapshot_words(new.with_suffix("")), snapshot_words(new)
		if before is None and after is None:
			unchanged += 1
		elif after is None:
			broken.append(name)
		elif before is None:
			fixed.append(name)
		elif before == after:
			unchanged += 1
		else:
			rows.append((before - after, after - before, before.total(), name))
	rows.sort(key=lambda row: (row[0].total(), row[1].total()), reverse=True)
	for name in broken:
		print(f"no longer opens: {name}")
	for name in fixed:
		print(f"now opens: {name}")
	for lost, gained, total, name in rows[: options.show]:
		print(f"{name}: lost {lost.total():,} and gained {gained.total():,} of {total:,} words")
		if lost:
			print(f"  lost: {sample(lost)}")
		if gained:
			print(f"  gained: {sample(gained)}")
	if len(rows) > options.show:
		print(f"and {len(rows) - options.show:,} more; --show lists more of them")
	print(f"{len(broken):,} no longer open, {len(fixed):,} now open, {len(rows):,} have different words, {unchanged:,} differ only in order, headings, links or spacing.")
	return 1 if broken else 0


if __name__ == "__main__":
	sys.exit(main())
