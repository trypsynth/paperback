"""Downloads real documents to test Paperback's parsers on, from the places the lists in `manifests` name. README.md says how to use it."""

import argparse
import collections
import csv
import fnmatch
import hashlib
import http.client
import sys
import threading
import time
import urllib.error
import urllib.request
from concurrent.futures import ThreadPoolExecutor, wait
from pathlib import Path
from typing import NamedTuple
from urllib.parse import urlsplit

HERE = Path(__file__).resolve().parent
MANIFESTS = HERE / "manifests"
DESTINATION = HERE.parents[1] / "corpus" / "wild"
HEADERS = {"User-Agent": "corpus-fetch/1.0"}
ATTEMPTS = 6
# Connections at once, and seconds between requests. This one turns clients away when asked for more.
LIMITS = {"bugs.documentfoundation.org": (2, 2.0)}
DEFAULT_LIMIT = (4, 0.1)
NOT_FOUND = "it isn't in the archive"


class Entry(NamedTuple):
	path: str
	url: str
	member: str
	sha256: str
	size: int


class Unavailable(Exception):
	pass


class Host:
	"""Spaces out the requests to one site."""

	def __init__(self, name):
		self.connections, self.interval = LIMITS.get(name, DEFAULT_LIMIT)
		self.lock = threading.Lock()
		self.next = 0.0

	def wait(self):
		with self.lock:
			at = max(self.next, time.monotonic())
			self.next = at + self.interval
		pause(at - time.monotonic())


HOSTS = {}
HOSTS_LOCK = threading.Lock()
STOPPED = threading.Event()


def pause(seconds):
	if STOPPED.wait(max(0.0, seconds)):
		raise Unavailable("stopped")


def host_of(url):
	name = urlsplit(url).hostname
	with HOSTS_LOCK:
		return HOSTS.setdefault(name, Host(name))


def request(url, handle):
	"""Passes the response to `handle`, again from the start when the connection fails or the site is busy."""
	for attempt in range(1, ATTEMPTS + 1):
		host_of(url).wait()
		try:
			with urllib.request.urlopen(urllib.request.Request(url, headers=HEADERS), timeout=60) as response:
				return handle(response)
		except urllib.error.HTTPError as error:
			is_busy = error.code in (408, 429) or error.code >= 500
			if not is_busy or attempt == ATTEMPTS:
				raise Unavailable(f"HTTP {error.code}") from error
			delay = error.headers.get("Retry-After", "")
			pause(min(int(delay), 300) if delay.isdigit() else 2**attempt)
		except (OSError, EOFError, http.client.HTTPException) as error:
			if attempt == ATTEMPTS:
				raise Unavailable(str(error)) from error
			pause(2**attempt)


def download(url):
	return request(url, lambda response: response.read())


def documents(url, entries):
	body = download(url)
	for entry in entries:
		yield entry, body


def digest(data):
	return hashlib.sha256(data).hexdigest()


def is_right(entry, data):
	"""A file that its site rebuilds has no hash listed, so all there is to tell is whether an error page came instead."""
	if entry.sha256:
		return digest(data) == entry.sha256
	return entry.path.endswith("html") or not data[:200].lstrip().lower().startswith((b"<!doctype html", b"<html"))


def save(entry, data, options):
	if not is_right(entry, data):
		raise Unavailable("it has changed since it was listed")
	target = options.to / entry.path
	target.parent.mkdir(parents=True, exist_ok=True)
	partial = target.with_name(target.name + ".part")
	partial.write_bytes(data)
	partial.replace(target)


def fetch(url, entries, options):
	"""Returns why each file that couldn't be had couldn't."""
	missing = {entry: NOT_FOUND for entry in entries}
	try:
		for entry, data in documents(url, entries):
			try:
				save(entry, data, options)
				del missing[entry]
			except Exception as error:
				missing[entry] = str(error)
	except Exception as error:
		# Whatever is wrong with one source, the others can still be had.
		missing = {entry: str(error) if why == NOT_FOUND else why for entry, why in missing.items()}
	return missing


def fetch_all(entries, options):
	sources = collections.defaultdict(list)
	for entry in entries:
		sources[entry.url].append(entry)
	pools, jobs = {}, {}
	missing = {}
	done, reported = 0, time.monotonic()
	try:
		for url, wanted in sources.items():
			host = host_of(url)
			pool = pools.setdefault(host, ThreadPoolExecutor(host.connections))
			jobs[pool.submit(fetch, url, wanted, options)] = len(wanted)
		waiting = set(jobs)
		while waiting:
			# Without a timeout, Windows doesn't let Ctrl+C through until the wait is over.
			finished, waiting = wait(waiting, timeout=1)
			for job in finished:
				missing |= job.result()
				done += jobs[job]
			# A line now and then rather than a bar that redraws, which a screen reader would read out over and over.
			if finished and time.monotonic() - reported > 30:
				reported = time.monotonic()
				print(f"{done:,} of {len(entries):,} files", flush=True)
	except KeyboardInterrupt:
		STOPPED.set()
		raise
	finally:
		for pool in pools.values():
			pool.shutdown(cancel_futures=True)
	return missing


