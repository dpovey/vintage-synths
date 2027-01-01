"""The part of scripts/fxmatch.py that cuts a scan into pictures that can be read. Import it, or use that script.

Places are in thousandths of the sheet's width and height, from its top left corner, so they stay the same whatever the scan's size."""
import pathlib, re, sys
import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage

Image.MAX_IMAGE_PIXELS, MOST = None, 400_000_000   # dots: an A0 sheet at 400 dots an inch has 250 million
WIDE, MARGIN, LETTER, FEWEST = 1400, 34, 18, 9   # pixels: a picture's longer side at most, the scale along its edges, a letter as it should be, and as the scan has to have it

def checkout_of(path):
    """The Git checkout that a path is in, whether or not the path is there yet."""
    p = pathlib.Path(path).expanduser().absolute().resolve()
    return next((q for q in (p, *p.parents) if (q / ".git").exists()), None)

class Sheet:
    """A page: `size` in dots of its own, and `cut`, which gives a part of it enlarged."""
    def __init__(self, file, page, turn):
        self.turn, self.page = turn, None
        file = pathlib.Path(file)
        if not file.is_file(): sys.exit(f"{file}: no such file")
        with open(file, "rb") as f: pdf = b"%PDF" in f.read(1024)
        if pdf:
            import pypdfium2
            try: self.pdf = pypdfium2.PdfDocument(file)
            except pypdfium2.PdfiumError as e: sys.exit(f"{file}: {e}")
            if not 1 <= page <= len(self.pdf): sys.exit(f"{file} has {len(self.pdf)} pages")
            self.page = p = self.pdf[page - 1]
            # a scan has dots of its own; a drawing made of lines hasn't, so there 300 to the inch, and cut from the lines again
            scans = []
            for o in p.get_objects(filter=[pypdfium2.raw.FPDF_PAGEOBJ_IMAGE], max_depth=4):
                l, b, r, t = o.get_bounds()
                if (r - l) * (t - b) > .5 * p.get_width() * p.get_height(): scans.append(max(o.get_px_size()) / max(r - l, t - b))
            self.scale = max(scans) if scans else 300 / 72
            self.lines = not scans
            most = (MOST / (p.get_width() * p.get_height())) ** .5
            self.scale = min(self.scale, most)
            self.image = self.page.render(scale=self.scale, grayscale=True).to_pil().convert("L")
        else:
            if page != 1: sys.exit(f"{file} is a picture, so it has one page")
            try:
                self.image = Image.open(file)
                # each dot is a byte or more, several times over
                if (n := self.image.width * self.image.height) > MOST: sys.exit(f"{file} has {n / 1e6:.0f} million dots, and {MOST / 1e6:.0f} are the most: make it smaller, or cut it in two")
                self.image.load()
            except OSError as e: sys.exit(f"{file} is neither a PDF nor a picture: {e}")
            if self.image.mode in ("RGBA", "LA", "PA", "P"): x = self.image.convert("RGBA"); self.image = Image.alpha_composite(Image.new("RGBA", x.size, "white"), x)
            self.image, self.lines = self.image.convert("I").point(lambda v: v / 256).convert("L") if self.image.mode.startswith("I;16") else self.image.convert("L"), False
        self.image = self.image.rotate(-turn, expand=True)
        self.size = self.image.size
        if min(self.size) < 200: sys.exit(f"{file} is {self.size[0]} x {self.size[1]} dots: too small to be a drawing that can be read")

    def cut(self, box, zoom):
        """The dots of a box (left, top, right, bottom), so many times as large."""
        size = [max(1, round((b - a) * zoom)) for a, b in zip(box[:2], box[2:])]
        if self.lines and zoom > 1:
            W, H = self.size
            x0, y0, x1, y1 = box
            # the box on the page before it was turned
            back = {0: (x0, y0, x1, y1), 90: (y0, W - x1, y1, W - x0), 180: (W - x1, H - y1, W - x0, H - y0), 270: (H - y1, x0, H - y0, x1)}[self.turn]
            w, h = (W, H) if self.turn % 180 == 0 else (H, W)
            crop = [max(0, v / self.scale) for v in (back[0], h - back[3], w - back[2], back[1])]
            return self.page.render(scale=self.scale * zoom, crop=crop, grayscale=True).to_pil().convert("L").rotate(-self.turn, expand=True).resize(size, Image.LANCZOS)
        return self.image.resize(size, Image.LANCZOS, box=box)

