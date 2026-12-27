#!/usr/bin/env python3
"""Build docs/ARTICLE_X.pdf — a magazine-style layout of the X article.

Reads docs/ARTICLE_X.md (single source of truth), lays it out with ReportLab:
cover page, numbered sections, captions, code cards, callout.
"""
import os
import re
from xml.sax.saxutils import escape

from reportlab.lib.pagesizes import A4
from reportlab.lib.colors import HexColor
from reportlab.lib.styles import ParagraphStyle
from reportlab.lib.enums import TA_LEFT
from reportlab.lib.units import mm
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.platypus import (BaseDocTemplate, PageTemplate, Frame, Paragraph,
                                Spacer, Image, Table, TableStyle, PageBreak,
                                Preformatted, KeepTogether, NextPageTemplate)

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
MD = os.path.join(ROOT, "docs", "ARTICLE_X.md")
OUT = os.path.join(ROOT, "docs", "ARTICLE_X.pdf")

BG = HexColor("#F4EFE6")
INK = HexColor("#181818")
GREY = HexColor("#333333")
MUTED = HexColor("#5A564E")
LINE = HexColor("#D5CEBF")
ACCENT = HexColor("#3B66FF")
SAND = HexColor("#ECE6DA")

SUP = "/System/Library/Fonts/Supplemental/"
pdfmetrics.registerFont(TTFont("Georgia", SUP + "Georgia.ttf"))
pdfmetrics.registerFont(TTFont("Georgia-Bold", SUP + "Georgia Bold.ttf"))
pdfmetrics.registerFont(TTFont("Georgia-Italic", SUP + "Georgia Italic.ttf"))
pdfmetrics.registerFont(TTFont("Menlo", "/System/Library/Fonts/Menlo.ttc", subfontIndex=0))
pdfmetrics.registerFont(TTFont("Menlo-Bold", "/System/Library/Fonts/Menlo.ttc", subfontIndex=1))

W, H = A4
ML, MR, MT, MB = 56, 56, 54, 56
FRAME_W = W - ML - MR

# ---------------------------------------------------------------- styles
s_eyebrow = ParagraphStyle("eyebrow", fontName="Helvetica-Bold", fontSize=8.5,
                           textColor=ACCENT, leading=12, spaceAfter=14)
s_title = ParagraphStyle("title", fontName="Georgia-Bold", fontSize=40, leading=45,
                         textColor=INK, spaceAfter=12)
s_dek = ParagraphStyle("dek", fontName="Helvetica", fontSize=13.5, leading=19,
                       textColor=GREY, spaceAfter=10)
s_meta = ParagraphStyle("meta", fontName="Menlo", fontSize=8.2, leading=12,
                        textColor=MUTED)
s_lede = ParagraphStyle("lede", fontName="Helvetica", fontSize=12.3, leading=18.4,
                        textColor=INK, spaceAfter=12)
s_body = ParagraphStyle("body", fontName="Helvetica", fontSize=10.4, leading=15.6,
                        textColor=INK, spaceAfter=9)
s_bullet = ParagraphStyle("bullet", parent=s_body, leftIndent=16, bulletIndent=4,
                          spaceAfter=5)
s_num = ParagraphStyle("num", parent=s_body, leftIndent=20, bulletIndent=2,
                       spaceAfter=5)
s_h2 = ParagraphStyle("h2", fontName="Georgia-Bold", fontSize=21, leading=25,
                      textColor=INK)
s_h2num = ParagraphStyle("h2num", fontName="Menlo-Bold", fontSize=9.5, leading=25,
                         textColor=ACCENT)
s_cap = ParagraphStyle("cap", fontName="Georgia-Italic", fontSize=8.8, leading=12,
                       textColor=MUTED, alignment=TA_LEFT)
s_code = ParagraphStyle("code", fontName="Menlo", fontSize=8.2, leading=11.6,
                        textColor=INK, backColor=SAND, borderColor=SAND,
                        borderWidth=0, borderPadding=(9, 10, 9, 10),
                        leftIndent=0, spaceBefore=2, spaceAfter=12)
s_callout = ParagraphStyle("callout", fontName="Helvetica", fontSize=10, leading=15,
                           textColor=INK)

# ---------------------------------------------------------------- parse
def inline(t):
    t = escape(t)
    t = re.sub(r"`([^`]+)`",
               r'<font face="Menlo" size="9">\1</font>', t)
    t = re.sub(r"\*\*(.+?)\*\*", r"<b>\1</b>", t)
    t = re.sub(r"(?<![\w*])\*(?!\s)(.+?)(?<!\s)\*(?![\w*])", r"<i>\1</i>", t)
    return t


