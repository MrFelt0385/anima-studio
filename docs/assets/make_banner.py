#!/usr/bin/env python3
"""ANIMA Studio banners — the tree illustration as medallion (the logo) + text.

Outputs (in docs/assets/):
  banner.png           2560 x 800   (README, GitHub)
  social-preview.png   1280 x 640   (GitHub social preview, X article cover)
  banner.svg           2560 x 800   (vector text + embedded medallion)
"""
import base64, io, os
from PIL import Image, ImageDraw, ImageFont, ImageFilter

HERE = os.path.dirname(os.path.abspath(__file__))
ART = os.path.join(HERE, "anima-illustration.png")

BG, INK, ACCENT = "#F4EFE6", "#1C1A17", "#3B66FF"
MUTED, LINE, CHIP_BG = "#5A564E", "#D2CCC0", "#E8ECFF"
NY = "/System/Library/Fonts/Supplemental/Baskerville.ttc"
SF = "/System/Library/Fonts/SFNS.ttf"

TITLE = "ANIMA Studio"
SUB = "A living, verbatim-first memory for AI assistants"
CHIPS = ["Rust core", "Local & free", "No cloud, no account", "No LLM in the core", "MIT"]
CHIPS_SHORT = ["Rust core", "Local & free", "No LLM in the core"]
STATS = "0.858 on LongMemEval-S  ·  0.914 oracle context"
URL = "github.com/MrFelt0385/anima-studio"


def F(size, weight="Regular", family=SF):
    size = int(round(size))
    if family == NY:
        return ImageFont.truetype(family, size, index=1 if weight in ("Bold", "Semibold") else 0)
    f = ImageFont.truetype(family, size)
    try:
        f.set_variation_by_name(weight)
    except Exception:
        pass
    return f


