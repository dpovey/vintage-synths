#!/usr/bin/env python3
"""May this branch become public? Looks at every commit that origin/main lacks, also at what a later commit takes out again: once pushed, all of it can be read.

  scripts/public.py [REF]                 the branch that is checked out, or REF. Ends with 1 if something doesn't belong
  scripts/public.py REF --since COMMIT    what COMMIT lacks, instead of origin/main
  scripts/public.py --text FILE           a text for the public, such as a pull request's, which isn't in a commit

It reads the added lines, names of files, messages, author, committer and the branch's name, for private words, keys and passwords, paths of somebody's computer and email addresses;
the message of an annotated tag too, if REF is one. It stops at files that hold keys by their name (.env, .p12, .pem), and at files whose kind or size main hasn't got in such a folder: scans, recordings, ROM data. A new kind that does belong is named in KINDS below.

The private words are in a file outside the repository, one to a line, named by SYNTH_PRIVATE_WORDS or `git config synth.privateWords`. Without it the check fails.
What it says names the commit, the file and the word's line in that file, never the word. It can't see into compressed files, and it doesn't read pictures.
Before each push: scripts/hooks/pre-push, for whoever wants it (cp scripts/hooks/pre-push "$(git rev-parse --git-path hooks)/").
"""
import argparse, collections, os, re, subprocess, sys
from pathlib import Path

PATHS = re.compile(rb"/Users/(?!Shared\b)\w|/home/(?!(?:runner|linuxbrew)\b)\w|/Volumes/\w|/private/(?:tmp|var)/|[A-Z]:\\Users\\\w|~/(?:src|\.claude|\.t3|\.codex)\b|\b192\.168\.\d+\.\d+\b", re.I)
# a website may have a page called home; only that is let through, so a folder behind a web address (?file=/…) is still found, and so is one on a computer by its number or its name at home
SITE = re.compile(rb"(https?://(?![\d.]+/)(?![\w.-]+\.(?:local|lan|home|internal|localdomain)/)[\w-]+(?:\.[\w-]+)+(?:/[\w.%-]+)*)/home/", re.I)
EMAIL = re.compile(rb"[\w.%+-]+@[\w-]+(?:\.[\w-]+)*\.[a-z]{2,}\b", re.I)
NOBODY = re.compile(rb"no-?reply@|@users\.noreply\.|@(?:[\w-]+\.)*example\.\w+$|^git@|@[23]x\.", re.I)
KEYS = re.compile(rb"-----BEGIN [A-Z0-9 ]*PRIVATE KEY|\bgh[pousr]_\w{20}|\bgithub_pat_\w{20}|\b(?:AKIA|ASIA)[0-9A-Z]{16}\b|\botpauth(?:-migration)?://[^\s\x22'`{}]*[?&](?:secret|data)=\w|=\s*[\x22']?otpauth(?:-migration)?://\w|\bsk-[\w-]{20}|\bxox[abprs]-\w{8}|\bAIza[\w-]{35}|\bglpat-[\w-]{20}|\bhf_[A-Za-z]{30}|\bnpm_\w{36}|\b[sr]k_(?:live|test)_\w{16}|\beyJ[\w-]{10,}\.eyJ[\w-]{10}")
# a name for a secret with a value: in quotes, or as in a shell or a settings file. What only names one ($SECRET, ${{ secrets.X }}, <yours>) has none
GIVEN = re.compile(rb"""(?:passw(?:or)?d|passphrase|secret|(?<!publickey)token|api[_-]?key|private[_-]?key|credentials?)[\w-]*["']?\s*(?::|=|=>)\s*(?:"(?![$<{(%])[^"\s]{6,}"|'(?![$<{(%])[^'\s]{6,}'|(?=[\w+/=.-]*\d)[\w+/=-][\w+/=.-]{7,}(?=\s|$))|\b[\w-]*(?:passw(?:or)?d|passphrase|secret|token|api[_-]?key)[\w-]*=[\w+/-]{6,}(?=\s|$)""", re.I)
# a password may have any sign and spaces; here the name says more surely that one follows
WORDS = re.compile(rb"""(?:passw(?:or)?d|passphrase)["']?\s*(?::|=|=>)\s*(?:"(?![$<{(%])[^"]{6,}"|'(?![$<{(%])[^']{6,}'|(?![$<{(%"'\[])(?=\S*\d)[^\s(){};,]{8,}(?=\s|$))|(?-i:\b[A-Z][A-Z0-9_]*_PASS)=["']?(?![$<{(%"'])[^\s(){};]{6,}|--(?:password|passphrase|token|secret|api-key)[ =](?![$<{(%"'\[\\-])(?=\S*[\d\W])\S{6,}|--(?:password|passphrase)[ =]["'](?![$<{(%])[^"']{6,}["']""", re.I)
KEY_FILES = re.compile(r"(?:.*/)?(?:\.env[^/]*|\.netrc|id_(?:rsa|dsa|ecdsa|ed25519)|[^/]*\.(?:p12|pfx|p8|pem|key|jks|keychain(?:-db)?|ppk))", re.I)
# (a file's path, its largest size) for kinds that main hasn't got in such a folder yet
KINDS = [(r"pedalboard/icon/icon\.icns", 400_000), (r"pedalboard/icon/icon\.(ico|res)", 40_000)]   # the board's own icon, made by scripts/icon.py from the drawing beside it
LICENCES = r"THIRD-PARTY\.txt|vendor/.*|(.*/)?(LICENSE|OFL)[^/]*"   # these name their authors
TEXT = 1_000_000   # bytes: no document or table is near that
MAGIC = [(b"\x89PNG", "png"), (b"\xff\xd8\xff", "jpg"), (b"GIF8", "gif"), (b"%PDF", "pdf"), (b"RIFF", "riff"), (b"FORM", "aiff"), (b"fLaC", "flac"), (b"ID3", "mp3"), (b"OggS", "ogg"), (b"II*\0", "tiff"), (b"MM\0*", "tiff"),
         (b"PK\3\4", "zip"), (b"\x1f\x8b", "gz"), (b"\xfd7zXZ", "xz"), (b"7z\xbc\xaf", "7z"), (b"\x7fELF", "program"), (b"\xcf\xfa\xed\xfe", "program"), (b"\xca\xfe\xba\xbe", "program"), (b"MZ", "program"), (b"\xf0", "sysex"), (b"MThd", "midi")]


