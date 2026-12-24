"""Downloads real documents to test Paperback's parsers on, from the places the lists in `manifests` name. README.md says how to use it."""

import argparse
import collections
import csv
import fnmatch
import gzip
import hashlib
import http.client
import io
import os
import re
import shutil
import stat
import subprocess
import sys
import tarfile
import tempfile
import threading
import time
import urllib.error
import urllib.request
import zipfile
from concurrent.futures import ThreadPoolExecutor, wait
from pathlib import Path
from typing import NamedTuple
from urllib.parse import urlsplit

HERE = Path(__file__).resolve().parent
MANIFESTS = HERE / "manifests"
DESTINATION = HERE.parents[1] / "corpus" / "wild"
HEADERS = {"User-Agent": "corpus-fetch/1.0"}
ATTEMPTS = 6
# Connections at once, and seconds between requests. These two turn clients away when asked for more.
LIMITS = {"data.commoncrawl.org": (4, 0.35), "bugs.documentfoundation.org": (2, 2.0)}
DEFAULT_LIMIT = (4, 0.1)
NOT_FOUND = "it isn't in the archive"
SZDD = b"SZDD\x88\xf0\x27\x33"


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


def request(url, handle, headers=None, method="GET"):
	"""Passes the response to `handle`, again from the start when the connection fails or the site is busy."""
	for attempt in range(1, ATTEMPTS + 1):
		host_of(url).wait()
		try:
			extra = headers() if headers else {}
			with urllib.request.urlopen(urllib.request.Request(url, headers=HEADERS | extra, method=method), timeout=60) as response:
				return handle(response)
		except urllib.error.HTTPError as error:
			# Common Crawl says 403 when asked too fast; elsewhere that is an answer.
			is_busy = error.code in (408, 429) or error.code >= 500 or (error.code == 403 and "commoncrawl" in url)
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


def download_range(url, start, length):
	def body(response):
		if response.status != 206:
			raise Unavailable("the site doesn't send parts of files")
		return response.read()
	return request(url, body, lambda: {"Range": f"bytes={start}-{start + length - 1}"})


def size_of(url):
	return request(url, lambda response: int(response.headers.get("Content-Length") or 0), method="HEAD")


def download_to(url, path):
	"""Carries on from what is already at `path`, which can be most of a disc."""
	def done():
		return path.stat().st_size if path.exists() else 0
	total = size_of(url)
	def append(response):
		with path.open("ab" if response.status == 206 else "wb") as file:
			while chunk := response.read(1 << 20):
				pause(0)
				file.write(chunk)
		if done() < total:
			raise EOFError(f"the connection closed after {done()} of {total} bytes")
	if done() < total or not total:
		request(url, append, lambda: {"Range": f"bytes={done()}-"} if done() else {})


class RemoteFile(io.RawIOBase):
	"""A file on a site, read a part at a time, so a few documents can come out of a large zip without all of it."""

	def __init__(self, url, size):
		self.url, self.size = url, size
		self.position = self.start = 0
		self.window = b""

	def readable(self):
		return True

	def seekable(self):
		return True

	def tell(self):
		return self.position

	def seek(self, offset, whence=os.SEEK_SET):
		self.position = offset + {os.SEEK_SET: 0, os.SEEK_CUR: self.position, os.SEEK_END: self.size}[whence]
		return self.position

	def load(self, start, length):
		self.start, self.window = start, download_range(self.url, start, min(length, self.size - start))

	def readinto(self, buffer):
		if self.position >= self.size:
			return 0
		if not self.start <= self.position < self.start + len(self.window):
			self.load(self.position, max(len(buffer), 1 << 16))
		offset = self.position - self.start
		chunk = self.window[offset : offset + len(buffer)]
		buffer[: len(chunk)] = chunk
		self.position += len(chunk)
		return len(chunk)