def parse(md):
    lines = md.splitlines()
    blocks = []
    i = 0
    in_opts = False
    in_code = False
    code = []
    para = []
    bullets = []
    nums = []

    def flush_para():
        nonlocal para
        if para:
            blocks.append(("p", " ".join(para).strip()))
            para = []

    def flush_lists():
        nonlocal bullets, nums
        if bullets:
            blocks.append(("ul", bullets)); bullets = []
        if nums:
            blocks.append(("ol", nums)); nums = []

    while i < len(lines):
        l = lines[i]
        if in_code:
            if l.startswith("```"):
                blocks.append(("code", "\n".join(code))); code = []; in_code = False
            else:
                code.append(l)
            i += 1
            continue
        if l.startswith("**Title options**"):
            in_opts = True; i += 1; continue
        if in_opts:
            if l.strip() == "":
                in_opts = False
            i += 1; continue
        if l.startswith("**Cover**"):
            i += 1; continue
        if l.startswith("```"):
            flush_para(); flush_lists(); in_code = True; i += 1; continue
        if l.startswith("# "):
            flush_para(); flush_lists(); blocks.append(("h1", l[2:])); i += 1; continue
        if l.startswith("## "):
            flush_para(); flush_lists(); blocks.append(("h2", l[3:])); i += 1; continue
        if l.startswith("!["):
            flush_para(); flush_lists()
            m = re.match(r"!\[(.*?)\]\((.*?)\)", l)
            blocks.append(("img", m.group(1), m.group(2))); i += 1; continue
        if l.strip() == "---":
            i += 1; continue
        m = re.match(r"^[-*] (.*)$", l)
        if m:
            flush_para(); nums and flush_lists()
            bullets.append(m.group(1)); i += 1; continue
        m = re.match(r"^(\d+)\. (.*)$", l)
        if m:
            flush_para(); bullets and flush_lists()
            nums.append((m.group(1), m.group(2))); i += 1; continue
        if l.strip() == "":
            flush_para(); flush_lists(); i += 1; continue
        if l.startswith("#"):  # hashtags line
            flush_para(); flush_lists(); blocks.append(("tags", l)); i += 1; continue
        para.append(l); i += 1
    flush_para(); flush_lists()
    return blocks


# ---------------------------------------------------------------- background
def bg(canv, doc):
    canv.saveState()
    canv.setFillColor(BG)
    canv.rect(0, 0, W, H, stroke=0, fill=1)
    canv.restoreState()


def cover_page(canv, doc):
    bg(canv, doc)


def body_page(canv, doc):
    bg(canv, doc)
    canv.saveState()
    canv.setStrokeColor(LINE); canv.setLineWidth(0.6)
    canv.line(ML, 40, W - MR, 40)
    canv.setFont("Menlo", 7.4); canv.setFillColor(MUTED)
    canv.drawString(ML, 27, "ANIMA Studio  ·  85.8% on LongMemEval-S  ·  Dec 27, 2026")
    canv.drawRightString(W - MR, 27, str(doc.page))
    canv.restoreState()


