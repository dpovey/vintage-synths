#!/usr/bin/env python3
"""Make the website in target/site from the repository's own documents, pictures and recordings.

  site/build.py              the whole site; needs ffmpeg, cwebp from the webp package, and the synths for a browser from web/build.sh
  site/build.py --downloads  fetches the release's files from their public addresses and compares them with site/site.json
  site/build.py --check      only reads the sources and fills in the page: fails if a synth, a picture, a clip, a heading or the end of a link is missing

What comes from where: notes/website.md. What is only for the site is in site.json.
"""
import hashlib, html, json, math, os, re, runpy, shutil, subprocess, sys, tempfile, urllib.request
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from string import Template

os.chdir(Path(__file__).resolve().parent.parent)
sys.dont_write_bytecode = True
sys.path.insert(0, "scripts")
SITE = json.loads(Path("site/site.json").read_text())
REPO = SITE["repository"]
OUT = Path("target/site")
WEB = Path("target/web")   # from web/build.sh
LOGO = ("logo/logo-on-dark.png", "logo/logo-on-light.svg", "logo/logo-on-dark.svg", "app/icon/icon.svg")
WIDTHS = (640, 1280)
HERO_WIDTHS = (1280, 2400)
LOUDNESS, PEAK = -20, -1.5   # LUFS and dB
RATE, BLOCK = 48000, 256     # of scripts/auhost.m, which made the recordings
from anchors import anchors
from cores import AT_ONCE
events = runpy.run_path("scripts/synth")["events"]
esc = html.escape


def need(found, what):
    return found or sys.exit(f"FAIL site: {what}")


# ---- the documents ----

def link(to, page, here):
    """A link in the document `page`, as the site has it: to a heading that is on the site too, or to the repository."""
    if to.startswith(f"{REPO}/blob/main/"):   # as the release notes write them
        to = os.path.relpath(to.removeprefix(f"{REPO}/blob/main/"), Path(page).parent)
    if re.match(r"\w+:", to):
        return to
    file, _, head = to.partition("#")
    if not file and head in here:
        return "#" + head
    path = os.path.normpath(Path(page).parent / file) if file else page
    own = page.startswith("plugins/")   # a synth's page is a folder further down
    if m := re.fullmatch(r"plugins/(\w+)/README\.md", path):
        return ("../" if own else "") + f"{m[1]}/" + (f"#{head}" if head else "")
    if own and path.endswith(".m4a") and not path.endswith("-presets.m4a"):   # those have the song patches too
        return "#hear" if path in here else "../clips/" + Path(path).name
    return f"{REPO}/blob/main/{path}" + (f"#{head}" if head else "")


def inline(text, page, here=()):
    def one(m):
        if m[1]:
            return f"<code>{esc(m[1])}</code>"
        if m[2]:
            return f"<strong>{inline(m[2], page, here)}</strong>"
        if m[5]:
            return f"<em>{inline(m[5], page, here)}</em>"
        return f'<a href="{esc(link(m[4], page, here))}">{inline(m[3], page, here)}</a>'
    out, at = "", 0
    for m in re.finditer(r"`([^`]+)`|\*\*(.+?)\*\*|\[([^\]]+)\]\(([^)\s]+)\)|\*([^*\s][^*]*)\*", text):
        out, at = out + esc(text[at:m.start()], False) + one(m), m.end()
    return out + esc(text[at:], False)


def markdown(text, page, here=()):
    """Paragraphs, lists and small headings, all that the sections taken from the documents have."""
    out, kind = [], None
    # an item after an indented paragraph starts a block of its own
    for block in re.split(r"\n\s*\n|(?<=\n)(?=\d+\. )", text.strip()):
        block = block.rstrip()
        items = re.split(r"\n(?=- |\d+\. )", block)
        tag = "ul" if items[0].startswith("- ") else "ol" if re.match(r"\d+\. ", items[0]) else None
        if tag:
            if kind != tag:
                out.append(f"<{tag}>")
            elif out[-1] == f"</{tag}>":
                out.pop()
            out += [f"<li>{inline(' '.join(re.sub(r'^(- |[0-9]+[.] )', '', i).split()), page, here)}</li>" for i in items] + [f"</{tag}>"]
            kind = tag
        elif block.startswith("   ") and out and out[-1].startswith("</"):   # a second paragraph of the last item
            out[-2] = out[-2].removesuffix("</li>") + f"<p>{inline(' '.join(block.split()), page, here)}</p></li>"
        elif block.startswith("### "):
            out.append(f"<h4>{inline(block[4:], page, here)}</h4>")
            kind = None
        elif not block.startswith(("![", "<img", "```", "|")):
            out.append(f"<p>{inline(' '.join(block.split()), page, here)}</p>")
            kind = None
    return "\n".join(out)


def section(page, heading):
    m = re.search(rf"^## {re.escape(heading)}\n(.*?)(?=^## |\Z)", Path(page).read_text(), re.M | re.S)
    return need(m, f'{page} has no heading "{heading}"')[1]


# ---- the synths and effects ----