def from_zip(url, entries, scratch):
	size = size_of(url)
	if not size or sum(entry.size for entry in entries) * 3 > size:
		local = scratch / "archive.zip"
		download_to(url, local)
		remote, file = None, local.open("rb")
	else:
		remote = RemoteFile(url, size)
		file = io.BufferedReader(remote, 1 << 16)
	with file, zipfile.ZipFile(file) as archive:
		names = set(archive.namelist())
		for entry in entries:
			if entry.member not in names:
				continue
			info = archive.getinfo(entry.member)
			if remote:
				# The local header repeats the name and can have more extra fields than the directory's copy.
				remote.load(info.header_offset, info.compress_size + len(info.filename.encode()) + 1024)
			yield entry, archive.read(info)


def from_deb(url, entries):
	"""A Debian package is an `ar` archive whose files are in the member called `data.tar`."""
	if sys.version_info < (3, 14):
		raise Unavailable("needs Python 3.14, to read Ubuntu's packages")
	package = download(url)
	position = len(b"!<arch>\n")
	while position < len(package):
		name = package[position : position + 16].decode().strip().rstrip("/")
		size = int(package[position + 48 : position + 58])
		position += 60
		if name.startswith("data.tar"):
			with tarfile.open(fileobj=io.BytesIO(package[position : position + size])) as files:
				names = set(files.getnames())
				for entry in entries:
					if f"./{entry.member}" in names:
						yield entry, files.extractfile(f"./{entry.member}").read()
		position += size + size % 2


def from_disc(url, entries, scratch):
	program = seven_zip()
	disc = scratch / "disc.iso"
	download_to(url, disc)
	yield from unpack(program, disc, {entry.member: entry for entry in entries}, scratch, only_wanted=True)


def unpack(program, archive, wanted, scratch, only_wanted=False):
	"""The files `wanted` names by their paths in `archive`, where `!/` goes into an archive inside it. Nothing extracted is ever run."""
	nested = collections.defaultdict(dict)
	for path, entry in wanted.items():
		# Only after an extension, because Windows 95 has a folder called `Plus!`.
		outer, inner = re.fullmatch(r"(.*?\.\w+)!/(.*)|(.*)", path).group(1, 2)
		nested[outer or path][inner] = entry
	folder = Path(tempfile.mkdtemp(dir=scratch))
	command = [program, "x", "-y", "-bso0", "-bsp0", "-bse0", "-p", f"-o{folder}", str(archive)]
	if only_wanted:
		names = scratch / "wanted.txt"
		names.write_text("\n".join(nested), encoding="utf-8")
		command += ["-scsUTF-8", f"@{names}"]
	# An old archive with one damaged file still gives up the others, so what matters is which files came out.
	subprocess.run(command, stdin=subprocess.DEVNULL, stderr=subprocess.DEVNULL, check=False)
	try:
		for outer, inside in nested.items():
			file = folder / outer
			if None in inside and file.is_file():
				yield inside.pop(None), file.read_bytes()
			if inside and file.is_file():
				yield from unpack(program, file, inside, scratch)
	finally:
		remove(folder)


def remove(folder):
	def writable(retry, path, _):
		# Files off a CD are read-only, which on Windows keeps them from being deleted.
		try:
			os.chmod(path, stat.S_IWRITE)
			retry(path)
		except OSError:
			pass
	shutil.rmtree(folder, onexc=writable)


def seven_zip():
	found = next(filter(None, map(shutil.which, ("7zz", "7z"))), None)
	if not found and os.name == "nt":
		found = shutil.which("7z", path=os.path.expandvars(r"%ProgramFiles%\7-Zip"))
	if not found:
		raise Unavailable("needs 7-Zip, from https://7-zip.org")
	return found


def from_crawl(url, entry):
	"""One record of a Common Crawl archive: the crawler's headers, the site's, and then the document."""
	start, length = map(int, entry.member.split("+"))
	record = gzip.decompress(download_range(url, start, length))
	crawl_headers, _, response = record.partition(b"\r\n\r\n")
	size = next(int(line.split(b":")[1]) for line in crawl_headers.split(b"\r\n") if line.lower().startswith(b"content-length:"))
	return response[:size].partition(b"\r\n\r\n")[2]


