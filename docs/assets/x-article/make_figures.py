#!/usr/bin/env python3
"""Generate the figures of the X article (ANIMA Studio charte: beige #F4EFE6, cobalt #3B66FF)."""
from PIL import Image, ImageDraw, ImageFont
import os

HERE = os.path.dirname(os.path.abspath(__file__))
BG = "#F4EFE6"
INK = "#181818"
GREY = "#333333"
MUTED = "#5A564E"
LINE = "#D5CEBF"
ACCENT = "#3B66FF"
WHITE = "#FFFFFF"
SAND = "#ECE6DA"
RUST = "#A14A32"

SF = "/System/Library/Fonts/SFNS.ttf"
NY = "/System/Library/Fonts/Supplemental/Baskerville.ttc"  # PIL renders the New York variable font badly (H, g, n)
MENLO = "/System/Library/Fonts/Menlo.ttc"


def F(size, weight="Regular", family=SF):
    if family == NY:  # a .ttc collection: 0 regular, 1 bold
        return ImageFont.truetype(family, size, index=1 if weight in ("Bold", "Semibold") else 0)
    f = ImageFont.truetype(family, size)
    try:
        f.set_variation_by_name(weight)
    except Exception:
        pass
    return f


def title(d, x, y, text, size=48, w="Bold"):
    d.text((x, y), text, font=F(size, w, NY), fill=INK)


def sub(d, x, y, text, size=22, color=MUTED):
    d.text((x, y), text, font=F(size, "Regular"), fill=color)


def rbox(d, x0, y0, x1, y1, r=18, fill=WHITE, outline=LINE, width=2):
    d.rounded_rectangle([x0, y0, x1, y1], radius=r, fill=fill, outline=outline, width=width)


def arrow_down(d, x, y0, y1, color=LINE, w=3):
    d.line([(x, y0), (x, y1 - 10)], fill=color, width=w)
    d.polygon([(x - 8, y1 - 12), (x + 8, y1 - 12), (x, y1)], fill=color)


def arrow_right(d, x0, x1, y, color=LINE, w=3):
    d.line([(x0, y), (x1 - 10, y)], fill=color, width=w)
    d.polygon([(x1 - 12, y - 8), (x1 - 12, y + 8), (x1, y)], fill=color)


def footer(d, W, H, text="github.com/MrFelt0385/anima-studio"):
    d.line([(64, H - 54), (W - 64, H - 54)], fill=LINE, width=2)
    d.text((64, H - 42), text, font=F(18, "Regular", MENLO), fill=MUTED)