def instruments():
    """Every row of the README's two tables, with its kind in the app's menu."""
    app = Path("app/src/synths.rs").read_text()
    kinds = dict(re.findall(r'Kind::(\w+) => "([^"]+)"', app))
    kind = dict(re.findall(r"^    (\w+) (\w+),$", app, re.M))
    found = []
    row = r"^\| \[<img.*?\]\(plugins/(\w+)/README\.md\) \| \[([^\]]+)\]\([^)]*\) \| (.*?) \| (.*?) \|$"
    for id, name, based, what in re.findall(row, Path("README.md").read_text(), re.M):
        env = Path("plugins", id, "bundle.env").read_text()
        effect = "KIND=" in env
        need(effect or id in kind, f"{id} is not in app/src/synths.rs")
        manual = Path("plugins", id, "README.md").read_text()
        alt = need(re.search(rf"!\[([^\]]+)\]\(../../demo/{id}\.png\)", manual), f"{id}'s manual has no picture")[1]
        found.append({"id": id, "name": name, "based": based, "what": what, "alt": alt, "kind": "Effects" if effect else kinds[kind[id]]})
    web = set(re.findall(r'^(\w+) = \["dep:', Path("web/engine/Cargo.toml").read_text(), re.M))
    need(web == {i["id"] for i in found if i["kind"] != "Effects"}, "web/engine/Cargo.toml doesn't have the synths of the README's table")
    plugins = {p.parent.name for p in Path("plugins").glob("*/bundle.env")}
    need(plugins == {i["id"] for i in found}, "the README's tables don't have every plug-in")
    return found, [*kinds.values(), "Effects"]


# ---- the recordings ----

def blocks(seconds):
    return math.ceil(seconds * RATE / BLOCK - 1e-9) * BLOCK


def length(file):
    """Seconds of an .m4a, from its header."""
    b = Path(file).read_bytes()
    at = b.index(b"mdhd") + 4
    long = b[at] == 1
    at += 20 if long else 12
    size = 8 if long else 4
    return int.from_bytes(b[at + 4:at + 4 + size], "big") / int.from_bytes(b[at:at + 4], "big")


def played(phrase, at):
    """The notes of a phrase that starts at sample `at`: [note, from, to, how hard, pressure at first, at last]; and the sample after it."""
    done, open_ = [], {}
    for wait, on, off, press in events(phrase):
        at += blocks(wait) if wait else 0
        for n, v in on:
            if n in open_:   # slid into itself
                open_[n][2] = round(at / RATE, 3)
            open_[n] = [n, round(at / RATE, 3), 0, 96 if v is None else v, None, 0]
            done.append(open_[n])
        for n in off:
            open_.pop(n)[2] = round(at / RATE, 3)
        for n, p in press:
            open_[n][4] = p if open_[n][4] is None else open_[n][4]
            open_[n][5] = p
    return [[*note[:4], note[4] or 0, note[5]] for note in done], at


def clips(id):
    """The house patches in a synth's reel, as scripts/demo.py joined them: where each starts and ends, in samples."""
    reel, out, at = f"demo/{id}-presets.m4a", [], 0
    for file in sorted(Path("patches", id).glob("*/*.json")):
        p = json.loads(file.read_text())
        if "demo" not in p and "hears" not in p:
            continue
        start = blocks(.1)
        if hears := p.get("hears"):
            import wave
            from sounds import sound
            with wave.open(sound(hears)) as w:
                notes, end = [], start + blocks(w.getnframes() / w.getframerate())
        else:
            notes, end = played(p["demo"], start)
        end += blocks(1.5)
        if file.parent.name == "house":   # the others are named after songs
            out.append({"slug": re.sub(r"^\d+-", "", file.stem), "name": p["name"], "file": reel, "from": at, "to": at + end, "notes": notes})
        at += end
    need(Path(reel).exists(), f"no {reel}: record it with scripts/demo.py --reel {id}, or name an effect's recordings in site/site.json")
    # AAC rounds up to whole packets; more than that and the reel is older than the patches
    need(0 <= length(reel) - at / RATE < .1, f"{reel} doesn't match patches/{id}: record it again with scripts/demo.py --reel {id}")
    taken = Path("plugins", id, "pictures.json")
    shown = need(taken.exists() and json.loads(taken.read_text()).get(id), f"no picture of {id} in {taken}")[0]
    first = SITE["first"].get(id, shown)
    need(any(c["name"] == first for c in out), f"{id} has no house patch {first}")
    return sorted(out, key=lambda c: c["name"] != first)


def parts(id):
    """An effect's recordings, each cut into its equal parts."""
    out = []
    for name, titles in SITE["effects"][id]:
        file = f"demo/{name}.m4a"
        need(Path(file).exists(), f"no {file}, which site/site.json names")
        each = int(length(file) * RATE) // len(titles)
        out += [{"slug": re.sub(r"\W+", "-", t.lower()), "name": t, "file": file, "from": k * each, "to": (k + 1) * each, "notes": []} for k, t in enumerate(titles)]
    twice = {c["name"] for c in out if [d["slug"] for d in out].count(c["slug"]) > 1}
    need(not twice, f"{id} has more than one recording called {', '.join(sorted(twice))} in site/site.json: they would be the same file")
    return out


# ---- the guide and the articles on the originals ----

# where each page of learn/ goes; what site/site.json doesn't name isn't published
LEARN = {p: f"learn/{p}/" for p in SITE["learn"]["guide"]} | {a: f"{a}/how-it-works/" for a in SITE["learn"]["articles"]}


