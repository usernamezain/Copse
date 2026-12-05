import json
import subprocess
from pathlib import Path
from PIL import Image, ImageDraw
import numpy as np
from fontTools.ttLib import TTFont
from fontTools.pens.basePen import BasePen

ROOT = Path(__file__).resolve().parents[2]
BRANDING = ROOT / "branding"
TIMELINE = json.loads((BRANDING / "timeline.json").read_text(encoding="utf-8"))
FONT_PATH = ROOT / "src" / "assets" / "fonts" / "font-8.woff2"

CREAM = np.array([0xEE, 0xF0, 0xE6], dtype=np.float32)
FOREST = np.array([0x2B, 0x4A, 0x1F], dtype=np.float32)
MOSS = np.array([0x6F, 0x9A, 0x4A], dtype=np.float32)
SAGE = np.array([0xCF, 0xE0, 0xB8], dtype=np.float32)
INK = np.array([0x1D, 0x2A, 0x17], dtype=np.float32)


def solve_cubic_bezier(p1x, p1y, p2x, p2y, t):
    if t <= 0.0:
        return 0.0
    if t >= 1.0:
        return 1.0
    # Newton-Raphson for x(u) = t
    u = t
    for _ in range(8):
        x = 3 * (1 - u) ** 2 * u * p1x + 3 * (1 - u) * u**2 * p2x + u**3
        dx = 3 * (1 - u) ** 2 * p1x + 6 * (1 - u) * u * (p2x - p1x) + 3 * u**2 * (1 - p2x)
        if abs(dx) < 1e-6:
            break
        u = np.clip(u - (x - t) / dx, 0.0, 1.0)
    return float(3 * (1 - u) ** 2 * u * p1y + 3 * (1 - u) * u**2 * p2y + u**3)


def ease(name, t):
    p1x, p1y, p2x, p2y = TIMELINE["easing"][name]
    return solve_cubic_bezier(p1x, p1y, p2x, p2y, np.clip(t, 0.0, 1.0))


class PolygonPen(BasePen):
    def __init__(self, glyphSet, scale, ox, oy):
        super().__init__(glyphSet)
        self.scale = scale
        self.ox = ox
        self.oy = oy
        self.contours = []
        self.current = []

    def _pt(self, pt):
        return (self.ox + pt[0] * self.scale, self.oy - pt[1] * self.scale)

    def _moveTo(self, pt):
        if self.current:
            self.contours.append(self.current)
        self.current = [self._pt(pt)]

    def _lineTo(self, pt):
        self.current.append(self._pt(pt))

    def _curveToOne(self, p1, p2, p3):
        p0 = self.current[-1]
        q1, q2, q3 = self._pt(p1), self._pt(p2), self._pt(p3)
        for i in range(1, 9):
            t = i / 8.0
            mt = 1.0 - t
            x = mt**3 * p0[0] + 3 * mt**2 * t * q1[0] + 3 * mt * t**2 * q2[0] + t**3 * q3[0]
            y = mt**3 * p0[1] + 3 * mt**2 * t * q1[1] + 3 * mt * t**2 * q2[1] + t**3 * q3[1]
            self.current.append((x, y))

    def _qCurveToOne(self, p1, p2):
        p0 = self.current[-1]
        q1, q2 = self._pt(p1), self._pt(p2)
        for i in range(1, 7):
            t = i / 6.0
            mt = 1.0 - t
            x = mt**2 * p0[0] + 2 * mt * t * q1[0] + t**2 * q2[0]
            y = mt**2 * p0[1] + 2 * mt * t * q1[1] + t**2 * q2[1]
            self.current.append((x, y))

    def _closePath(self):
        if self.current:
            self.contours.append(self.current)
            self.current = []


def rasterize_glyph_masks(ss=3):
    font = TTFont(FONT_PATH)
    upem = font["head"].unitsPerEm
    cmap = font.getBestCmap()
    hmtx = font["hmtx"]
    glyph_set = font.getGlyphSet()
    scale = (52.0 / (upem * 0.72)) * ss
    x_cursor = 140.0 * ss
    baseline_y = 86.0 * ss
    masks = []

    for ch in "Copse":
        gname = cmap[ord(ch)]
        pen = PolygonPen(glyph_set, scale, x_cursor, baseline_y)
        glyph_set[gname].draw(pen)
        pen._closePath()
        adv, _ = hmtx[gname]
        masks.append((ch, pen.contours))
        x_cursor += adv * (scale / ss) * ss + 1.5 * ss
    return masks


GLYPHS_SS = rasterize_glyph_masks(ss=3)