def circle_art(diameter):
    """The illustration cropped square around the tree, masked into a circle (4x supersample)."""
    im = Image.open(ART).convert("RGB")
    w, h = im.size
    side = min(w, h)
    im = im.crop(((w - side) // 2, (h - side) // 2, (w - side) // 2 + side, (h - side) // 2 + side))
    # a little breathing room: the square sits on a paper-coloured margin, so the crown is not clipped
    pad = int(side * 0.06)
    cs = side + 2 * pad
    canvas = im.resize((cs, cs), Image.LANCZOS).filter(ImageFilter.GaussianBlur(side * 0.03))
    # feather the square's edges so no rectangle shows inside the circle
    feather = int(side * 0.10)
    fm = Image.new("L", (side, side), 255)
    fd = ImageDraw.Draw(fm)
    for i in range(feather):
        fd.rectangle((i, i, side - 1 - i, side - 1 - i), outline=int(255 * i / feather))
    canvas.paste(im, (pad, pad), fm)
    im = canvas
    ss = 4
    big = im.resize((diameter * ss, diameter * ss), Image.LANCZOS)
    mask = Image.new("L", (diameter * ss, diameter * ss), 0)
    ImageDraw.Draw(mask).ellipse((0, 0, diameter * ss - 1, diameter * ss - 1), fill=255)
    out = Image.new("RGBA", (diameter * ss, diameter * ss), (0, 0, 0, 0))
    out.paste(big, (0, 0), mask)
    return out.resize((diameter, diameter), Image.LANCZOS)


def params(W, H):
    if H >= 700:  # 2560 x 800
        return dict(mx=96, r=300, ring=8, gap=64, title=170, sub=58, chip=40, chip_h=70,
                    chip_pad=28, chip_gap=20, chips=CHIPS, y_title=296, y_sub=388, y_chips=432,
                    y_line=612, lw=4, stat=40, y_stat=672, y_url=672, url_anchor="rs")
    return dict(mx=48, r=232, ring=6, gap=48, title=92, sub=30, chip=22, chip_h=40,
                chip_pad=16, chip_gap=12, chips=CHIPS_SHORT, y_title=240, y_sub=288, y_chips=314,
                y_line=430, lw=2, stat=22, y_stat=472, y_url=516, url_anchor="ls")


def render(W, H, out):
    P = params(W, H)
    im = Image.new("RGB", (W, H), BG)
    d = ImageDraw.Draw(im)
    cx, cy = P["mx"] + P["r"], H // 2
    med = circle_art(2 * P["r"])
    im.paste(med, (cx - P["r"], cy - P["r"]), med)
    d.ellipse((cx - P["r"], cy - P["r"], cx + P["r"], cy + P["r"]), outline=ACCENT, width=P["ring"])

    tx = cx + P["r"] + P["gap"]
    d.text((tx, P["y_title"]), TITLE, font=F(P["title"], "Bold", NY), fill=INK, anchor="ls")
    d.text((tx, P["y_sub"]), SUB, font=F(P["sub"], "Regular"), fill=MUTED, anchor="ls")

    fchip = F(P["chip"], "Semibold")
    x = tx
    for t in P["chips"]:
        w = d.textlength(t, font=fchip)
        d.rounded_rectangle((x, P["y_chips"], x + w + 2 * P["chip_pad"], P["y_chips"] + P["chip_h"]),
                            radius=P["chip_h"] / 2, fill=CHIP_BG)
        d.text((x + P["chip_pad"], P["y_chips"] + P["chip_h"] / 2), t, font=fchip, fill=ACCENT, anchor="lm")
        x += w + 2 * P["chip_pad"] + P["chip_gap"]

    d.line((tx, P["y_line"], W - P["mx"], P["y_line"]), fill=LINE, width=P["lw"])
    fstat = F(P["stat"], "Regular")
    d.text((tx, P["y_stat"]), STATS, font=fstat, fill=MUTED, anchor="ls")
    d.text((W - P["mx"] if P["url_anchor"] == "rs" else tx, P["y_url"]), URL, font=fstat, fill=ACCENT, anchor=P["url_anchor"])

    im.save(out, optimize=True)
    return P, [d.textlength(t, font=fchip) for t in CHIPS]


def esc(t):
    return t.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")


def svg(P, chip_w, out, W=2560, H=800):
    """Vector text over the embedded medallion (matches the PNG layout)."""
    buf = io.BytesIO()
    circle_art(2 * P["r"]).save(buf, format="PNG", optimize=True)
    b64 = base64.b64encode(buf.getvalue()).decode()
    cx, cy = P["mx"] + P["r"], H // 2
    tx = cx + P["r"] + P["gap"]
    e = []
    e.append(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {W} {H}" width="{W}" height="{H}" role="img" aria-label="{esc(TITLE)} — {esc(SUB)}">')
    e.append(f'<rect width="{W}" height="{H}" fill="{BG}"/>')
    e.append(f'<image x="{cx-P["r"]}" y="{cy-P["r"]}" width="{2*P["r"]}" height="{2*P["r"]}" href="data:image/png;base64,{b64}"/>')
    e.append(f'<circle cx="{cx}" cy="{cy}" r="{P["r"]}" fill="none" stroke="{ACCENT}" stroke-width="{P["ring"]}"/>')
    e.append(f'<text x="{tx}" y="{P["y_title"]}" font-family="Baskerville, Georgia, \'Times New Roman\', serif" font-weight="bold" font-size="{P["title"]}" fill="{INK}">{esc(TITLE)}</text>')
    e.append(f'<text x="{tx}" y="{P["y_sub"]}" font-family="-apple-system, Helvetica Neue, Segoe UI, Arial, sans-serif" font-size="{P["sub"]}" fill="{MUTED}">{esc(SUB)}</text>')
    x = tx
    for t, w in zip(P["chips"], chip_w):
        e.append(f'<rect x="{x}" y="{P["y_chips"]}" width="{w+2*P["chip_pad"]:.0f}" height="{P["chip_h"]}" rx="{P["chip_h"]/2:.0f}" fill="{CHIP_BG}"/>')
        e.append(f'<text x="{x+P["chip_pad"]}" y="{P["y_chips"]+P["chip_h"]/2+P["chip"]*0.35:.0f}" font-family="-apple-system, Helvetica Neue, Segoe UI, Arial, sans-serif" font-weight="600" font-size="{P["chip"]}" fill="{ACCENT}">{esc(t)}</text>')
        x += w + 2 * P["chip_pad"] + P["chip_gap"]
    e.append(f'<line x1="{tx}" y1="{P["y_line"]}" x2="{W-P["mx"]}" y2="{P["y_line"]}" stroke="{LINE}" stroke-width="{P["lw"]}"/>')
    e.append(f'<text x="{tx}" y="{P["y_stat"]}" font-family="-apple-system, Helvetica Neue, Segoe UI, Arial, sans-serif" font-size="{P["stat"]}" fill="{MUTED}">{esc(STATS)}</text>')
    e.append(f'<text x="{W-P["mx"]}" y="{P["y_stat"]}" text-anchor="end" font-family="-apple-system, Helvetica Neue, Segoe UI, Arial, sans-serif" font-size="{P["stat"]}" fill="{ACCENT}">{esc(URL)}</text>')
    e.append('</svg>')
    open(out, "w").write("\n".join(e))


if __name__ == "__main__":
    P, cw = render(2560, 800, os.path.join(HERE, "banner.png"))
    render(1280, 640, os.path.join(HERE, "social-preview.png"))
    svg(P, cw, os.path.join(HERE, "banner.svg"))
    print("banners ok")
