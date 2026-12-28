#!/usr/bin/env python3
"""Check the documents: every link leads somewhere, every plug-in has a manual, a picture and a row in the README, and no two findings share a number."""
import collections, os, re, subprocess, sys
from pathlib import Path

os.chdir(Path(__file__).resolve().parent.parent)
bad = []


def anchors(page):
    seen, out, code = collections.Counter(), set(), False
    for line in page.read_text().split("\n"):
        code ^= line.startswith("```")
        if (head := re.match(r"#+ (.*)", line)) and not code:
            text = re.sub(r"\[(.*?)\]\(.*?\)", r"\1", head[1]).lower()
            slug = re.sub(r"[^\w\- ]", "", text).replace(" ", "-")
            out.add(f"{slug}-{seen[slug]}" if seen[slug] else slug)
            seen[slug] += 1
    return out


listed = subprocess.run(["git", "ls-files", "-co", "--exclude-standard", "*.md", "*.html"], capture_output=True, text=True, check=True).stdout.split("\n")
# what is vendored keeps its own documents
pages = [Path(f) for f in listed if f and os.path.exists(f) and (not f.startswith("vendor/") or f == "vendor/README.md")]
links = 0
for page in pages:
    text = page.read_text()
    for link in re.findall(r"\]\(([^)\s]+)\)", text) + re.findall(r'(?:src|href)="([^"]+)"', text):
        if re.match(r"\w+:", link) or "${" in link:
            continue
        links += 1
        file, _, head = link.partition("#")
        to = page.parent / file if file else page
        if not to.exists():
            bad.append(f"{page}: no file {link}")
        elif head and to.suffix == ".md" and head not in anchors(to):
            bad.append(f"{page}: no heading {link}")

readme = Path("README.md").read_text()
for crate in sorted(p.parent.name for p in Path("plugins").glob("*/bundle.env")):
    manual = f"plugins/{crate}/README.md"
    bad += [f"{crate}: no {need}" for need in (manual, f"demo/{crate}.png", f"demo/small/{crate}.png") if not Path(need).exists()]
    if f"]({manual})" not in readme:
        bad.append(f"{crate}: not in README.md")

numbers = collections.Counter(re.findall(r"^- \*\*(F-\d+)\*\*", Path("notes/findings.md").read_text(), re.M))
bad += [f"notes/findings.md: {f} is there {n} times" for f, n in numbers.items() if n > 1]

if bad:
    sys.exit("\n".join(["FAIL documents", *bad]))
print(f"ok documents: {len(pages)} with {links} links, {len(numbers)} findings")
