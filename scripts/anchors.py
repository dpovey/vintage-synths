"""The names GitHub gives the headings of a document, for scripts/docs.py and site/build.py."""
import collections, re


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
