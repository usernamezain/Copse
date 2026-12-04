import json
from pathlib import Path
from fontTools.ttLib import TTFont
from fontTools.pens.svgPathPen import SVGPathPen
from PIL import Image, ImageDraw
import numpy as np
from scipy import ndimage

ROOT = Path(__file__).resolve().parents[2]
BRANDING = ROOT / "branding"
BRANDING.mkdir(parents=True, exist_ok=True)

# Exact tokens from src/styles/tokens.css
CREAM = "#eef0e6"
FOREST = "#2b4a1f"
MOSS = "#6f9a4a"
SAGE = "#cfe0b8"
INK = "#1d2a17"

FONT_PATH = ROOT / "src" / "assets" / "fonts" / "font-8.woff2"


def extract_wordmark_paths(text="Copse", target_height=48.0, start_x=136.0, baseline_y=86.0):
    font = TTFont(FONT_PATH)
    upem = font["head"].unitsPerEm
    cmap = font.getBestCmap()
    glyf = font["glyf"] if "glyf" in font else None
    hmtx = font["hmtx"]
    glyph_set = font.getGlyphSet()

    # Scale so cap height (~700/1000) maps cleanly
    scale = target_height / (upem * 0.72)
    x_cursor = start_x
    letters = []

    for ch in text:
        gname = cmap[ord(ch)]
        pen = SVGPathPen(glyph_set)
        glyph_set[gname].draw(pen)
        raw_d = pen.getCommands()

        # Transform font coords (x*scale + x_cursor, baseline_y - y*scale)
        # Use a simple transform pen via fontTools TransformPen
        from fontTools.pens.transformPen import TransformPen

        svg_pen = SVGPathPen(glyph_set)
        t_pen = TransformPen(svg_pen, (scale, 0, 0, -scale, x_cursor, baseline_y))
        glyph_set[gname].draw(t_pen)
        d = svg_pen.getCommands()

        adv_width, _ = hmtx[gname]
        letters.append({"char": ch, "id": f"letter-{ch}", "d": d, "x": x_cursor})
        x_cursor += adv_width * scale + 1.5

    return letters, x_cursor


def build_svgs():
    # Symbol on 128x128 viewBox (Concept A: Copse Grove — 3 staggered persistent layers + leaf-notch)
    symbol_elements = [
        {
            "id": "layer-back",
            "type": "rect",
            "x": 18,
            "y": 14,
            "width": 68,
            "height": 82,
            "rx": 18,
            "fill": SAGE,
        },
        {
            "id": "layer-mid",
            "type": "rect",
            "x": 30,
            "y": 26,
            "width": 68,
            "height": 82,
            "rx": 18,
            "fill": MOSS,
        },
        {
            "id": "layer-front",
            "type": "rect",
            "x": 42,
            "y": 38,
            "width": 68,
            "height": 82,
            "rx": 18,
            "fill": FOREST,
        },
        {
            "id": "clasp-dot",
            "type": "circle",
            "cx": 76,
            "cy": 64,
            "r": 11,
            "fill": CREAM,
        },
    ]

    symbol_svg_lines = [
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128" width="128" height="128">',
    ]
    for el in symbol_elements:
        if el["type"] == "rect":
            symbol_svg_lines.append(
                f'  <rect id="{el["id"]}" x="{el["x"]}" y="{el["y"]}" width="{el["width"]}" height="{el["height"]}" rx="{el["rx"]}" fill="{el["fill"]}"/>'
            )
        else:
            symbol_svg_lines.append(
                f'  <circle id="{el["id"]}" cx="{el["cx"]}" cy="{el["cy"]}" r="{el["r"]}" fill="{el["fill"]}"/>'
            )
    symbol_svg_lines.append("</svg>")
    (BRANDING / "logo-symbol.svg").write_text("\n".join(symbol_svg_lines) + "\n", encoding="utf-8")

    # Mono SVG (single ink/currentColor silhouette with cutouts)
    mono_svg = """<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128" width="128" height="128">
  <rect x="18" y="14" width="68" height="82" rx="18" fill="currentColor" opacity="0.35"/>
  <rect x="30" y="26" width="68" height="82" rx="18" fill="currentColor" opacity="0.65"/>
  <rect x="42" y="38" width="68" height="82" rx="18" fill="currentColor"/>
  <circle cx="76" cy="64" r="11" fill="#eef0e6"/>
</svg>
"""
    (BRANDING / "logo-mono.svg").write_text(mono_svg, encoding="utf-8")

    # Lockup SVG (symbol + Fraunces outlined wordmark)
    letters, end_x = extract_wordmark_paths("Copse", target_height=52.0, start_x=140.0, baseline_y=86.0)
    total_w = int(np.ceil(end_x + 16))
    lockup_lines = [
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {total_w} 128" width="{total_w}" height="128">',
        '  <g id="symbol">',
    ]
    for el in symbol_elements:
        if el["type"] == "rect":
            lockup_lines.append(
                f'    <rect id="{el["id"]}" x="{el["x"]}" y="{el["y"]}" width="{el["width"]}" height="{el["height"]}" rx="{el["rx"]}" fill="{el["fill"]}"/>'
            )
        else:
            lockup_lines.append(
                f'    <circle id="{el["id"]}" cx="{el["cx"]}" cy="{el["cy"]}" r="{el["r"]}" fill="{el["fill"]}"/>'
            )
    lockup_lines.append("  </g>")
    lockup_lines.append('  <g id="wordmark">')
    for l in letters:
        lockup_lines.append(f'    <path id="{l["id"]}" d="{l["d"]}" fill="{FOREST}"/>')
    lockup_lines.append("  </g>")
    lockup_lines.append("</svg>")
    (BRANDING / "logo-lockup.svg").write_text("\n".join(lockup_lines) + "\n", encoding="utf-8")

    return symbol_elements, letters, total_w