def git(*words, **more):
    return subprocess.run(["git", "-c", "core.quotePath=false", *words], check=True, capture_output=True, **more).stdout


def private_words():
    named = os.environ.get("SYNTH_PRIVATE_WORDS") or subprocess.run(["git", "config", "--type=path", "synth.privateWords"], capture_output=True, text=True).stdout.strip()
    if not named or not Path(named).is_file():
        sys.exit("FAIL no list of private words: name the file in SYNTH_PRIVATE_WORDS or with git config synth.privateWords")
    words = [(n, w.strip().lower().encode()) for n, w in enumerate(Path(named).read_text().splitlines(), 1) if w.strip() and not w.startswith("#")]
    if not words:
        sys.exit("FAIL the list of private words is empty")
    return words


def kind(path, start):
    """What a file is, by its first bytes rather than its name; and whether it is text."""
    end = Path(path).suffix.lower()
    for bytes_, name in MAGIC:
        if start.startswith(bytes_):
            return f"{end} with {name}", False
    try:
        start.decode()
    except UnicodeDecodeError as e:
        if e.start < len(start) - 4:   # else the end cuts a letter
            return f"{end} with bytes", False
    return ("text", True) if b"\0" not in start else (f"{end} with bytes", False)


def folder(path):
    """plugins/monor82/sounds and plugins/polys78/sounds are the same kind of folder."""
    return re.sub(r"^(plugins|patches|learn|crates)/[^/]+", r"\1/*", str(Path(path).parent))


