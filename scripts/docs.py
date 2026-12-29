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


# what git has or would add: the disk also holds what it ignores, and forgives wrong capitals
listed = subprocess.run(["git", "ls-files", "-co", "--exclude-standard"], capture_output=True, text=True, check=True).stdout.split("\n")
listed = {f for f in listed if f and os.path.exists(f)}
known = listed | {str(up) for f in listed for up in Path(f).parents}
# what is vendored keeps its own documents; site/build.py checks the links of the page it fills in
pages = [Path(f) for f in sorted(listed) if f.endswith((".md", ".html")) and (not f.startswith("vendor/") or f == "vendor/README.md") and f != "site/page.html"]
links = 0
for page in pages:
    text = page.read_text()
    for link in re.findall(r"\]\(([^)\s]+)\)", text) + re.findall(r'(?:src|srcset|href)="([^"]+)"', text):
        if re.match(r"\w+:", link) or "${" in link:
            continue
        links += 1
        file, _, head = link.partition("#")
        to = Path(os.path.normpath(page.parent / file)) if file else page
        if str(to) not in known:
            bad.append(f"{page}: no file {link}")
        elif head and to.suffix == ".md" and head not in anchors(to):
            bad.append(f"{page}: no heading {link}")

readme = Path("README.md").read_text()
for crate in sorted(p.parent.name for p in Path("plugins").glob("*/bundle.env")):
    manual = f"plugins/{crate}/README.md"
    bad += [f"{crate}: no {need}" for need in (manual, f"demo/{crate}.png", f"demo/small/{crate}.png") if need not in known]
    if f"]({manual})" not in readme:
        bad.append(f"{crate}: not in README.md")

numbers = collections.Counter(re.findall(r"^- \*\*(F-\d+)\*\*", Path("notes/findings.md").read_text(), re.M))
bad += [f"notes/findings.md: {f} is there {n} times" for f, n in numbers.items() if n > 1]

if bad:
    sys.exit("\n".join(f"FAIL {b}" for b in bad))
print(f"ok documents: {len(pages)} with {links} links, {len(numbers)} findings")