def words(text):
    """A page of learn/ without its program."""
    return text.partition('<script id="engine">')[0]


def learned():
    """Each page that learn/build.mjs makes, by its folder, with the site's head and the way back to it."""
    with tempfile.TemporaryDirectory() as tmp:
        links = Path(tmp, "links.json")
        links.write_text(json.dumps({name: f"../../{folder}" for name, folder in LEARN.items()}))
        env = {k: v for k, v in os.environ.items() if k != "CHECK"} | {"LINKS": str(links)}

        def make(name):
            to = Path(tmp, name + ".html")
            r = subprocess.run(["node", "learn/build.mjs", f"guide/{name}" if name in SITE["learn"]["guide"] else name, to], env=env, capture_output=True, text=True)
            need(r.returncode == 0, f"learn/build.mjs {name}: {r.stderr[-800:]}")
            return to.read_text()
        with ThreadPoolExecutor(min(4, AT_ONCE)) as pool:
            made = dict(zip(LEARN, pool.map(make, LEARN)))
    out = {}
    for name, text in made.items():
        folder, own = LEARN[name], Path("plugins", name).exists()
        title, about = (need(re.search(p, text), f"learn's {name} has no {what}")[1] for p, what in ((r"<title>(.*?)</title>", "title"), (r'<meta name="description" content="([^"]*)">', "description")))
        text = re.sub(r'<meta name="claude:search"[^>]*>\n', "", text).replace(f'href="{SITE["address"]}', 'href="../../')
        head = (f'<meta name="color-scheme" content="light dark">\n<link rel="canonical" href="{SITE["address"]}{folder}">\n<link rel="icon" href="../../icon.svg" type="image/svg+xml">\n'
                f'<meta property="og:type" content="article">\n<meta property="og:title" content="{title}">\n<meta property="og:description" content="{about}">\n'
                f'<meta property="og:url" content="{SITE["address"]}{folder}">\n<meta property="og:image" content="{SITE["address"]}preview.jpg">\n'
                "<style>.home { margin: 0 0 1.1rem; } .home img { display: block; width: 11rem; height: auto; } .contents .home a { padding: .28rem 0; }</style>\n")
        back = ('<div class="home"><a href="../../"><picture><source srcset="../../logo-on-dark.svg" media="(prefers-color-scheme: dark)"><img src="../../logo-on-light.svg" width="626" height="76" alt="Vintage Synths"></picture></a>'
                + (f'<a href="../../{name}/">{next(i["name"] for i in instruments()[0] if i["id"] == name)}, our plug-in after it</a><a href="../../{LEARN["sound"]}">New to circuits? Start here</a>' if own else "") + "</div>")
        for mark, there in (("</head>", head + "</head>"), ('<nav class="contents"', None)):
            need(words(text).count(mark) == 1, f"learn's {name} doesn't have {mark} once")
            text = text.replace(mark, there, 1) if there else re.sub(r'<nav class="contents"[^>]*>', lambda m: m[0] + back, text, count=1)
        said = words(text)
        # our own drawings, sums and links only: no recordings, and nothing of the computer it was written on
        inside = re.sub(r'href="https?:[^"]*"', "", text)   # a source may be a recording elsewhere
        need(not (bad := re.search(r"<audio|<video|<iframe|data:(?:audio|video)|\.(?:m4a|mp3|wav|ogg)\b|/Users/|claude\.ai", inside) or re.search(r"claude\.ai", text)), f"learn's {name} has {bad and bad[0]}, which the site doesn't publish")
        for to in re.findall(r'href="([^"]+)"', said):
            need(re.match(r"https?:|#|\.\./\.\./", to), f"learn's {name} links to {to}, which isn't in `learn` in site/site.json")
            at = re.sub(r"#.*", "", to)[6:] if to.startswith("../../") else ""
            need(at in ("", "play/", "icon.svg", *LEARN.values()) or re.fullmatch(r"\w+/", at) and Path("plugins", at, "README.md").exists(), f"learn's {name} links to {to}, a page that the site doesn't have")
        out[folder] = text
    return out


# ---- the page ----

def picture(i, sizes, widths=WIDTHS, lazy=True, up=""):
    b = Path("demo", i["id"] + ".png").read_bytes()
    w, h = int.from_bytes(b[16:20], "big"), int.from_bytes(b[20:24], "big")
    files = [min(x, w) for x in widths]
    srcset = ", ".join(f"{up}pictures/{i['id']}-{x}.webp {x}w" for x in dict.fromkeys(files))
    return (f'<img src="{up}pictures/{i["id"]}-{files[0]}.webp" srcset="{srcset}" sizes="{sizes}" width="{w}" height="{h}" alt="{esc(i["alt"])}"'
            + (' loading="lazy" decoding="async"' if lazy else ' fetchpriority="high"') + ">")