def blobs(ids):
    """Each blob's first bytes and size, one after the other."""
    p = subprocess.Popen(["git", "cat-file", "--batch"], stdin=subprocess.PIPE, stdout=subprocess.PIPE)
    for i in ids:
        p.stdin.write(i.encode() + b"\n")
        p.stdin.flush()
        size = int(p.stdout.readline().split()[2])
        start = p.stdout.read(min(size, 4096))
        for left in range(size - len(start), 0, -(1 << 20)):
            p.stdout.read(min(left, 1 << 20))
        p.stdout.read(1)
        yield start, size
    p.stdin.close()
    p.wait()


class Look:
    def __init__(self, words):
        self.words, self.found = words, {}

    def is_text(self, data):
        """By chance a picture's bytes look like an address, never like a longer word."""
        try:
            return not re.search(r"[\x00-\x08\x0e-\x1f\x7f]", data.decode())
        except UnicodeDecodeError:
            return False

    def names(self, data):
        """What is wrong with these bytes, without repeating them."""
        low = data.lower()
        if hit := [n for n, w in self.words if w in low]:
            yield f"a private word (line {hit[0]} of the list)"
        elif KEYS.search(data) or self.is_text(data) and (GIVEN.search(data) or WORDS.search(data)):
            yield "a key or a password"
        elif PATHS.search(SITE.sub(rb"\1/", data)):
            yield "a path or address of somebody's computer"
        if self.is_text(data) and any(not NOBODY.search(m) and m.lower() not in self.public for m in EMAIL.findall(data)):
            yield "an email address"

    def say(self, commit, where, what):
        self.found.setdefault((commit, where, what), None)

    def file(self, path):
        """A file's name as it may be shown."""
        return "a file whose name isn't shown" if any(self.names(path.encode())) else path

    def commits(self, since, ref):
        asked = [ref, "--not", since]
        fields = [f.split(b"\0") for f in git("log", "--format=%H%x00%an <%ae>%x00%cn <%ce>%x00%B%x01", *asked).split(b"\x01") if f.strip()]
        known = set(git("log", "--format=%an <%ae>%n%cn <%ce>", since).splitlines()) | {b"GitHub <noreply@github.com>"}
        for commit, author, committer, message in fields:
            commit = commit.strip().decode()[:10]
            for who, what in (author, "author"), (committer, "committer"):
                if who not in known:
                    self.say(commit, what, f"an {what} whom main doesn't have" if what[0] == "a" else f"a {what} whom main doesn't have")
            for what in self.names(message):
                self.say(commit, "message", what)
        for part in git("log", "--format=%x01%H", "--name-only", "-z", "--no-renames", "-c", *asked).split(b"\x01")[1:]:
            commit, *names = part.replace(b"\n", b"\0").split(b"\0")
            for name in filter(None, names):
                for what in self.names(name):
                    self.say(commit.decode()[:10], "the name of a file", what)
                if KEY_FILES.fullmatch(name.decode(errors="replace")):
                    self.say(commit.decode()[:10], self.file(name.decode(errors="replace")), "a kind of file that holds keys")
        # a tag with a message of its own is no commit, and is pushed as well
        while git("cat-file", "-t", ref).strip() == b"tag":
            head, _, message = git("cat-file", "tag", ref).partition(b"\n\n")
            who = re.search(rb"^tagger (.*>)", head, re.M)
            if who and who[1] not in known:
                self.say("tag", "tagger", "a tagger whom main doesn't have")
            for what in self.names(message):
                self.say("tag", "message", what)
            ref = re.match(rb"object (\w+)", head)[1].decode()
        self.lines(asked)
        self.kinds(since, ref)
        return len(fields)

    def lines(self, asked):
        """Every added line; in a merge, those that none of its parents has."""
        p = subprocess.Popen(["git", "-c", "core.quotePath=false", "log", "-p", "-U0", "-c", "--text", "--no-ext-diff", "--no-textconv", "--no-renames", "--no-color", "--src-prefix=a/", "--dst-prefix=b/", "--format=%x01%H", *asked], stdout=subprocess.PIPE)
        commit = path = ""
        left, parents, at = [], 1, 0
        for line in p.stdout:
            if any(left):   # inside a hunk, whatever the line looks like
                marks = line[:parents]
                if marks[:1] == b"\\":
                    continue
                for i in range(parents):
                    left[i] -= marks[i:i + 1] in (b" ", b"-") and not (marks[i:i + 1] == b" " and b"-" in marks)
                if b"-" not in marks:
                    left[-1] -= 1
                    if marks == b"+" * parents:
                        for what in self.names(line[parents:]):
                            if "email" in what and re.fullmatch(LICENCES, path):
                                continue
                            self.say(commit, f"{self.file(path)}:{at}", what)
                    at += 1
            elif line.startswith(b"\x01"):
                commit = line[1:11].decode()
            elif line.startswith(b"+++ "):
                path = line[4:].rstrip(b"\n\t").decode(errors="replace").strip('"').removeprefix("b/")
            elif m := re.match(rb"(@@+) (.*?) \1", line):
                ranges = [re.match(rb"[-+](\d+)(?:,(\d+))?", r) for r in m[2].split()]
                parents, at = len(ranges) - 1, int(ranges[-1][1])
                left = [int(r[2] or 1) for r in ranges]
        if p.wait():
            sys.exit("FAIL git log")

    def kinds(self, since, ref):
        """New files that aren't like those which main has in such a folder."""
        largest = collections.defaultdict(int)
        listed = [l.split(None, 4) for l in git("ls-tree", "-r", "-l", "--full-tree", since).decode().splitlines()]
        listed = [l for l in listed if l[1] == "blob"]
        for (_, _, _, size, path), (start, _) in zip(listed, blobs(l[2] for l in listed)):
            what, text = kind(path, start)
            if not text:
                largest[folder(path), what] = max(largest[folder(path), what], int(size))
        new = [l.split(" ", 1) for l in git("rev-list", "--objects", ref, "--not", since).decode().splitlines() if " " in l]
        types = git("cat-file", "--batch-check=%(objecttype)", input="".join(f"{i}\n" for i, _ in new).encode()).split()
        new = [n for n, t in zip(new, types) if t == b"blob"]
        for (blob, path), (start, size) in zip(new, blobs(i for i, _ in new)):
            what, text = kind(path, start)
            if any(re.fullmatch(p, path) and size <= most for p, most in KINDS):
                continue
            if text and size <= TEXT or not text and size <= 1.5 * largest.get((folder(path), what), 0):
                continue
            why = f"{size:,} bytes of text" if text else f"{size:,} bytes, larger than such files in main" if (folder(path), what) in largest else f"a kind of file that main has none of there ({what.strip()}, {size:,} bytes)"
            commits = git("log", "-m", "--format=%H", f"--find-object={blob}", ref, "--not", since).decode().split()
            self.say(commits[-1][:10] if commits else "?", self.file(path), why)


def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument("ref", nargs="?", default="HEAD")
    a.add_argument("--since", default="origin/main")
    a.add_argument("--name", help="the branch's name on GitHub, if it is another")
    a.add_argument("--text")
    a = a.parse_args()
    look = Look(private_words())
    # addresses that are public already: those of main's authors
    look.public = {m.lower() for m in EMAIL.findall(git("log", "--format=%ae %ce", a.since))}
    if a.text:
        for n, line in enumerate(Path(a.text).read_bytes().splitlines(), 1):
            for what in look.names(line):
                look.say("text", f"line {n}", what)
        said = "the text"
    else:
        name = a.name or git("rev-parse", "--abbrev-ref", a.ref).decode().strip()
        for what in look.names(name.encode()):
            look.say("branch", "its name", what)
        number = look.commits(a.since, a.ref)
        said = f"{number} commits that {a.since} lacks"
    for commit, where, what in look.found:
        print(f"FAIL {commit}  {where}: {what}")
    if look.found:
        sys.exit("not for the public as it is. What a later commit takes out stays in the history: make the branch again without it")
    print(f"ok   {said}: nothing private found, and no strange files")


if __name__ == "__main__":
    main()