# ---------------------------------------------------------------- fig 1
def fig_glance():
    W, H = 1200, 660
    im = Image.new("RGB", (W, H), BG)
    d = ImageDraw.Draw(im)
    title(d, 64, 48, "ANIMA Studio — at a glance")
    sub(d, 64, 112, "LongMemEval-S  ·  500 questions  ·  reader at $0.13 / Mtok")
    cards = [
        ("85.8%", "LongMemEval-S", "429 / 500, routed prompts"),
        ("91.4%", "the oracle", "gold sessions handed in"),
        ("0.960", "recall@5", "retrieval is not the bottleneck"),
        ("1,000", "tokens", "the wake packet"),
        ("0", "LLM calls", "inside the engine"),
        ("185", "tests", "all green"),
    ]
    gap = 24
    cw = (W - 128 - 2 * gap) // 3
    ch = 190
    for i, (num, lab, cap) in enumerate(cards):
        cx = 64 + (i % 3) * (cw + gap)
        cy = 170 + (i // 3) * (ch + gap)
        rbox(d, cx, cy, cx + cw, cy + ch)
        d.text((cx + 28, cy + 26), num, font=F(58, "Bold"), fill=ACCENT if i < 3 else INK)
        d.text((cx + 28, cy + 102), lab, font=F(24, "Semibold"), fill=INK)
        d.text((cx + 28, cy + 136), cap, font=F(18, "Regular"), fill=MUTED)
    footer(d, W, H)
    im.save(os.path.join(HERE, "fig-01-at-a-glance.png"))


# ---------------------------------------------------------------- fig 2
def fig_arch():
    W, H = 1200, 900
    im = Image.new("RGB", (W, H), BG)
    d = ImageDraw.Draw(im)
    title(d, 64, 40, "The engine, end to end")
    sub(d, 64, 104, "one journal is the only truth  ·  no model inside the core")

    cx = W // 2
    # your messages
    rbox(d, cx - 140, 160, cx + 140, 216, r=28, fill=SAND, outline=LINE)
    d.text((cx, 188), "your messages", font=F(22, "Semibold"), fill=INK, anchor="mm")
    arrow_down(d, cx, 216, 250)

    # journal
    rbox(d, 150, 250, W - 150, 360, r=20, fill=WHITE)
    d.text((cx, 285), "JOURNAL", font=F(30, "Bold", MENLO), fill=ACCENT, anchor="mm")
    d.text((cx, 325), "append-only  ·  hash-chained  ·  fact · proof · supersession · rejection",
           font=F(19, "Regular"), fill=MUTED, anchor="mm")

    # three branches
    for x in (x0 := 300, cx, W - 300):
        arrow_down(d, x, 360, 420)

    boxes = [
        ("FACTS", "dated, live / superseded"),
        ("TOPICS", "Markdown: goal, next step"),
        ("PROOFS", "quote, date, chain old → new"),
    ]
    bw = 330
    for i, (b, cap) in enumerate(boxes):
        x = 64 + i * (bw + 27)
        rbox(d, x, 420, x + bw, 540)
        d.text((x + bw // 2, 462), b, font=F(26, "Bold", MENLO), fill=INK, anchor="mm")
        d.text((x + bw // 2, 505), cap, font=F(17, "Regular"), fill=MUTED, anchor="mm")

    # to wake packet : the three branches converge
    d.line([(229, 540), (229, 575)], fill=LINE, width=3)
    d.line([(W - 229, 540), (W - 229, 575)], fill=LINE, width=3)
    d.line([(cx, 540), (cx, 575)], fill=LINE, width=3)
    d.line([(229, 575), (W - 229, 575)], fill=LINE, width=3)
    arrow_down(d, cx, 575, 600)
    rbox(d, 150, 600, W - 150, 690, r=20, fill=SAND)
    d.text((cx, 630), "WAKE PACKET", font=F(30, "Bold", MENLO), fill=INK, anchor="mm")
    d.text((cx, 665), "1,000 tokens  ·  same order every time", font=F(19, "Regular"), fill=MUTED, anchor="mm")

    arrow_down(d, cx, 690, 740)
    rbox(d, cx - 170, 740, cx + 170, 800, r=28, fill=ACCENT, outline=ACCENT)
    d.text((cx, 770), "your agent", font=F(24, "Bold"), fill=WHITE, anchor="mm")

    d.text((W - 64, 760), '"why do you believe this?"', font=F(19, "Regular"), fill=MUTED, anchor="rm")
    d.text((W - 64, 788), "→ anima why <ref>", font=F(19, "Semibold", MENLO), fill=ACCENT, anchor="rm")

    footer(d, W, H)
    im.save(os.path.join(HERE, "fig-02-architecture.png"))


# ---------------------------------------------------------------- fig 3
def fig_scores():
    W, H = 1200, 860
    im = Image.new("RGB", (W, H), BG)
    d = ImageDraw.Draw(im)
    title(d, 64, 40, "The whole ladder, 500 questions")
    sub(d, 64, 104, 'LongMemEval-S  ·  same reader, same judge  ·  "self-judged": reader = judge')

    rows = [
        ("simple pipeline", 47.2, LINE, INK),
        ("selector — BM25 + dense, top-5", 77.2, LINE, INK),
        ("two-pass reading — the evidence table", 81.4, "#B9BECF", INK),
        ("+ temporal window, dates, occurrences", 85.0, "#7F97FF", INK),
        ("+ routed reader prompts", 85.8, ACCENT, ACCENT),
        ("oracle — gold sessions handed in", 91.4, INK, INK),
        ("frontier reader on the same context (projected)", 92.0, MUTED, MUTED),
    ]
    top = 190
    rh = 76
    x0, x1 = 520, 1040
    label_w = 420
    for i, (lab, val, col, tcol) in enumerate(rows):
        y = top + i * rh
        d.text((64, y + 22), lab, font=F(21, "Semibold" if i == 4 else "Regular"), fill=tcol, anchor="lm")
        # track
        d.rounded_rectangle([x0, y + 12, x1, y + 44], radius=16, fill="#EDE8DC")
        w = int((x1 - x0) * val / 100.0)
        d.rounded_rectangle([x0, y + 12, x0 + w, y + 44], radius=16, fill=col)
        d.text((x1 + 24, y + 28), f"{val:.1f}%", font=F(24, "Bold", MENLO), fill=tcol, anchor="lm")

    footer(d, W, H)
    im.save(os.path.join(HERE, "fig-03-scores.png"))


# ---------------------------------------------------------------- fig 4
def fig_graveyard():
    W, H = 1200, 1080
    im = Image.new("RGB", (W, H), BG)
    d = ImageDraw.Draw(im)
    title(d, 64, 40, "What died — sixteen dead ends")
    sub(d, 64, 104, "every idea tested on top of the evidence table, with its verdict")

    neg = [
        ("ingestion ledger — 3 forms", "−3.9 · −1.4 · −3.1"),
        ("question-type routing", "−3.3"),
        ("answering from the table alone", "−2.5"),
        ("a 40-word quote", "−2.2"),
        ("role-aware packing", "−1.9"),
        ("a verdict column per row", "−1.7"),
        ("four status values", "−0.9"),
        ("relative dates resolved inline", "−0.8"),
        ("a verification pass", "−0.6"),
        ("exhaustive sweep for counting", "−0.3"),
        ("pre-computed counts", "−0.3"),
    ]
    mid = [("k = 8 sessions", "+0.8 — nothing")]
    late = [
        ("best-of-3 vote", "projected 0.825"),
        ("tool-using planner–reader", "no effect"),
        ("entity expansion", "+4 / 133, p = 0.29"),
        ("counting prompt over the registry", "174 → 174"),
    ]

    y = 180
    rh = 46
    d.text((64, 150), "idea", font=F(18, "Semibold"), fill=MUTED)
    d.text((W - 64, 150), "autopsy", font=F(18, "Semibold"), fill=MUTED, anchor="ra")

    def row(lab, val, col):
        nonlocal y
        d.line([(64, y + rh - 2), (W - 64, y + rh - 2)], fill="#E7E1D3", width=1)
        d.text((64, y + 21), lab, font=F(22, "Regular"), fill=INK, anchor="lm")
        d.text((W - 64, y + 21), val, font=F(22, "Semibold", MENLO), fill=col, anchor="rm")
        y += rh

    for lab, val in neg:
        row(lab, val, RUST)
    # separator
    y += 8
    d.line([(64, y), (W - 64, y)], fill=LINE, width=2)
    y += 12
    for lab, val in mid:
        row(lab, val, MUTED)
    y += 8
    d.line([(64, y), (W - 64, y)], fill=LINE, width=2)
    y += 12
    for lab, val in late:
        row(lab, val, MUTED if "effect" in val or "projected" in val or "174" in val else RUST)
    footer(d, W, H)
    im.save(os.path.join(HERE, "fig-05-graveyard.png"))


# ---------------------------------------------------------------- fig 5
def fig_twopass():
    W, H = 1200, 700
    im = Image.new("RGB", (W, H), BG)
    d = ImageDraw.Draw(im)
    title(d, 64, 40, "The gesture that paid: write first, answer second")
    sub(d, 64, 104, "one reader, two calls, same context  ·  +6.9 points (p = 0.003) · +6.1 on a fresh sample (p = 0.007)")

    # left panel : evidence table
    rbox(d, 64, 170, 700, 560)
    d.text((94, 200), "PASS 1 — the evidence table", font=F(24, "Bold"), fill=INK)
    d.text((94, 240), "one row per mention  ·  date | speaker | quote | status", font=F(18, "Regular"), fill=MUTED)
    rows = [
        ("2023-05-11", "user", "\"I bought a Yamaha FG800\"", "guitar"),
        ("2023-05-20", "user", "\"sold the acoustic guitar\"", "gone"),
        ("2023-06-02", "user", "\"bought an acoustic guitar\"", "guitar"),
    ]
    yy = 290
    d.line([(94, yy - 8), (670, yy - 8)], fill=LINE, width=2)
    for r in rows:
        d.text((94, yy), r[0], font=F(17, "Regular", MENLO), fill=MUTED)
        d.text((228, yy), r[1], font=F(17, "Regular", MENLO), fill=MUTED)
        d.text((300, yy), r[2], font=F(17, "Regular", MENLO), fill=INK)
        d.text((670, yy), r[3], font=F(17, "Semibold", MENLO), fill=ACCENT, anchor="ra")
        yy += 42
    d.line([(94, yy - 6), (670, yy - 6)], fill=LINE, width=2)
    d.text((94, yy + 20), "TOTAL: 3   ·   most recent row LAST", font=F(19, "Semibold", MENLO), fill=ACCENT)
    d.text((94, yy + 56), "never invent a quote  ·  list EVERY mention", font=F(17, "Regular"), fill=MUTED)

    # arrow
    arrow_right(d, 700, 770, 365, color=ACCENT, w=4)

    # right panel
    rbox(d, 770, 170, W - 64, 560, fill=SAND)
    d.text((800, 200), "PASS 2 — the answer", font=F(24, "Bold"), fill=INK)
    lines = ["count the rows", "let the latest date win", "quote the row it comes from"]
    yy = 260
    for t in lines:
        d.text((800, yy), "→ " + t, font=F(20, "Regular"), fill=GREY)
        yy += 44
    d.text((800, 440), "the reader does not decide.", font=F(19, "Semibold"), fill=ACCENT)
    d.text((800, 472), "it writes first, then answers.", font=F(19, "Semibold"), fill=ACCENT)

    footer(d, W, H)
    im.save(os.path.join(HERE, "fig-04-two-pass.png"))


if __name__ == "__main__":
    fig_glance()
    fig_arch()
    fig_scores()
    fig_twopass()
    fig_graveyard()
    print("figures ok")