def player(i, notes=False, up=""):
    options = "".join(f'<option value="{up}clips/{i["id"]}-{c["slug"]}.m4a"' + (f" data-notes='{json.dumps(c['notes'], separators=(',', ':'))}'" if notes else "")
                      + f'>{esc(c["name"])}</option>' for c in i["clips"])
    words = '<span class="go">Play</span><span class="halt">Stop</span>' if notes else ""
    word = "recording" if i["kind"] == "Effects" else "patch"
    step = lambda way, d: f'<button type="button" class="step" data-step="{d}" aria-label="{way} {word} of {i["name"]}"><svg viewBox="0 0 10 16" aria-hidden="true"><path d="{"M8 2 2 8l6 6" if d < 0 else "M2 2l6 6-6 6"}"/></svg></button>'
    return (f'<div class="player" data-name="{i["name"]}">'
            f'<button type="button" class="play" aria-label="Play {i["name"]}"><svg viewBox="0 0 16 16" aria-hidden="true"><path class="go" d="M3 1.5v13L14 8z"/><path class="halt" d="M2.5 2.5h11v11h-11z"/></svg>{words}</button>'
            f'<label class="display"><span class="hidden">{word.capitalize()} of {i["name"]}</span><select>{options}</select></label>'
            f'{step("Previous", -1)}{step("Next", 1)}</div>')


def based(i):
    b = i["based"]
    return b[0].upper() + b[1:] if b.startswith("no ") else f"Based on {b}" if b.startswith("the ") else f"Based on the {b}"


def article(i):
    what = i["what"][0].upper() + i["what"][1:]
    more = "Manual" if i["kind"] == "Effects" else "Play it yourself, and its manual"
    how = f' <a href="{LEARN[i["id"]]}">How the original works<span class="hidden">: {i["name"]}</span></a>' if i["id"] in LEARN else ""
    return (f'<article id="{i["id"]}"><a href="{i["id"]}/">{picture(i, "(min-width: 1000px) 480px, (min-width: 700px) 46vw, 94vw")}</a>{player(i)}'
            f'<div><h4><a href="{i["id"]}/">{i["name"]}</a></h4><p class="based">{esc(based(i))}</p><p>{esc(what)}.</p>'
            f'<p><a href="{i["id"]}/">{more}<span class="hidden">: {i["name"]}</span></a>{how}</p>'
            f'<noscript><p><a href="clips/{i["id"]}-{i["clips"][0]["slug"]}.m4a">Hear {i["name"]}: {esc(i["clips"][0]["name"])}</a></p></noscript></div></article>')


def groups(all_, kinds):
    slug = lambda k: k.lower().replace(" ", "-")
    menu = "".join(f'<li><a href="#{slug(k)}">{k}</a></li>' for k in kinds)
    body = ""
    for k in kinds:
        here = [i for i in all_ if i["kind"] == k]
        body += (f'<section class="kind" aria-labelledby="{slug(k)}"><h3 id="{slug(k)}">{k}</h3>'
                 f'<div class="grid">{"".join(map(article, here))}</div></section>')
    return menu, body


def closeness(all_):
    """Who was compared with an original, from the README's own sentence."""
    text = " ".join(section("README.md", "How close to the originals").split())
    m = need(re.search(r"Parts of (.*?) have been \[checked against recordings.*?and the drums of (.*?) fitted to measurements", text), "the README's sentence on recordings has changed: see closeness() in site/build.py")
    names = lambda s: set(re.split(r", | and ", s))
    checked, fitted = names(m[1]), names(m[2])
    need(checked | fitted <= {i["name"] for i in all_}, "the README checks a synth that is in neither table")
    none = {i["name"] for i in all_ if i["based"].startswith("no ")}
    rows = [("Parts checked against recordings of the original", checked), ("Drums fitted to measurements of the original’s sounds", fitted),
            ("Made from manuals, circuits and descriptions, and not compared with an original", {i["name"] for i in all_} - checked - fitted - none), ("No original to compare with", none)]
    links = lambda who: ", ".join(f'<a href="#{i["id"]}">{i["name"]}</a>' for i in all_ if i["name"] in who)
    return "".join(f"<div><dt>{t}</dt><dd>{links(who)}</dd></div>" for t, who in rows if who)


def keys():
    """The keys of the first picture, to light: a black one for each step that isn't on the white row."""
    k = SITE["hero"]["keys"]
    (w, h), (ww, wh), (bw, bh) = k["size"], k["white"], k["black"]
    out, n, white = "", k["lowest"], 0
    while white < k["count"]:
        black = n % 12 in (1, 3, 6, 8, 10)
        x = k["left"] + white * ww - (bw / 2 + 1 if black else 0)
        style = f"left:{x / w:.3%};top:{k['top'] / h:.3%};width:{(bw if black else ww - 3) / w:.3%};height:{(bh if black else wh) / h:.3%}"
        out += f'<i data-note="{n}"{" class=black" if black else ""} style="{style}"></i>'
        n, white = n + 1, white + (not black)
    x, y, dw, dh = SITE["hero"]["display"]
    return out + f'<b style="left:{x / w:.3%};top:{y / h:.3%};width:{dw / w:.3%};height:{dh / h:.3%}"></b>'


def address(d):
    return f"{REPO}/releases/download/{d['tag']}/{d['file']}"