def composite_mask(canvas, mask_img, color_rgb, alpha):
    if alpha <= 0.001:
        return
    m = (np.asarray(mask_img, dtype=np.float32) / 255.0) * alpha
    canvas[..., :3] = canvas[..., :3] * (1.0 - m[..., None]) + color_rgb * m[..., None]
    canvas[..., 3] = np.clip(canvas[..., 3] + m * (1.0 - canvas[..., 3]), 0.0, 1.0)


def render_frame(t_ms, w=480, h=180, ss=3):
    W, H = w * ss, h * ss
    canvas = np.zeros((H, W, 4), dtype=np.float32)
    # Static cream-to-sage background
    grad = np.linspace(0.0, 1.0, H, dtype=np.float32)[:, None, None]
    bg = CREAM * (1.0 - grad * 0.4) + SAGE * (grad * 0.4)
    canvas[..., :3] = bg
    canvas[..., 3] = 1.0

    # Lockup target origin: centered in 480x180
    ox = ((w - 388) / 2.0) * ss
    oy = ((h - 128) / 2.0) * ss

    # Exit transform for preview loop (3800..4800 ms)
    exit_alpha = 1.0
    exit_scale = 1.0
    exit_dy = 0.0
    if t_ms > TIMELINE["previewHoldEndMs"]:
        et = (t_ms - TIMELINE["previewHoldEndMs"]) / (
            TIMELINE["previewExitEndMs"] - TIMELINE["previewHoldEndMs"]
        )
        ep = ease("easeInOutCubic", et)
        exit_alpha = 1.0 - ep
        exit_scale = 1.0 - 0.25 * ep
        exit_dy = -16.0 * ss * ep

    # Glide transform (450..1000 ms)
    g_start = TIMELINE["glide"]["startMs"]
    g_end = TIMELINE["glide"]["endMs"]
    if t_ms < g_start:
        gp = 0.0
    elif t_ms >= g_end:
        gp = 1.0
    else:
        gp = ease("easeInOutQuart", (t_ms - g_start) / (g_end - g_start))

    sym_scale = (1.3 - 0.3 * gp) * exit_scale
    sym_dx = (1.0 - gp) * (130.0 * ss)
    sym_cx = ox + 64.0 * ss + sym_dx
    sym_cy = oy + 64.0 * ss + exit_dy

    specs = [
        ("layer-back", SAGE, (18, 14, 68, 82, 18)),
        ("layer-mid", MOSS, (30, 26, 68, 82, 18)),
        ("layer-front", FOREST, (42, 38, 68, 82, 18)),
        ("clasp-dot", CREAM, (76, 64, 11, 0, 0)),
    ]

    for idx, (el_id, color, geom) in enumerate(specs):
        el_tl = TIMELINE["symbolElements"][idx]
        st = el_tl["staggerMs"]
        dur = el_tl["durationMs"]
        if t_ms < st:
            continue
        p_pos = ease("easeOutCubic", (t_ms - st) / dur)
        p_scl = ease("easeOutBack", (t_ms - st) / dur)
        alpha = min(1.0, ((t_ms - st) / (dur * 0.35))) * exit_alpha

        dx = el_tl["offset"][0] * ss * (1.0 - p_pos)
        dy = el_tl["offset"][1] * ss * (1.0 - p_pos)
        s = (el_tl["scaleFrom"] + (1.0 - el_tl["scaleFrom"]) * p_scl) * sym_scale

        m_img = Image.new("L", (W, H), 0)
        d = ImageDraw.Draw(m_img)
        if el_id != "clasp-dot":
            x, y, rw, rh, rr = geom
            cx = sym_cx + (x + rw / 2.0 - 64.0) * ss * sym_scale + dx
            cy = sym_cy + (y + rh / 2.0 - 64.0) * ss * sym_scale + dy
            hw = (rw * ss * s) / 2.0
            hh = (rh * ss * s) / 2.0
            d.rounded_rectangle([cx - hw, cy - hh, cx + hw, cy + hh], radius=rr * ss * s, fill=255)
        else:
            cx0, cy0, rad, _, _ = geom
            cx = sym_cx + (cx0 - 64.0) * ss * sym_scale + dx
            cy = sym_cy + (cy0 - 64.0) * ss * sym_scale + dy
            r = rad * ss * s
            d.ellipse([cx - r, cy - r, cx + r, cy + r], fill=255)
        composite_mask(canvas, m_img, color, alpha)

    # Wordmark letters (900ms + 40ms stagger)
    t_start = TIMELINE["text"]["startMs"]
    t_stg = TIMELINE["text"]["staggerMs"]
    t_dur = TIMELINE["text"]["durationMs"]
    rise = TIMELINE["text"]["risePx"] * ss
    baseline = oy + 88.0 * ss

    for i, (_ch, contours) in enumerate(GLYPHS_SS):
        ls = t_start + i * t_stg
        if t_ms < ls:
            continue
        p = ease("easeOutCubic", (t_ms - ls) / t_dur)
        dy = rise * (1.0 - p) + exit_dy
        alpha = min(1.0, (t_ms - ls) / (t_dur * 0.5)) * exit_alpha

        m_img = Image.new("L", (W, H), 0)
        d = ImageDraw.Draw(m_img)
        for pts in contours:
            shifted = [(px + ox, py + oy + dy) for (px, py) in pts]
            if len(shifted) >= 3:
                d.polygon(shifted, fill=255)
        # Baseline clip during rise
        if t_ms <= TIMELINE["previewHoldEndMs"]:
            d.rectangle([0, int(baseline), W, H], fill=0)
        composite_mask(canvas, m_img, FOREST, alpha)

    # Downsample 3x -> 1x with LANCZOS (RGB is 0..255, alpha is 0..1)
    rgb = np.clip(canvas[..., :3], 0, 255).astype(np.uint8)
    alpha_u8 = np.clip(canvas[..., 3] * 255.0, 0, 255).astype(np.uint8)
    u8 = np.dstack([rgb, alpha_u8])
    out = Image.fromarray(u8, "RGBA").resize((w, h), Image.Resampling.LANCZOS)
    return out