def letters(image):
    """How tall the drawing's small letters are, in dots: the middle one of the marks that have a letter's shape. None where fewer than 20 have."""
    # a large scan in pieces, as working on it takes 30 bytes a dot
    W, H = image.size
    wide, high = (range(0, max(1, n - PIECE // 4), PIECE) for n in (W, H))
    found = [v for t in high for l in wide for v in marks_in(image.crop((l, t, W if l == wide[-1] else l + PIECE, H if t == high[-1] else t + PIECE)), .05 * max(W, H))]
    return float(np.median(found)) if len(found) >= 20 else None
PIECE = 4000
def marks_in(image, most):
    """How tall the marks with a letter's shape are, up to `most` dots."""
    x = np.asarray(image, np.float32)
    paper = ndimage.uniform_filter(x, 101)
    ink = x < paper - max(25, .35 * (np.percentile(paper, 50) - np.percentile(x, .5)))
    marks, _ = ndimage.label(ink, np.ones((3, 3)))
    found = []
    counts = np.bincount(marks.ravel())
    for k, (a, b) in enumerate(ndimage.find_objects(marks), 1):
        h, w = a.stop - a.start, b.stop - b.start
        tall, thin = max(h, w), min(h, w)
        # not a dot, a line or a solid blot
        if tall >= 5 and thin >= .25 * tall and .12 < counts[k] / (h * w) < .8 and tall < most: found.append(tall)
    return found

def ruled(image, box, size):
    """The picture with the sheet's thousandths along its top and left edges, outside what is drawn."""
    out = Image.new("L", (image.width + MARGIN, image.height + MARGIN), 255)
    out.paste(image, (MARGIN, MARGIN)); d = ImageDraw.Draw(out)
    d.line([(MARGIN - 1, out.height), (MARGIN - 1, MARGIN - 1), (out.width, MARGIN - 1)], fill=0)
    for way in (0, 1):
        a, b = (1000 * box[way + i] / size[way] for i in (0, 2))
        length = image.size[way]
        step = next(s for s in (1, 2, 5, 10, 20, 50, 100, 200, 500) if s * length / (b - a) >= 60)
        for v in range(int(np.ceil(a / step)) * step, int(b) + 1, step):
            at = MARGIN + (v - a) * length / (b - a)
            d.line([(at, MARGIN - 8), (at, MARGIN)] if way == 0 else [(MARGIN - 8, at), (MARGIN, at)], fill=0)
            d.text((at + 2, 8) if way == 0 else (2, at + 1), str(v), fill=0)
    return out

def spans(length, tile, overlap):
    """Where tiles of one size start, so that they cover it all and overlap by at least so much."""
    if tile >= length: return [0]
    n = int(np.ceil((length - overlap) / (tile - overlap) - 1e-9))
    return [round(i * (length - tile) / (n - 1)) for i in range(n)]

def thousandths(box, size): return [round(1000 * v / size[i % 2]) for i, v in enumerate(box)]

def sheet(a):
    inside = checkout_of(a.out)
    if inside: sys.exit(f"{a.out} is inside the Git checkout {inside}: scans may never be committed, so they go elsewhere")
    if a.at and a.zoom: sys.exit("--at is as large as a picture can be, so it takes no --zoom")
    s = Sheet(a.file, a.page, a.turn)
    W, H = s.size
    folder = pathlib.Path(a.out).expanduser() / (re.sub(r"[^\w.-]+", "-", pathlib.Path(a.file).stem) + f"-page{a.page}" + (f"-turned{a.turn}" if a.turn else ""))
    # which may be there already, and a link
    inside = checkout_of(folder)
    if inside: sys.exit(f"{folder} leads into the Git checkout {inside}: scans may never be committed, so they go elsewhere")
    for old in (folder.iterdir() if folder.is_dir() else ()):
        if old.is_symlink(): sys.exit(f"{old} is a link, and what is written there would go elsewhere")
    room = a.wide - MARGIN
    small = letters(s.image)
    faint = small is not None and small < FEWEST
    if a.at:
        if not (0 <= a.at[0] < a.at[2] <= 1000 and 0 <= a.at[1] < a.at[3] <= 1000): sys.exit("--at LEFT TOP RIGHT BOTTOM, each from 0 to 1000 thousandths of the sheet")
        box = [v * n / 1000 for v, n in zip(a.at, (W, H, W, H))]
        zoom = min(room / (box[2] - box[0]), room / (box[3] - box[1]), 8)
        folder.mkdir(parents=True, exist_ok=True)
        file = folder / ("at-" + "-".join(f"{v:g}" for v in a.at) + ".png")
        ruled(s.cut(box, zoom), box, s.size).save(file)
        print(f"{file}: {zoom:.2f} times the scan's own dots" + (f", its letters about {small * zoom:.0f} pixels tall" if small else ""))
        if small and small * zoom < LETTER * .7: print("BEWARE: too small to read: ask for a smaller place")
        if faint: print(f"BEWARE: the scan's letters are only about {small:.0f} dots tall, and enlarging adds nothing to them")
        return not (small and small * zoom < LETTER * .7) and not faint
    zoom = a.zoom or min(4, max(LETTER / small, .25) if small else 1)
    tile = room / zoom
    # what is smaller than the overlap is whole in some tile
    overlap = tile / 5
    xs, ys = (spans(n, min(tile, n), overlap) for n in (W, H))
    if len(xs) * len(ys) > 200: sys.exit(f"{len(xs) * len(ys)} pictures: choose a smaller --zoom than {zoom:.2f}")
    folder.mkdir(parents=True, exist_ok=True)
    # an earlier cut in other sizes would pass for part of this one
    for old in folder.glob("r*c*.png"):
        if re.fullmatch(r"r\d+c\d+\.png", old.name): old.unlink()
    rows, empty = [], []
    k = min(1, room / max(W, H))
    over = Image.merge("RGB", [ruled(s.cut((0, 0, W, H), k), (0, 0, W, H), s.size)] * 3); d = ImageDraw.Draw(over)
    for j, y in enumerate(ys, 1):
        for i, x in enumerate(xs, 1):
            box = (x, y, min(W, x + tile), min(H, y + tile)); name = f"r{j}c{i}"
            where = thousandths(box, s.size)
            image = s.cut(box, zoom)
            # only what is as even as paper is left out, not what is faint
            if np.ptp(np.asarray(image.reduce(4) if min(image.size) > 8 else image, float)) < 12: empty.append(f"{name} ({where[0]} to {where[2]}, {where[1]} to {where[3]})"); continue
            ruled(image, box, s.size).save(folder / f"{name}.png")
            rows.append((name, where))
            corner = [MARGIN + v * k for v in box]
            d.rectangle(corner, outline=((200, 0, 0), (0, 90, 200))[(i + j) % 2]); d.text((corner[0] + 4 + 12 * (j % 2), corner[1] + 4), name, fill=(200, 0, 0))
    over.save(folder / "overview.png")
    told = f"letters about {small:.0f} dots tall in the scan, {small * zoom:.0f} here" if small else "how tall its letters are can't be told, so look whether they can be read, or give --zoom"
    text = [f"# {pathlib.Path(a.file).name}, page {a.page}" + (f", turned {a.turn} degrees clockwise" if a.turn else ""), "",
            f"{W} x {H} dots, {zoom:.2f} times as large here; {told}. A scan: never commit it.", "",
            "Places are in thousandths of the sheet's width and height from its top left, as along the edges of each picture. `overview.png` shows them all. Row, column:", "",
            "| Picture | across | down |", "|---|---|---|", *(f"| {n}.png | {b[0]} to {b[2]} | {b[1]} to {b[3]} |" for n, b in rows), "",
            f"Neighbours share {1000 * (min(W, tile) - (xs[1] - xs[0] if len(xs) > 1 else 0)) / W if len(xs) > 1 else 0:.0f} thousandths across and {1000 * (min(H, tile) - (ys[1] - ys[0])) / H if len(ys) > 1 else 0:.0f} down.",
            *([f"Nothing is on {', '.join(empty)}."] if empty else []), "", "One place larger: `fxmatch.py sheet FILE --out FOLDER --page N --at LEFT TOP RIGHT BOTTOM`."]
    (folder / "index.md").write_text("\n".join(text) + "\n")
    print(f"{len(rows)} pictures of at most {a.wide} pixels, {told}\n{folder}/index.md says where each is" + (f"; nothing is on {', '.join(empty)}" if empty else ""))
    if faint: print(f"BEWARE: the scan's letters are only about {small:.0f} dots tall, and enlarging adds nothing to them: look for a better scan")
    return not faint and bool(small)