def read_manifests():
	sets = {}
	for path in sorted(MANIFESTS.glob("*.tsv")):
		with path.open(encoding="utf-8", newline="") as file:
			rows = csv.reader(file, delimiter="\t", quoting=csv.QUOTE_NONE)
			next(rows)
			sets[path.stem] = [Entry(name, url, member, sha256, int(size)) for name, url, member, sha256, size in rows]
	return sets


def chosen(sets, options):
	unknown = set(options.set) - set(sets)
	if unknown:
		sys.exit(f"There is no set called {', '.join(sorted(unknown))}. The sets are {', '.join(sets)}.")
	entries = [entry for name, rows in sets.items() if not options.set or name in options.set for entry in rows]
	if not (options.all or options.set or options.format or options.only):
		starter = set((HERE / "starter.txt").read_text(encoding="utf-8").splitlines())
		return [entry for entry in entries if entry.path in starter]
	if options.format:
		formats = tuple(f".{name.lower().lstrip('.')}" for name in options.format)
		entries = [entry for entry in entries if entry.path.lower().endswith(formats)]
	if options.only:
		entries = [entry for entry in entries if any(fnmatch.fnmatchcase(entry.path, pattern) for pattern in options.only)]
	return entries


def is_present(entry, options):
	path = options.to / entry.path
	return path.is_file() and (not entry.sha256 or path.stat().st_size == entry.size)


def megabytes(size):
	return f"{size / 1e6:,.0f} MB"


def list_sets(sets):
	for name, entries in sets.items():
		formats = collections.Counter(Path(entry.path).suffix.lstrip(".").lower() for entry in entries)
		most = ", ".join(f"{count:,} {suffix}" for suffix, count in formats.most_common(8))
		print(f"{name}: {len(entries):,} files, {megabytes(sum(entry.size for entry in entries))}. {most}")


def check(entries, options):
	present = [entry for entry in entries if (options.to / entry.path).is_file()]
	changed = [entry for entry in present if not is_right(entry, (options.to / entry.path).read_bytes())]
	for entry in changed:
		print(f"changed: {entry.path}")
	print(f"{len(entries):,} files listed: {len(present) - len(changed):,} are right, {len(changed):,} have changed, {len(entries) - len(present):,} aren't here.")
	return 1 if changed else 0


def main():
	parser = argparse.ArgumentParser(description="Downloads real documents to test Paperback's parsers on. With no options, a small set with some of every format it has.")
	parser.add_argument("--set", action="append", default=[], metavar="NAME", help="only this set; --list names them")
	parser.add_argument("--format", action="append", default=[], metavar="EXTENSION", help="only files with this extension, such as chm")
	parser.add_argument("--only", action="append", default=[], metavar="PATTERN", help="only files whose path matches, such as 'text/rst/linux/*'")
	parser.add_argument("--all", action="store_true", help="every file of every set")
	parser.add_argument("--list", action="store_true", help="list the sets and stop")
	parser.add_argument("--dry-run", action="store_true", help="say what would be downloaded and stop")
	parser.add_argument("--check", action="store_true", help="check the files already here against the list, and download nothing")
	parser.add_argument("--to", type=Path, default=DESTINATION, metavar="FOLDER", help="where to put them, instead of corpus/wild")
	options = parser.parse_args()
	sys.stdout.reconfigure(encoding="utf-8")
	sets = read_manifests()
	if options.list:
		list_sets(sets)
		return 0
	entries = chosen(sets, options)
	if options.check:
		return check(entries, options)
	wanted = [entry for entry in entries if not is_present(entry, options)]
	print(f"{len(entries):,} files chosen, {len(entries) - len(wanted):,} already here, {len(wanted):,} to download, {megabytes(sum(entry.size for entry in wanted))}.", flush=True)
	if options.dry_run or not wanted:
		return 0
	missing = fetch_all(wanted, options)
	for entry, why in sorted(missing.items()):
		print(f"missing: {entry.path}: {why}")
	print(f"Downloaded {len(wanted) - len(missing):,} files to {options.to}. {len(missing):,} couldn't be had.")
	return 0


if __name__ == "__main__":
	try:
		sys.exit(main())
	except KeyboardInterrupt:
		sys.exit("Stopped. Run the same command again to carry on.")