def documents(url, entries, scratch):
	if url.endswith(".warc.gz"):
		for entry in entries:
			yield entry, from_crawl(url, entry)
	elif not entries[0].member:
		body = download(url)
		for entry in entries:
			yield entry, body
	elif url.endswith(".deb"):
		yield from from_deb(url, entries)
	elif url.lower().endswith(".zip"):
		yield from from_zip(url, entries, scratch)
	else:
		yield from from_disc(url, entries, scratch)


def expand_szdd(data):
	"""Undoes MS-DOS `COMPRESS`, which installers left their files in."""
	size = int.from_bytes(data[10:14], "little")
	window, at = bytearray(b" " * 4096), 4096 - 16
	out, position = bytearray(), 14
	while position < len(data) and len(out) < size:
		flags = data[position]
		position += 1
		for bit in range(8):
			if position >= len(data) or len(out) >= size:
				break
			if flags >> bit & 1:
				run = data[position : position + 1]
				position += 1
				out += run
				window[at] = run[0]
				at = (at + 1) % 4096
			else:
				low, high = data[position : position + 2].ljust(2, b"\0")
				position += 2
				source = low | (high & 0xF0) << 4
				for step in range((high & 0x0F) + 3):
					byte = window[(source + step) % 4096]
					out.append(byte)
					window[at] = byte
					at = (at + 1) % 4096
	return bytes(out[:size])


def digest(data):
	return hashlib.sha256(data).hexdigest()


def expanded(data, sha256):
	"""Some files were collected as they were, and some once they had been decompressed."""
	if digest(data) != sha256:
		if data.startswith(SZDD):
			return expand_szdd(data)
		if data.startswith(b"\x1f\x8b"):
			return gzip.decompress(data)
	return data


def is_right(entry, data):
	"""A file that its site rebuilds has no hash listed, so all there is to tell is whether an error page came instead."""
	if entry.sha256:
		return digest(data) == entry.sha256
	return entry.path.endswith("html") or not data[:200].lstrip().lower().startswith((b"<!doctype html", b"<html"))


def save(entry, data, options):
	if entry.sha256:
		data = expanded(data, entry.sha256)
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
	scratch = Path(tempfile.mkdtemp(prefix="corpus-", dir=options.scratch))
	try:
		for entry, data in documents(url, entries, scratch):
			try:
				save(entry, data, options)
				del missing[entry]
			except Exception as error:
				missing[entry] = str(error)
	except Exception as error:
		# Whatever is wrong with one source, the others can still be had.
		missing = {entry: str(error) if why == NOT_FOUND else why for entry, why in missing.items()}
	finally:
		remove(scratch)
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
	parser.add_argument("--only", action="append", default=[], metavar="PATTERN", help="only files whose path matches, such as 'archive/hlp/cica92__*'")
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
	discs = {entry.url for entry in wanted if entry.member and urlsplit(entry.url).hostname == "archive.org"}
	if discs:
		print(f"Some are on {len(discs)} CDs, which are downloaded whole, at up to 750 MB each, and deleted again.", flush=True)
	if options.dry_run or not wanted:
		return 0
	options.scratch = options.to / ".fetching"
	options.scratch.mkdir(parents=True, exist_ok=True)
	missing = fetch_all(wanted, options)
	if not any(options.scratch.iterdir()):
		options.scratch.rmdir()
	for entry, why in sorted(missing.items()):
		print(f"missing: {entry.path}: {why}")
	print(f"Downloaded {len(wanted) - len(missing):,} files to {options.to}. {len(missing):,} couldn't be had.")
	return 0


if __name__ == "__main__":
	try:
		sys.exit(main())
	except KeyboardInterrupt:
		sys.exit("Stopped. Run the same command again to carry on.")