# ---------------------------------------------------------------- build
def build():
    md = open(MD, encoding="utf-8").read()
    blocks = parse(md)

    doc = BaseDocTemplate(OUT, pagesize=A4,
                          leftMargin=ML, rightMargin=MR,
                          topMargin=MT, bottomMargin=MB,
                          title="85.8% on LongMemEval-S — ANIMA Studio",
                          author="MrFelt0385")
    f_cover = Frame(ML, MB, FRAME_W, H - MT - MB, id="cover",
                    leftPadding=0, rightPadding=0, topPadding=0, bottomPadding=0)
    f_body = Frame(ML, MB, FRAME_W, H - MT - MB, id="body",
                   leftPadding=0, rightPadding=0, topPadding=0, bottomPadding=0)
    doc.addPageTemplates([
        PageTemplate(id="cover", frames=[f_cover], onPage=cover_page),
        PageTemplate(id="body", frames=[f_body], onPage=body_page),
    ])

    story = []
    # --- cover
    story.append(Spacer(1, 26))
    story.append(Paragraph("ANIMA STUDIO&nbsp;&nbsp;·&nbsp;&nbsp;TECHNICAL ARTICLE", s_eyebrow))

    title = next(b[1] for b in blocks if b[0] == "h1")
    story.append(Paragraph(inline(title), s_title))
    story.append(Spacer(1, 2))
    story.append(Paragraph(
        "A Rust memory engine — a journal, dated facts, topics — and the dead ends that "
        "got it to 85.8% on LongMemEval-S.", s_dek))
    story.append(Spacer(1, 14))

    # cover image
    cover = os.path.join(ROOT, "docs", "assets", "social-preview.png")
    if os.path.exists(cover):
        img = Image(cover, width=FRAME_W, height=FRAME_W * 640 / 1280)
        story.append(img)
    story.append(Spacer(1, 12))
    story.append(Paragraph("MIT&nbsp;&nbsp;·&nbsp;&nbsp;Dec 27, 2026", s_meta))
    story.append(NextPageTemplate("body"))
    story.append(PageBreak())

    # --- body
    num = 0
    first_para = True
    pending = None

    def emit(flow):
        nonlocal pending
        if pending is not None:
            story.append(KeepTogether([pending, Spacer(1, 8), flow]))
            pending = None
        else:
            story.append(flow)

    i = 0
    while i < len(blocks):
        b = blocks[i]
        kind = b[0]
        if kind == "h1":
            i += 1; continue
        if kind == "h2":
            num += 1
            tbl = Table([[Paragraph("%02d" % num, s_h2num), Paragraph(inline(b[1]), s_h2)]],
                        colWidths=[34, FRAME_W - 34])
            tbl.setStyle(TableStyle([
                ("VALIGN", (0, 0), (-1, -1), "TOP"),
                ("LEFTPADDING", (0, 0), (-1, -1), 0),
                ("RIGHTPADDING", (0, 0), (-1, -1), 0),
                ("TOPPADDING", (0, 0), (-1, -1), 0),
                ("BOTTOMPADDING", (0, 0), (-1, -1), 6),
                ("LINEBELOW", (0, 0), (-1, -1), 0.6, LINE),
            ]))
            if pending is not None:
                story.append(Spacer(1, 10)); story.append(pending)
            pending = tbl
            i += 1; continue
        if kind == "p":
            st = s_lede if first_para and num == 0 else s_body
            text = b[1]
            if text.startswith("**Read the fine print.**"):
                tbl = Table([[Paragraph(inline(text), s_callout)]], colWidths=[FRAME_W])
                tbl.setStyle(TableStyle([
                    ("BACKGROUND", (0, 0), (-1, -1), SAND),
                    ("LINEBEFORE", (0, 0), (0, -1), 2.4, ACCENT),
                    ("LEFTPADDING", (0, 0), (-1, -1), 12),
                    ("RIGHTPADDING", (0, 0), (-1, -1), 12),
                    ("TOPPADDING", (0, 0), (-1, -1), 9),
                    ("BOTTOMPADDING", (0, 0), (-1, -1), 9),
                ]))
                emit(tbl); story.append(Spacer(1, 10))
            elif text.startswith("**MIT**"):
                story.append(Spacer(1, 4))
                emit(Paragraph(inline(text), s_meta))
                story.append(Spacer(1, 14))
            elif text.startswith("https://github.com"):
                emit(Paragraph(
                    '<font face="Menlo" size="9" color="#3B66FF">%s</font>' % escape(text), s_body))
            else:
                emit(Paragraph(inline(text), st))
            first_para = False
            i += 1; continue
        if kind == "ul":
            for k, item in enumerate(b[1]):
                par = Paragraph(inline(item), s_bullet, bulletText="•")
                if k == 0: emit(par)
                else: story.append(par)
            story.append(Spacer(1, 6))
            i += 1; continue
        if kind == "ol":
            for k, (n, item) in enumerate(b[1]):
                par = Paragraph(inline(item), s_num, bulletText=n + ".")
                if k == 0: emit(par)
                else: story.append(par)
            story.append(Spacer(1, 6))
            i += 1; continue
        if kind == "code":
            emit(Preformatted(b[1], s_code))
            i += 1; continue
        if kind == "tags":
            story.append(Spacer(1, 6))
            emit(Paragraph('<font color="#3B66FF">%s</font>' % escape(b[1]), s_meta))
            i += 1; continue
        if kind == "img":
            cap, path = b[1], b[2]
            pth = os.path.join(ROOT, path)
            from PIL import Image as PILImage
            iw, ih = PILImage.open(pth).size
            w = FRAME_W * 0.88 if iw >= ih else FRAME_W * 0.76
            h = w * ih / iw
            im = Image(pth, width=w, height=h)
            blk = [im, Spacer(1, 5), Paragraph(inline(cap), s_cap)]
            if pending is not None:
                story.append(Spacer(1, 4))
                story.append(KeepTogether([pending, Spacer(1, 8)] + blk))
                pending = None
            else:
                story.append(Spacer(1, 4))
                story.append(KeepTogether(blk))
            story.append(Spacer(1, 12))
            i += 1; continue
        i += 1

    doc.build(story)
    print("pdf ok:", OUT, os.path.getsize(OUT), "bytes")


if __name__ == "__main__":
    build()