def downloads():
    """The part of the page about the release, from its notes; and in a few words what is out."""
    # "intel" is the Mac installer for Intel; up to 0.3.0 "mac" was for both
    r = SITE["release"]
    notes = f"notes/release-{r['version']}.md"
    heads = re.findall(r"^## (.+)$", Path(notes).read_text(), re.M)
    slug = lambda h: h.lower().replace(" ", "-")
    always, some, unseen = ("What you need", "Install", "Known limits", "If something is wrong"), ("Known fault on the Mac", "macOS blocks the installer", "Windows"), ("How close to the originals", "Uninstall", "Code signing policy")
    # a warning whose heading was written differently must not go missing
    need(not (odd := set(heads) - {*always, *some, *unseen}), f"{notes} has headings that the site doesn't know: {', '.join(sorted(odd))}")
    shown = [slug(h) for h in heads if h not in unseen and (h != "Windows" or r["windows"])]
    maybe = lambda h: told(h) if h in heads else ""

    def told(h):
        text = section(notes, h)
        for system, mark in (("mac", "PKG"), ("intel", "INTEL PKG"), ("windows", "EXE")):
            text = text.replace(f"SHA-256 OF THE {mark}", r[system]["sha256"] if r.get(system) else "")
        return f'<h3 id="{slug(h)}">{h}</h3>\n' + markdown(text, notes, shown)

    macs = [r[m] for m in ("mac", "intel") if r.get(m)]
    need(len({"unsigned" in m["file"] for m in macs}) == 1, "site/site.json has one Mac file signed and the other not")
    signed = "unsigned" not in r["mac"]["file"]   # then macOS opens it, and there is nothing to say about that
    blocked = maybe("macOS blocks the installer")
    need(signed != bool(blocked), f"{notes} and the file's name in site/site.json disagree on whether it is signed")
    out = {"needs": told("What you need"), "install": blocked + told("Install"), "limits": told("Known limits"), "wrong": told("If something is wrong"), "release": ""}
    fault, windows = maybe("Known fault on the Mac"), maybe("Windows") if r["windows"] else ""
    for system, text in (("mac", out["install"]), ("intel", out["install"]), ("windows", windows)):
        for what in ("file", "sha256") if r.get(system) else ():
            need(r[system][what] in text, f"{notes} doesn't have what site/site.json has for {system}: {r[system][what]}")
    # until the release is out there is nothing to link to
    if not r["out"]:
        return {**out, "get": "<div><p><strong>Not out yet.</strong> The first download will be here.</p></div>"}, f"Version {r['version']}, not out yet"
    beta = "Beta. " if r["beta"] else ""
    button = lambda system, name: (f'<p class="get"><a class="cap" href="{address(r[system])}">Download {r["version"]} for {name}</a> '
                                   f'<span>{beta}Free, {r[system]["bytes"] / 1e6:.0f} MB</span></p>')
    warning = "" if signed else '<p>macOS blocks it until you allow it, <a href="#macos-blocks-the-installer">as explained below</a>.</p>'
    # a browser doesn't say which processor a Mac has, so the page asks
    mac = (button("mac", "Mac with Apple silicon") + button("intel", "Mac with Intel") + "<p>Which one? Choose Apple menu &gt; About This Mac. "
           "“Chip” means Apple silicon, “Processor” means Intel.</p>") if r.get("intel") else button("mac", "Mac")
    out["get"] = (f'<div>{mac}{warning}' + (f'<div class="fault">{fault}</div>' if fault else "") + "</div>"
                  + (f'<div class="other">{button("windows", "Windows")}{windows}</div>' if windows else ""))
    out["release"] = f'<p><a href="{REPO}/releases/tag/{r["mac"]["tag"]}">Release page, with how to uninstall</a></p>'
    return out, f"Version {r['version']}" + (", a beta" if r["beta"] else "") + (" for Mac and Windows" if windows else " for Mac")


def page(all_, kinds, learnt):
    said, state = downloads()
    readme = section("README.md", "How close to the originals")
    signing = markdown(section("README.md", "Code signing policy"), "README.md")
    owners = need(re.search(r"^The makers' product names.*?(?=\n\n|\Z)", readme, re.M | re.S), "the README's notice on the makers' names has changed")[0]
    hero = next(i for i in all_ if i["id"] == SITE["hero"]["synth"])
    synths = sum(i["kind"] != "Effects" for i in all_)
    menu, body = groups(all_, kinds)
    named = lambda a: original(learnt[LEARN[a]])
    articles = "".join(f'<li><a href="{LEARN[a]}">{named(a)}</a></li>' for a in SITE["learn"]["articles"]) if learnt else ""
    lessons = sum(words(learnt[LEARN[p]]).count("<section id=") for p in SITE["learn"]["guide"]) if learnt else 0
    videos = "".join(f'<li><a href="{esc(v["address"])}"><img src="pictures/{Path(v["picture"]).stem}.webp" alt="" loading="lazy">{esc(v["title"])}</a></li>' for v in SITE["videos"])
    return Template(Path("site/page.html").read_text()).substitute(
        said, signing=signing, style=Path("site/style.css").read_text(), script=Path("site/page.js").read_text(), address=SITE["address"], repo=REPO,
        synths=synths, effects=len(all_) - synths, menu=menu, groups=body, guide=LEARN["sound"], lessons=lessons, articles=articles,
        hero_page=hero["id"] + "/", hero_picture=picture(hero, "(min-width: 700px) 92vw, 220vw", HERO_WIDTHS, False), hero_player=player(hero, True), hero_name=hero["name"], hero_based=esc(based(hero))[0].lower() + esc(based(hero))[1:],
        keys=keys(), closeness=closeness(all_), state=state,
        videos=f'<section id="videos" aria-labelledby="videos-h"><h2 id="videos-h">Recreating the sounds of …</h2><ul class="videos">{videos}</ul></section>' if videos else "",
        owners=inline(" ".join(owners.split()), "README.md"), licences=markdown(section("README.md", "Licences"), "README.md"))