def hex_to_rgba(h, a=255):
    h = h.lstrip("#")
    return (int(h[0:2], 16), int(h[2:4], 16), int(h[4:6], 16), a)


def draw_concept_a(draw, ox, oy, s):
    # Concept A: Copse Grove (3 staggered rounded rects + cream clasp dot)
    draw.rounded_rectangle([ox + 18*s, oy + 14*s, ox + 86*s, oy + 96*s], radius=18*s, fill=hex_to_rgba(SAGE))
    draw.rounded_rectangle([ox + 30*s, oy + 26*s, ox + 98*s, oy + 108*s], radius=18*s, fill=hex_to_rgba(MOSS))
    draw.rounded_rectangle([ox + 42*s, oy + 38*s, ox + 110*s, oy + 120*s], radius=18*s, fill=hex_to_rgba(FOREST))
    draw.ellipse([ox + 65*s, oy + 53*s, ox + 87*s, oy + 75*s], fill=hex_to_rgba(CREAM))


def draw_concept_b(draw, ox, oy, s):
    # Concept B: Layered Canopies (2 stacked cards + top-right moss seal)
    draw.rounded_rectangle([ox + 20*s, oy + 28*s, ox + 94*s, oy + 110*s], radius=18*s, fill=hex_to_rgba(MOSS))
    draw.rounded_rectangle([ox + 34*s, oy + 18*s, ox + 108*s, oy + 100*s], radius=18*s, fill=hex_to_rgba(FOREST))
    draw.ellipse([ox + 80*s, oy + 14*s, ox + 112*s, oy + 46*s], fill=hex_to_rgba(SAGE))


def draw_concept_c(draw, ox, oy, s):
    # Concept C: Twin Leaves & Spine
    draw.rounded_rectangle([ox + 24*s, oy + 16*s, ox + 48*s, oy + 112*s], radius=12*s, fill=hex_to_rgba(FOREST))
    draw.rounded_rectangle([ox + 56*s, oy + 20*s, ox + 108*s, oy + 62*s], radius=20*s, fill=hex_to_rgba(MOSS))
    draw.rounded_rectangle([ox + 56*s, oy + 68*s, ox + 108*s, oy + 110*s], radius=20*s, fill=hex_to_rgba(SAGE))


def generate_contact_sheet():
    w, h = 900, 420
    img = Image.new("RGBA", (w, h), hex_to_rgba(CREAM))
    draw = ImageDraw.Draw(img)
    concepts = [
        ("A: Copse Grove (CHOSEN)", draw_concept_a),
        ("B: Layered Canopies", draw_concept_b),
        ("C: Twin Leaves", draw_concept_c),
    ]
    sizes = [128, 64, 32, 16]
    for row, (label, fn) in enumerate(concepts):
        y0 = 24 + row * 132
        x = 24
        for sz in sizes:
            # Light cell
            draw.rounded_rectangle([x, y0, x + sz + 12, y0 + sz + 12], radius=8, fill=hex_to_rgba(CREAM), outline=hex_to_rgba(FOREST, 60))
            fn(draw, x + 6, y0 + 6, sz / 128.0)
            x += sz + 22
            # Dark cell
            draw.rounded_rectangle([x, y0, x + sz + 12, y0 + sz + 12], radius=8, fill=hex_to_rgba(INK))
            fn(draw, x + 6, y0 + 6, sz / 128.0)
            x += sz + 28
        draw.text((x + 12, y0 + 48), label, fill=hex_to_rgba(INK))

    img.save(BRANDING / "concepts-contact-sheet.png")


def analyze_symbol(symbol_elements):
    # Connected-component analysis on individual masks
    print("=== MEASUREMENTS TABLE ===")
    for el in symbol_elements:
        mask = Image.new("L", (128, 128), 0)
        d = ImageDraw.Draw(mask)
        if el["type"] == "rect":
            d.rounded_rectangle(
                [el["x"], el["y"], el["x"] + el["width"], el["y"] + el["height"]],
                radius=el["rx"],
                fill=255,
            )
            bbox = (el["x"], el["y"], el["x"] + el["width"], el["y"] + el["height"])
            r = el["rx"]
        else:
            d.ellipse(
                [el["cx"] - el["r"], el["cy"] - el["r"], el["cx"] + el["r"], el["cy"] + el["r"]],
                fill=255,
            )
            bbox = (el["cx"] - el["r"], el["cy"] - el["r"], el["cx"] + el["r"], el["cy"] + el["r"])
            r = el["r"]
        arr = np.array(mask) > 127
        _, num_comp = ndimage.label(arr)
        print(f"  {el['id']:12s} | bbox={bbox} | fill={el['fill']} | r={r} | components={num_comp}")


if __name__ == "__main__":
    sym, letters, lockup_w = build_svgs()
    generate_contact_sheet()
    analyze_symbol(sym)
    print(f"Wordmark letters: {[l['id'] for l in letters]}, lockup_width={lockup_w}")