def export_previews():
    frames_dir = BRANDING / "render" / "frames"
    frames_dir.mkdir(parents=True, exist_ok=True)
    fps = TIMELINE["fps"]
    total_frames = int((TIMELINE["previewDurationMs"] / 1000.0) * fps)

    for f in range(total_frames):
        t_ms = (f / fps) * 1000.0
        img = render_frame(t_ms)
        img.save(frames_dir / f"frame_{f:04d}.png")

    # 8-frame QA contact sheet
    key_ts = [0, 250, 500, 800, 1050, 1450, 2500, 4400]
    sheet = Image.new("RGBA", (480 * 4, 180 * 2), (238, 240, 230, 255))
    for idx, kt in enumerate(key_ts):
        fr = render_frame(kt)
        sheet.paste(fr, ((idx % 4) * 480, (idx // 4) * 180))
    sheet.save(BRANDING / "qa-keyframes-sheet.png")

    # ffmpeg GIF, MP4, WebM
    pat = str(frames_dir / "frame_%04d.png")
    gif_out = str(BRANDING / "Copse-intro-preview.gif")
    mp4_out = str(BRANDING / "Copse-intro-preview.mp4")
    webm_out = str(BRANDING / "Copse-intro-preview.webm")

    subprocess.run(
        [
            "ffmpeg", "-y", "-framerate", str(fps), "-i", pat,
            "-vf", "split[s0][s1];[s0]palettegen=stats_mode=full[p];[s1][p]paletteuse=dither=sierra2_4a",
            "-loop", "0", gif_out,
        ],
        check=True,
    )
    subprocess.run(
        [
            "ffmpeg", "-y", "-framerate", str(fps), "-i", pat,
            "-c:v", "libx264", "-pix_fmt", "yuv420p", "-movflags", "+faststart", mp4_out,
        ],
        check=True,
    )
    subprocess.run(
        [
            "ffmpeg", "-y", "-framerate", str(fps), "-i", pat,
            "-c:v", "libvpx-vp9", "-pix_fmt", "yuva420p", webm_out,
        ],
        check=True,
    )

    # Generate 1024x1024 master PNG for `pnpm tauri icon` + tray light/dark icons
    icon_img = Image.new("RGBA", (1024, 1024), (0, 0, 0, 0))
    d = ImageDraw.Draw(icon_img)
    s = 1024.0 / 128.0
    d.rounded_rectangle([18*s, 14*s, 86*s, 96*s], radius=18*s, fill=tuple(int(c) for c in SAGE) + (255,))
    d.rounded_rectangle([30*s, 26*s, 98*s, 108*s], radius=18*s, fill=tuple(int(c) for c in MOSS) + (255,))
    d.rounded_rectangle([42*s, 38*s, 110*s, 120*s], radius=18*s, fill=tuple(int(c) for c in FOREST) + (255,))
    d.ellipse([65*s, 53*s, 87*s, 75*s], fill=tuple(int(c) for c in CREAM) + (255,))
    icon_img.save(BRANDING / "icon-1024.png")

    # Light & dark 32px tray icons
    icon_img.resize((32, 32), Image.Resampling.LANCZOS).save(BRANDING / "tray-light.png")
    icon_img.resize((32, 32), Image.Resampling.LANCZOS).save(BRANDING / "tray-dark.png")
    print("Rendered frames, GIF/MP4/WebM, QA sheet, and master icon PNGs.")


if __name__ == "__main__":
    export_previews()