def original(text):
    """What an article is about, from its title."""
    return need(re.search(r"<title>(.*?): how (?:it works|they work)</title>", text), "an article's title doesn't end with “: how it works” or “: how they work”")[1]


def manual(i, learnt):
    """A synth's own page: its manual, with the panel to play in the place of the picture."""
    file = f"plugins/{i['id']}/README.md"
    # GitHub's reader is sent here to play it, or to a recording of every patch; this page has the panel, and a player without the song patches
    source = Path(file).read_text()
    whole = re.sub(rf"\[Play it in your browser\]\({re.escape(SITE['address'] + i['id'])}/\)(?:, or \[hear every \w+\]\([^)]*\)(?:, or \[a|, \[in this order\]\([^)]*\)|, played with velocity and pressure)?)?(?:\. )?",
                   lambda m: "[A" if m[0].endswith("[a") else "", source)
    need(i["kind"] == "Effects" or whole != source, f"{file} has no link to play it at {SITE['address']}{i['id']}/")
    head, *sections = re.split(r"^(?=## )", whole, flags=re.M)
    title, lead, *rest = re.split(r"\n\s*\n", head.strip())
    need(title == f"# {i['name']}" and not lead.startswith(("!", "[")), f"{file} doesn't start with its name and what it is")
    slugs, seen = anchors(Path(file)), {}
    here = slugs | {c["file"] for c in i["clips"] if i["id"] in SITE["effects"]}

    def table(block):
        rows = [[inline(c.strip(), file, here) for c in re.split(r"(?<!\\)\|", r.strip().strip("|"))] for r in block.split("\n")]
        row = lambda cells, tag: "<tr>" + "".join(f"<{tag}>{c}</{tag}>" for c in cells) + "</tr>"
        return f'<div class="wide"><table><thead>{row(rows[0], "th")}</thead><tbody>{"".join(row(r, "td") for r in rows[2:])}</tbody></table></div>'

    def body(text):
        out, plain = [], []
        for block in [*re.split(r"\n\s*\n", text.strip()), None]:
            image = block and re.fullmatch(r"!\[([^\]]+)\]\(../../demo/([\w-]+)\.png\)", block.strip())
            if block and not image and not block.startswith("|"):
                need("![" not in block and "```" not in block, f"{file} has a picture or code where the site doesn't expect it: {block[:60]}")
                plain.append(block)
                continue
            if plain:
                out.append(markdown("\n\n".join(plain), file, here))
                plain = []
            if image and image[2] != i["id"]:   # that one is at the top
                out.append(picture({"id": image[2], "alt": image[1]}, "(min-width: 800px) 46rem, 94vw", up="../"))
            elif block and not image:
                out.append(table(block))
        return "\n".join(out)

    def section(text):
        heading, _, text = text.partition("\n")
        words = re.sub(r"\[(.*?)\]\(.*?\)", r"\1", heading[3:])
        slug = re.sub(r"[^\w\- ]", "", words.lower()).replace(" ", "-")
        seen[slug] = seen.get(slug, -1) + 1
        slug += f"-{seen[slug]}" if seen[slug] else ""
        need(slug in slugs, f"{file} has no heading #{slug}")
        return f'<h2 id="{slug}">{inline(heading[3:], file, here)}</h2>\n{body(text)}'

    b = Path("demo", i["id"] + ".png").read_bytes()
    shape = f'{int.from_bytes(b[16:20], "big")} / {int.from_bytes(b[20:24], "big")}'
    shot = picture(i, "(min-width: 1200px) 1100px, 94vw", (640, 1280, 2400), False, "../")
    synth = i["kind"] != "Effects"
    stage = (f'<div id="play" data-name="{i["name"]}" data-inside="../play/?inside#{i["id"]}" style="--shape: {shape}">{shot}' + (f'<a href="../play/#{i["id"]}"><span class="cap">Play it here</span></a>' if synth else "") + "</div>"
             + ('<p id="hint" hidden>Click its keys, or play A W S E D F… on your computer’s keyboard; Z and X change octave. A MIDI keyboard works too, except in Safari. '
                f'Your changes are gone when you leave the page. <a href="../play/#{i["id"]}">Give it the whole window</a></p>' if synth else ""))
    folder = LEARN.get(i["id"])
    how = f'<p class="how"><a href="../{folder}">How the {original(learnt[folder])} {'work' if ': how they work</title>' in learnt[folder] else 'works'}</a>: its circuits, with parts you can change and hear</p>' if learnt and folder else ""
    text = Template(Path("site/manual.html").read_text()).substitute(
        how=how, id=i["id"], name=i["name"], title=esc(based(i)), about=esc(" ".join(re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", lead).replace("*", "").split())), address=SITE["address"], source=f"{REPO}/blob/main/{file}",
        style=Path("site/style.css").read_text().replace("url(fonts/", "url(../fonts/"), script=Path("site/page.js").read_text(),
        lead=markdown(lead, file, here), stage=stage, player=player(i, up="../"), body=body("\n\n".join(rest)) + "\n".join(map(section, sections)))
    return text


def linked(text, learnt, up="", front=""):
    """Every link of the page to itself, to another page here or to a file of the repository leads somewhere. Without node there is no `learnt` to look at."""
    text = words(text)
    ids = re.findall(r'\sid="([^"]+)"', text)
    need(len(ids) == len(set(ids)), f"an id is there twice: {sorted(x for x in set(ids) if ids.count(x) > 1)}")
    for to in re.findall(r'href="([^"]+)"', text):
        if to.startswith("#"):
            need(to[1:] in ids, f"nothing on the page is {to}")
        elif front and (m := re.fullmatch(re.escape(up) + r"(?:#(.+))?", to)):
            need(not m[1] or f'id="{m[1]}"' in front, f"the front page has no #{m[1]}")
        elif m := re.fullmatch(re.escape(up) + r"(\w+/[\w-]+/)(?:#(.+))?", to):
            need(m[1] in LEARN.values(), f"there is no page {to}: see `learn` in site/site.json")
            need(not learnt or not m[2] or f'id="{m[2]}"' in words(learnt[m[1]]), f"{m[1]} has no heading #{m[2]}")
        elif m := re.fullmatch(re.escape(up) + r"(\w+)/(?:#(.+))?", to):
            need(m[1] == "play" or Path("plugins", m[1], "README.md").exists(), f"there is no page {to}")
            need(m[1] == "play" or not m[2] or m[2] in anchors(Path("plugins", m[1], "README.md")), f"{m[1]} has no heading #{m[2]}")
        elif to.startswith(f"{REPO}/blob/main/"):
            path, _, head = html.unescape(to).removeprefix(f"{REPO}/blob/main/").partition("#")
            need(Path(path).exists(), f"the repository has no {path}")
            need(not head or not path.endswith(".md") or head in anchors(Path(path)), f"{path} has no heading #{head}")


# ---- the files beside it ----

def run(*a):
    r = subprocess.run([str(x) for x in a], capture_output=True, text=True)
    return r.stderr if r.returncode == 0 else sys.exit(f"FAIL site: {a[0]}: {r.stderr[-800:]}")


def clip(c, to):
    """One recording, as loud as the others."""
    seconds = (c["to"] - c["from"]) / RATE
    cut = ["ffmpeg", "-hide_banner", "-nostats", "-y", "-ss", c["from"] / RATE, "-t", seconds, "-i", c["file"]]
    said = run(*cut, "-af", "ebur128=peak=true", "-f", "null", "-").split("Summary:")[-1]
    loud, peak = (float(re.search(p, said)[1]) for p in (r"I:\s+(-?[\d.]+|-inf)", r"Peak:\s+(-?[\d.]+|-inf)"))
    gain = min(LOUDNESS - loud, PEAK - peak)
    run(*cut, "-af", f"volume={gain:.2f}dB,afade=t=out:st={seconds - .2:.3f}:d=0.2", "-map_metadata", "-1", "-c:a", "aac", "-b:a", "96k", "-movflags", "+faststart", to)
    return gain < LOUDNESS - loud - 1


def webp(source, width, to):
    run("cwebp", "-quiet", "-q", "82", "-m", "6", "-sharp_yuv", "-resize", width, "0", source, "-o", to)


def hero_source(to):
    """The first picture without the chord that was held when it was taken: each held key gets the look of the same one an octave up."""
    k, i = SITE["hero"]["keys"], SITE["hero"]["synth"]
    steps, out = [], "0"
    octave = round(7 * k["white"][0])
    for n, note in enumerate(k["pressed"]):
        white = sum(x % 12 not in (1, 3, 6, 8, 10) for x in range(k["lowest"], note))
        x = round(k["left"] + white * k["white"][0])
        steps += [f"[0]crop={round(k['white'][0])}:{k['white'][1]}:{x + octave}:{k['top']}[k{n}]", f"[{out}][k{n}]overlay={x}:{k['top']}[o{n}]"]
        out = f"o{n}"
    run("ffmpeg", "-y", "-i", f"demo/{i}.png", "-filter_complex", ";".join(steps), "-map", f"[{out}]", "-frames:v", "1", to)


def published(d):
    """Is the file on the release page, and is it ours? By GitHub's own checksum: a download would count as a visitor's."""
    api = f"https://api.github.com/repos/{REPO.removeprefix('https://github.com/')}/releases/tags/{d['tag']}"
    key = os.environ.get("GITHUB_TOKEN")   # without one GitHub answers only so many questions an hour
    try:
        with urllib.request.urlopen(urllib.request.Request(api, headers={"Authorization": f"Bearer {key}"} if key else {}), timeout=60) as r:
            files = {a["name"]: a for a in json.load(r)["assets"] if a["state"] == "uploaded"}
    except OSError as e:
        sys.exit(f"FAIL site: {api}: {e}")
    a = need(files.get(d["file"]), f"the release {d['tag']} has no {d['file']}")
    need((a["size"], a["digest"]) == (d["bytes"], "sha256:" + d["sha256"]), f"{d['file']} has {a['size']} bytes and {a['digest']}, not what site/site.json says")
    print(f"ok on the release page: {d['file']}, {a['size']} bytes")


def playable(all_):
    """The synths for a browser, with a way back to this site."""
    built = {id for id, _ in json.loads((WEB / "synths.json").read_text())} if (WEB / "synths.json").exists() else set()
    need(built == {i["id"] for i in all_ if i["kind"] != "Effects"}, f"{WEB} doesn't have every synth: run web/build.sh first")
    files = {str(f.relative_to(WEB)): f for id in built for f in sorted((WEB / id).iterdir())} | {f.name: f for f in Path("web/page").iterdir()} | {"synths.json": WEB / "synths.json"}
    page = files.pop("index.html")
    # a folder named by what is in it: a browser that kept some files of the last version must not mix them with these
    sum_ = hashlib.sha256()
    for name, f in sorted(files.items()):
        sum_.update(name.encode() + f.read_bytes())
    folder = sum_.hexdigest()[:12]
    for name, f in files.items():
        to = OUT / "play" / folder / name
        to.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy(f, to)
    shutil.copy("THIRD-PARTY.txt", OUT)
    text = page.read_text()
    for mark, there in (("<!-- on the website: the way back -->", '<a id="about" href="../../">About</a>'), ('<meta charset="utf-8">', f'<meta charset="utf-8">\n<base href="{folder}/">')):
        need(text.count(mark) == 1, f"web/page/index.html has no {mark}")
        text = text.replace(mark, there)
    (OUT / "play/index.html").write_text(text)


def build(all_, text, manuals, learnt):
    shutil.rmtree(OUT, ignore_errors=True)
    for d in ("clips", "pictures", "fonts"):
        (OUT / d).mkdir(parents=True)
    hero = SITE["hero"]["synth"]
    playable(all_)
    clean = OUT / "hero.png"
    hero_source(clean)
    jobs = [(clip, c, OUT / f"clips/{i['id']}-{c['slug']}.m4a") for i in all_ for c in i["clips"]]
    whole = text + "".join(manuals.values())
    for name, id, w in sorted(set(re.findall(r"pictures/(([\w-]+)-(\d+)\.webp)", whole))):
        jobs.append((webp, clean if id == hero else Path("demo", id + ".png"), int(w), OUT / "pictures" / name))
    for name in set(re.findall(r'href="\.\./clips/([^"]+)"', whole)):
        shutil.copy(Path("demo", name), OUT / "clips")
    jobs += [(webp, Path("site", v["picture"]), 640, OUT / f"pictures/{Path(v['picture']).stem}.webp") for v in SITE["videos"]]
    with ThreadPoolExecutor(AT_ONCE) as pool:
        quiet = sum(pool.map(lambda j: bool(j[0](*j[1:])), jobs))
    # what a message or a post shows of the link: the logo over the first synth
    run("ffmpeg", "-y", "-i", clean, "-i", LOGO[0], "-filter_complex",
        "color=0x141517:s=1200x630[g];[0]scale=1200:-2:flags=lanczos[s];[1]scale=760:-2:flags=lanczos[l];[g][s]overlay=0:210:shortest=1[a];[a][l]overlay=(W-w)/2:58",
        "-frames:v", "1", "-q:v", "4", OUT / "preview.jpg")
    clean.unlink()
    for f in Path("site/fonts").iterdir():
        shutil.copy(f, OUT / "fonts")
    for f in LOGO[1:]:
        shutil.copy(f, OUT)
    for folder, t in {"": text, **manuals, **learnt}.items():
        (OUT / folder).mkdir(parents=True, exist_ok=True)
        (OUT / folder / "index.html").write_text(t)
        t = words(t)
        for f in re.findall(r'(?:src|href|value)="((?:\.\./)*[\w-][^":#?]*\.\w+)"', t) + re.findall(r"([\w./-]+\.webp) \d+w", t) + re.findall(r'srcset="([\w./-]+\.svg)"', t):
            need((OUT / folder / f).exists(), f"the page {folder} wants {f}, which wasn't made")
    files = [f for f in OUT.rglob("*") if f.is_file()]
    print(f"ok site: {len(files)} files, {sum(f.stat().st_size for f in files) / 1e6:.1f} MB in {OUT}; {quiet} clips stay quieter than the rest, held by their peaks")


if __name__ == "__main__":
    if "--downloads" in sys.argv[1:]:
        r = SITE["release"]
        sys.exit(any(published(d) for d in (r["mac"], r.get("intel"), r["windows"]) if d) if r["out"] else "FAIL site: site/site.json says the release isn't out")
    all_, kinds = instruments()
    for i in all_:
        i["clips"] = parts(i["id"]) if i["id"] in SITE["effects"] else clips(i["id"])
    learnt = learned() if shutil.which("node") else {}
    need(learnt or "--check" in sys.argv[1:], "no node, which makes the guide and the articles: brew install node")
    text = page(all_, kinds, learnt)
    linked(text, learnt)
    manuals = {i["id"]: manual(i, learnt) for i in all_}
    for t in manuals.values():
        linked(t, learnt, "../", text)
    for t in learnt.values():
        linked(t, learnt, "../../", text)
    for f in LOGO:
        need(Path(f).exists(), f"no {f}")
    if "--check" in sys.argv[1:]:
        print(f"ok site: {len(all_)} synths and effects, {sum(len(i['clips']) for i in all_)} clips, " + (f"{len(learnt)} pages of learn/" if learnt else "without learn/'s pages: brew install node"))
    else:
        build(all_, text, manuals, learnt)
