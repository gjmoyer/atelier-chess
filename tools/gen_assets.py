#!/usr/bin/env python3
"""Generate the static art, textures, icons, thumbnails and sounds for Atelier Chess.

Everything is deterministic. Run from the project root:
    .venv/bin/python tools/gen_assets.py
"""
from __future__ import annotations

import math
import os
import subprocess
import wave
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

ROOT = Path(__file__).resolve().parents[1]
ASSETS = ROOT / "assets"
TEX = ASSETS / "textures"
ICONS = ASSETS / "icons"
SCENES = ASSETS / "scenes"
SOUNDS = ASSETS / "sounds"
for p in (TEX, ICONS, SCENES, SOUNDS):
    p.mkdir(parents=True, exist_ok=True)

RNG = np.random.default_rng(20261205)


def smoothstep(t):
    return t * t * (3.0 - 2.0 * t)


def periodic_noise(h: int, w: int, grid: int, rng) -> np.ndarray:
    """Smooth, seamlessly tiling value noise."""
    g = rng.random((grid, grid), dtype=np.float32)
    xs = np.arange(w, dtype=np.float32) * (grid / w)
    ys = np.arange(h, dtype=np.float32) * (grid / h)
    x0 = np.floor(xs).astype(np.int32) % grid
    y0 = np.floor(ys).astype(np.int32) % grid
    x1 = (x0 + 1) % grid
    y1 = (y0 + 1) % grid
    fx = smoothstep(xs - np.floor(xs))[None, :]
    fy = smoothstep(ys - np.floor(ys))[:, None]
    a = g[np.ix_(y0, x0)]
    b = g[np.ix_(y0, x1)]
    c = g[np.ix_(y1, x0)]
    d = g[np.ix_(y1, x1)]
    return (a * (1 - fx) + b * fx) * (1 - fy) + (c * (1 - fx) + d * fx) * fy


def fbm(h, w, base=4, octaves=5, gain=0.5, rng=RNG):
    out = np.zeros((h, w), dtype=np.float32)
    amp = 1.0
    norm = 0.0
    for o in range(octaves):
        out += amp * periodic_noise(h, w, base * (2**o), rng)
        norm += amp
        amp *= gain
    out /= norm
    return out


def lerp_color(c0, c1, t):
    c0 = np.asarray(c0, dtype=np.float32)
    c1 = np.asarray(c1, dtype=np.float32)
    return c0[None, None, :] + (c1 - c0)[None, None, :] * t[:, :, None]


def save(arr, path: Path):
    arr = np.clip(arr, 0, 255).astype(np.uint8)
    Image.fromarray(arr, "RGB").save(path, optimize=True)
    print("texture", path.relative_to(ROOT))


def make_wood(name, colors, ring_freq, contrast, seed, grain="h", pores=0.35, size=1024):
    rng = np.random.default_rng(seed)
    h = w = size
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    u = xx / w  # along the grain
    v = yy / h  # across the grain
    if grain == "v":
        u, v = v, u
    warp = (fbm(h, w, 3, 4, 0.55, rng) - 0.5) * 0.9
    fine = (fbm(h, w, 16, 3, 0.5, rng) - 0.5) * 2.0
    rings = np.sin(
        v * ring_freq * 2 * math.pi
        + warp * 4.0
        + np.sin(u * 2 * math.pi * 2.0 + warp * 3.0) * 1.3
        + fine * 0.32
    )
    rings = rings * 0.5 + 0.5
    rings = rings**1.8
    broad = fbm(h, w, 2, 4, 0.6, rng)
    streaks = fbm(h, w, 24, 2, 0.5, rng)
    pore_field = (periodic_noise(h, w, 220, rng) - 0.5) * 0.16
    height = (
        0.50
        + (rings - 0.5) * contrast
        + (broad - 0.5) * 0.24
        + (streaks - 0.5) * 0.14
        + pore_field * pores
    )
    height = np.clip(height, 0, 1)
    rgb = lerp_color(colors[0], colors[1], np.clip(height * 0.92 + 0.04, 0, 1))
    # a warm sheen in the broad grain
    sheen = np.clip((broad - 0.55) * 0.7, 0, 1) * 0.06
    rgb += np.array([26, 16, 6], dtype=np.float32) * sheen[:, :, None]
    save(rgb, TEX / f"{name}.png")


# ---------------------------------------------------------------- board wood
make_wood("wood_maple", [(208, 189, 155), (244, 232, 208)], 46, 0.18, 11, pores=0.30)
make_wood("wood_walnut", [(50, 30, 22), (103, 61, 42)], 42, 0.38, 23, pores=0.55)
make_wood("wood_rosewood", [(49, 27, 22), (102, 58, 40)], 40, 0.40, 29, pores=0.5)
make_wood("wood_frame", [(50, 30, 20), (117, 73, 47)], 34, 0.40, 37, pores=0.45)
make_wood("wood_piece_light", [(190, 169, 132), (240, 227, 202)], 36, 0.13, 41, grain="v", pores=0.15)
make_wood("wood_piece_dark", [(66, 39, 25), (141, 88, 55)], 36, 0.22, 47, grain="v", pores=0.2)

# ---------------------------------------------------------- plinth stone
h = w = 1024
rng = np.random.default_rng(57)
stone = fbm(h, w, 3, 6, 0.55, rng)
veins = np.abs(np.sin((fbm(h, w, 2, 5, 0.55, rng) - 0.5) * 13.0 + stone * 4.0))
veins = np.clip(1.0 - veins * 2.4, 0, 1) ** 2
base = lerp_color((24, 26, 24), (52, 54, 49), stone)
base += np.array([14, 13, 9], dtype=np.float32)[None, None, :] * veins[:, :, None] * 0.28
save(base, TEX / "stone_dark.png")


# ------------------------------------------------------------- markers
def radial(h=512, w=512):
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    return np.sqrt(((xx - w / 2) / (w / 2)) ** 2 + ((yy - h / 2) / (h / 2)) ** 2)


def save_rgba(arr, path: Path):
    arr = np.clip(arr, 0, 255).astype(np.uint8)
    Image.fromarray(arr, "RGBA").save(path, optimize=True)
    print("marker ", path.relative_to(ROOT))


# soft legal-move dot
r = radial(256, 256)
alpha = np.clip((1.0 - r) * 2.4, 0, 1) ** 1.35
alpha = alpha * 0.90 + np.clip((1.0 - r) * 8.0, 0, 1) * 0.10
rgba = np.zeros((256, 256, 4), dtype=np.float32)
rgba[..., :3] = np.array([246, 225, 183])
rgba[..., 3] = alpha * 225
save_rgba(rgba, TEX / "marker_move.png")

# capture ring
r = radial(384, 384)
ring = np.exp(-((r - 0.73) ** 2) / 0.0055)
glow = np.clip(1.0 - r, 0, 1) * 0.10
alpha = np.clip(ring * 0.95 + glow, 0, 1)
rgba = np.zeros((384, 384, 4), dtype=np.float32)
rgba[..., :3] = np.array([245, 219, 165])
rgba[..., 3] = alpha * 235
save_rgba(rgba, TEX / "marker_capture.png")

# selection square outline with a gentle glow
size = 512
img = Image.new("RGBA", (size, size), (0, 0, 0, 0))
d = ImageDraw.Draw(img)
d.rounded_rectangle((48, 48, size - 48, size - 48), radius=40, outline=(249, 226, 176, 255), width=15)
img = img.filter(ImageFilter.GaussianBlur(1.0))
glow = Image.new("RGBA", (size, size), (0, 0, 0, 0))
dg = ImageDraw.Draw(glow)
dg.rounded_rectangle((50, 50, size - 50, size - 50), radius=38, outline=(250, 221, 160, 150), width=30)
glow = glow.filter(ImageFilter.GaussianBlur(24))
out = Image.alpha_composite(glow, img)
out.save(TEX / "marker_select.png", optimize=True)
print("marker ", (TEX / "marker_select.png").relative_to(ROOT))

# last move soft field
img = Image.new("RGBA", (256, 256), (0, 0, 0, 0))
yy, xx = np.mgrid[0:256, 0:256]
edge = np.minimum(np.minimum(xx, 255 - xx), np.minimum(yy, 255 - yy)).astype(np.float32)
a = np.clip(edge / 16.0, 0, 1) * 0.22
arr = np.zeros((256, 256, 4), dtype=np.float32)
arr[..., 0], arr[..., 1], arr[..., 2] = 245, 207, 139
arr[..., 3] = a * 255
save_rgba(arr, TEX / "marker_last.png")

# check glow
r = radial(512, 512)
a = np.clip(1.0 - r, 0, 1) ** 2.4 * 0.55
arr = np.zeros((512, 512, 4), dtype=np.float32)
arr[..., 0], arr[..., 1], arr[..., 2] = 255, 95, 61
arr[..., 3] = a * 255
save_rgba(arr, TEX / "marker_check.png")

# contact shadow
h = w = 1024
yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
r = np.sqrt(((xx - w / 2) / (w * 0.48)) ** 2 + ((yy - h / 2) / (h * 0.42)) ** 2)
a = np.clip(1.0 - r, 0, 1) ** 1.9
arr = np.zeros((h, w, 4), dtype=np.float32)
arr[..., 3] = a * 210
save_rgba(arr, TEX / "contact_shadow.png")

# ---------------------------------------------------------------- icons
def icon(draw_fn, name, size=256):
    im = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    draw_fn(d, size)
    im = im.resize((96, 96), Image.LANCZOS)
    im.save(ICONS / f"{name}.png", optimize=True)
    print("icon    ", (ICONS / f"{name}.png").relative_to(ROOT))


WHITE = (255, 249, 238, 255)


def gear(d, s):
    cx = cy = s / 2
    for i in range(8):
        a = i * math.pi / 4
        r0, r1 = s * 0.30, s * 0.41
        d.line(
            (cx + math.cos(a) * r0, cy + math.sin(a) * r0, cx + math.cos(a) * r1, cy + math.sin(a) * r1),
            fill=WHITE,
            width=int(s * 0.095),
        )
    d.ellipse((cx - s * 0.29, cy - s * 0.29, cx + s * 0.29, cy + s * 0.29), outline=WHITE, width=int(s * 0.06))
    d.ellipse((cx - s * 0.10, cy - s * 0.10, cx + s * 0.10, cy + s * 0.10), outline=WHITE, width=int(s * 0.055))


def eye(d, s):
    d.arc((s * 0.12, s * 0.20, s * 0.88, s * 0.80), 200, 340, fill=WHITE, width=int(s * 0.055))
    d.arc((s * 0.12, s * 0.20, s * 0.88, s * 0.80), 20, 160, fill=WHITE, width=int(s * 0.055))
    d.ellipse((s * 0.38, s * 0.37, s * 0.62, s * 0.63), outline=WHITE, width=int(s * 0.055))


def palette(d, s):
    d.ellipse((s * 0.16, s * 0.14, s * 0.84, s * 0.86), outline=WHITE, width=int(s * 0.055))
    for x, y in [(0.38, 0.38), (0.62, 0.35), (0.68, 0.58), (0.42, 0.65)]:
        rr = s * 0.045
        d.ellipse((s * x - rr, s * y - rr, s * x + rr, s * y + rr), fill=WHITE)
    d.ellipse((s * 0.18, s * 0.50, s * 0.33, s * 0.65), fill=(0, 0, 0, 0))


def close(d, s):
    d.line((s * 0.28, s * 0.28, s * 0.72, s * 0.72), fill=WHITE, width=int(s * 0.06))
    d.line((s * 0.72, s * 0.28, s * 0.28, s * 0.72), fill=WHITE, width=int(s * 0.06))


def undo(d, s):
    d.arc((s * 0.20, s * 0.20, s * 0.80, s * 0.82), 130, 400, fill=WHITE, width=int(s * 0.055))
    d.line((s * 0.20, s * 0.34, s * 0.20, s * 0.56), fill=WHITE, width=int(s * 0.055))
    d.line((s * 0.20, s * 0.56, s * 0.41, s * 0.56), fill=WHITE, width=int(s * 0.055))


def restart(d, s):
    d.arc((s * 0.21, s * 0.20, s * 0.79, s * 0.80), 35, 330, fill=WHITE, width=int(s * 0.055))
    d.polygon([(s * 0.65, s * 0.13), (s * 0.85, s * 0.25), (s * 0.63, s * 0.36)], fill=WHITE)


def volume(d, s):
    d.polygon([(s * 0.18, s * 0.40), (s * 0.35, s * 0.40), (s * 0.52, s * 0.24), (s * 0.52, s * 0.76), (s * 0.35, s * 0.60), (s * 0.18, s * 0.60)], fill=WHITE)
    d.arc((s * 0.48, s * 0.28, s * 0.78, s * 0.72), -60, 60, fill=WHITE, width=int(s * 0.045))
    d.arc((s * 0.48, s * 0.16, s * 0.92, s * 0.84), -55, 55, fill=WHITE, width=int(s * 0.045))


def mute(d, s):
    d.polygon([(s * 0.15, s * 0.40), (s * 0.32, s * 0.40), (s * 0.48, s * 0.25), (s * 0.48, s * 0.75), (s * 0.32, s * 0.60), (s * 0.15, s * 0.60)], fill=WHITE)
    d.line((s * 0.60, s * 0.38, s * 0.84, s * 0.62), fill=WHITE, width=int(s * 0.05))
    d.line((s * 0.84, s * 0.38, s * 0.60, s * 0.62), fill=WHITE, width=int(s * 0.05))


def check(d, s):
    d.line((s * 0.24, s * 0.52, s * 0.43, s * 0.71), fill=WHITE, width=int(s * 0.065))
    d.line((s * 0.43, s * 0.71, s * 0.78, s * 0.31), fill=WHITE, width=int(s * 0.065))


def chevron(d, s):
    d.line((s * 0.38, s * 0.22, s * 0.68, s * 0.50, s * 0.38, s * 0.78), fill=WHITE, width=int(s * 0.065))


for fn, nm in [(gear, "gear"), (eye, "eye"), (palette, "palette"), (close, "close"), (undo, "undo"), (restart, "restart"), (volume, "volume"), (mute, "mute"), (check, "check"), (chevron, "chevron")]:
    icon(fn, nm)

# --------------------------------------------------------------- thumbnails
TW, TH = 640, 400


def scene_canvas(colors):
    yy, xx = np.mgrid[0:TH, 0:TW].astype(np.float32)
    t = yy / TH
    stops = np.asarray(colors, dtype=np.float32)
    n = len(stops)
    pos = np.clip(t * (n - 1), 0, n - 1.0001)
    i = pos.astype(np.int32)
    f = (pos - i)[..., None]
    a = stops[i]
    b = stops[np.minimum(i + 1, n - 1)]
    return a + (b - a) * f


def vignette(rgb, strength=0.28):
    yy, xx = np.mgrid[0:TH, 0:TW].astype(np.float32)
    r = np.sqrt(((xx - TW / 2) / (TW * 0.62)) ** 2 + ((yy - TH / 2) / (TH * 0.62)) ** 2)
    v = np.clip(1.0 - (r**2) * strength, 0, 1)
    return rgb * v[..., None]


def finish_thumb(rgb, name):
    rgb = np.clip(vignette(rgb), 0, 255)
    im = Image.fromarray(rgb.astype(np.uint8), "RGB").convert("RGBA")
    mask = Image.new("L", im.size, 0)
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, TW - 1, TH - 1), radius=26, fill=255)
    im.putalpha(mask)
    im.save(SCENES / f"{name}.png", optimize=True)
    print("scene   ", (SCENES / f"{name}.png").relative_to(ROOT))


# studio light
rgb = scene_canvas([(244, 236, 223), (232, 211, 180), (214, 185, 147)])
yy, xx = np.mgrid[0:TH, 0:TW].astype(np.float32)
g = np.exp(-(((xx - TW * 0.58) / (TW * 0.5)) ** 2 + ((yy - TH * 0.30) / (TH * 0.65)) ** 2) * 2.0)
rgb += g[..., None] * np.array([22, 20, 12])
rgb -= 8
finish_thumb(rgb, "studio")

# alpine dawn
rgb = scene_canvas([(49, 73, 96), (133, 140, 148), (229, 177, 143), (244, 205, 169)])
sunx, suny = TW * 0.62, TH * 0.58
sun = np.exp(-(((xx - sunx) / 70) ** 2 + ((yy - suny) / 70) ** 2)) * 0.8
rgb += sun[..., None] * np.array([255, 214, 160])
xs = np.linspace(0, 1, TW)
rng2 = np.random.default_rng(5)
for layer, (base_y, amp, color, alpha) in enumerate(
    [(0.56, 0.11, (83, 92, 86), 0.75), (0.65, 0.10, (57, 70, 65), 0.9), (0.77, 0.09, (31, 45, 42), 1.0)]
):
    ridge = base_y + amp * (np.sin(xs * 6.2 + layer * 2.7) * 0.18 + np.interp(xs, np.linspace(0, 1, 17), rng2.random(17)) * 0.8)
    mask = yy / TH > ridge[None, :]
    col = np.asarray(color, dtype=np.float32)
    rgb = rgb * (1 - mask[..., None] * alpha) + col * (mask[..., None] * alpha)
mist = fbm(TH, TW, 3, 5, 0.55)[..., None]
mist_band = np.clip(1 - np.abs(yy / TH - 0.62) * 4.0, 0, 1)[..., None]
rgb += mist_band * (mist - 0.5) * np.array([48, 35, 30]) * 0.7
finish_thumb(rgb, "alpine")

# aurora
rgb = scene_canvas([(5, 13, 24), (8, 25, 39), (10, 32, 43), (16, 37, 42)])
starfield = np.random.default_rng(9).random((TH, TW))
stars = (starfield > 0.9975).astype(np.float32)
rgb += stars[..., None] * np.array([230, 226, 205]) * 0.9
aur = np.zeros((TH, TW, 3), dtype=np.float32)
for i, (y0, amp, col) in enumerate([(0.24, 0.10, (45, 190, 135)), (0.32, 0.09, (80, 210, 155)), (0.20, 0.08, (100, 120, 200))]):
    curtain = fbm(TH, TW, 3, 4, 0.5, np.random.default_rng(70 + i))
    band = np.exp(-((yy / TH - (y0 + np.sin(xx / TW * 5 + i) * amp + curtain * 0.08)) ** 2) / 0.004)
    aur += band[..., None] * np.asarray(col, dtype=np.float32)[None, None, :] * 0.32
rgb += aur
xs = np.linspace(0, 1, TW)
ridge = 0.84 + np.sin(xs * 10 + 1) * 0.018 + np.sin(xs * 23) * 0.006
mask = (yy / TH > ridge[None, :])[..., None]
rgb = rgb * (1 - mask) + np.array([7, 16, 18])[None, None, :] * mask
finish_thumb(rgb, "aurora")

# moss garden
rgb = scene_canvas([(226, 226, 209), (181, 194, 170), (125, 147, 123), (80, 103, 84)])
rng3 = np.random.default_rng(12)
for i in range(24):
    cx, cy = rng3.random() * TW, rng3.random() * TH
    rad = rng3.uniform(24, 110)
    a = rng3.uniform(0.05, 0.16)
    dist = np.sqrt((xx - cx) ** 2 + (yy - cy) ** 2)
    blob = np.clip(1 - dist / rad, 0, 1) ** 2 * a
    col = np.array([43, 73, 53]) if i % 3 else np.array([245, 231, 188])
    rgb = rgb * (1 - blob[..., None]) + col * blob[..., None]
ray = np.exp(-(((xx + yy * 0.5) - TW * 0.6) ** 2) / (TW * 0.07) ** 2) * 0.18
rgb += ray[..., None] * np.array([255, 244, 210])
finish_thumb(rgb, "moss")

# abstract atelier
rgb = scene_canvas([(225, 214, 196), (201, 188, 168), (183, 168, 149)])
noise = fbm(TH, TW, 3, 7, 0.55, np.random.default_rng(31))
for i in range(8):
    cx, cy = RNG.random() * TW, RNG.random() * TH
    rx, ry = RNG.uniform(80, 280), RNG.uniform(40, 160)
    ang = RNG.uniform(0, math.pi)
    xr = (xx - cx) * math.cos(ang) + (yy - cy) * math.sin(ang)
    yr = -(xx - cx) * math.sin(ang) + (yy - cy) * math.cos(ang)
    field = np.clip(1 - (xr / rx) ** 2 - (yr / ry) ** 2, 0, 1)
    brush = np.clip(field * 1.6 + (noise - 0.5) * 0.7, 0, 1) ** 1.2
    col = [np.array(c, dtype=np.float32) for c in [(156, 85, 61), (123, 142, 116), (190, 154, 91), (70, 61, 52)]][i % 4]
    rgb = rgb * (1 - brush[..., None] * 0.7) + col * brush[..., None] * 0.7
finish_thumb(rgb, "abstract")

# coastal dusk
rgb = scene_canvas([(22, 38, 56), (49, 79, 96), (176, 127, 105), (239, 188, 148)])
horizon = TH * 0.55
sun = np.exp(-(((xx - TW * 0.66) / 52) ** 2 + ((yy - horizon) / 48) ** 2))
rgb += sun[..., None] * np.array([255, 229, 178]) * 1.15
sea = yy > horizon
sea_t = np.clip((yy - horizon) / (TH - horizon), 0, 1)
sea_col = np.zeros_like(rgb)
sea_col[:] = np.array([31, 69, 79], dtype=np.float32)
shimmer = (np.sin((yy - horizon) * 0.38 + np.sin(xx * 0.06) * 2.2) * 0.5 + 0.5) ** 12
sea_col += shimmer[..., None] * np.array([248, 193, 134]) * (1 - sea_t[..., None]) * 0.9
rgb = rgb * (1 - sea[..., None] * 0.92) + sea_col * (sea[..., None] * 0.92)
finish_thumb(rgb, "coast")

# ------------------------------------------------------------- app icon
icon_im = Image.new("RGBA", (1024, 1024), (0, 0, 0, 0))
d = ImageDraw.Draw(icon_im)
yy, xx = np.mgrid[0:1024, 0:1024].astype(np.float32)
r = np.sqrt(((xx - 512) / 512) ** 2 + ((yy - 512) / 512) ** 2)
bg = lerp_color((33, 28, 23), (15, 15, 13), np.clip(r * 0.85, 0, 1))
bg += np.exp(-(((xx - 430) / 260) ** 2 + ((yy - 330) / 240) ** 2))[..., None] * np.array([30, 24, 14])
icon_im = Image.fromarray(np.clip(bg, 0, 255).astype(np.uint8), "RGB").convert("RGBA")
d = ImageDraw.Draw(icon_im)
d.rounded_rectangle((28, 28, 996, 996), radius=210, outline=(194, 158, 101, 170), width=5)
font = ImageFont.truetype(str(ASSETS / "fonts" / "NotoSansSymbols2-Regular.ttf"), 640)
d.text((512, 540), "\u265e", font=font, fill=(231, 204, 153, 255), anchor="mm", stroke_width=0)
d.line((330, 820, 694, 820), fill=(194, 158, 101, 170), width=2)
icon_im.save(ASSETS / "icon.png", optimize=True)
print("icon     assets/icon.png")

# ------------------------------------------------------------------ sounds
SR = 44100


def write_ogg(name, samples, gain=1.0):
    samples = np.clip(samples * gain, -1, 1)
    pcm = (samples * 32767).astype(np.int16)
    wav_path = SOUNDS / f"{name}.wav"
    with wave.open(str(wav_path), "wb") as f:
        f.setnchannels(1)
        f.setsampwidth(2)
        f.setframerate(SR)
        f.writeframes(pcm.tobytes())
    print("sound    ", wav_path.relative_to(ROOT))


def synth_wood(duration=0.09, pitch=260, bright=0.5, seed=3):
    n = int(SR * duration)
    t = np.arange(n) / SR
    rng = np.random.default_rng(seed)
    noise = rng.normal(0, 1, n)
    kernel = np.hanning(int(SR * 0.0015))
    noise = np.convolve(noise, kernel / kernel.sum(), mode="same")
    env = np.exp(-t / 0.019) * (1 - np.exp(-t / 0.0015))
    thump = np.sin(2 * math.pi * (pitch * np.exp(-t * 14) + pitch * 0.35) * t) * env
    click = noise * np.exp(-t / 0.007) * bright
    return (thump * 0.38 + click * 0.32)


write_ogg("place", synth_wood(0.11, 220, 0.9, 2), 0.7)
write_ogg("select", synth_wood(0.045, 520, 0.35, 8), 0.4)

n = int(SR * 0.22)
t = np.arange(n) / SR
rng = np.random.default_rng(9)
low = rng.normal(0, 1, n)
kernel = np.hanning(int(SR * 0.004))
low = np.convolve(low, kernel / kernel.sum(), mode="same")
env = np.exp(-t / 0.045)
thud = np.sin(2 * math.pi * (110 * np.exp(-t * 7) + 48) * t) * env
wood = synth_wood(0.22, 160, 0.7, 11)[:n]
if len(wood) < n:
    wood = np.pad(wood, (0, n - len(wood)))
write_ogg("capture", (thud * 0.5 + wood * 0.6 + low * 0.18), 0.75)

n = int(SR * 0.9)
t = np.arange(n) / SR
env = np.exp(-t / 0.32)
chime = (
    np.sin(2 * math.pi * 784 * t) * 0.22
    + np.sin(2 * math.pi * 1175 * t) * 0.11
    + np.sin(2 * math.pi * 1568 * t) * 0.05
)
write_ogg("check", chime * env, 0.5)

n = int(SR * 2.6)
t = np.arange(n) / SR
env = np.exp(-t / 0.9) * (1 - np.exp(-t / 0.01))
chord = sum(np.sin(2 * math.pi * freq * t) * amp for freq, amp in [(261.63, 0.18), (329.63, 0.14), (392.0, 0.13), (523.25, 0.1), (659.25, 0.06)])
write_ogg("finish", chord * env, 0.55)

print("\nDone.")

# ------------------------------------------------------- mipmapped DDS copies
# Bevy's PNG loader does not generate mipmaps. DDS lets the board's fine grain
# resolve cleanly at camera angles instead of shimmering into moiré.
def write_dds(src: Path, dst: Path):
    im = Image.open(src).convert("RGBA")
    levels = []
    w, h = im.size
    current = im
    while True:
        levels.append(current)
        if w == 1 and h == 1:
            break
        w = max(1, w // 2)
        h = max(1, h // 2)
        current = current.resize((w, h), Image.LANCZOS)
    header = bytearray()
    header += b"DDS "
    header += (124).to_bytes(4, "little")
    flags = 0x1 | 0x2 | 0x4 | 0x8 | 0x1000 | 0x20000
    header += flags.to_bytes(4, "little")
    header += im.height.to_bytes(4, "little")
    header += im.width.to_bytes(4, "little")
    header += (im.width * 4).to_bytes(4, "little")
    header += (0).to_bytes(4, "little")
    header += len(levels).to_bytes(4, "little")
    header += b"\x00" * 44
    header += (32).to_bytes(4, "little")       # DDSPIXELFORMAT size
    header += (0x4).to_bytes(4, "little")      # DDPF_FOURCC
    header += b"DX10"
    header += (0).to_bytes(4, "little") * 5    # RGB bit count and masks
    header += (0x1000).to_bytes(4, "little")   # DDSCAPS_TEXTURE
    header += (0).to_bytes(4, "little")        # caps2
    header += (0).to_bytes(4, "little")        # caps3
    header += (0).to_bytes(4, "little")        # caps4
    header += (0).to_bytes(4, "little")        # reserved2
    header += (29).to_bytes(4, "little")       # DXGI_FORMAT_R8G8B8A8_UNORM_SRGB
    header += (3).to_bytes(4, "little")        # TEXTURE2D
    header += (0).to_bytes(4, "little")
    header += (1).to_bytes(4, "little")
    header += (0).to_bytes(4, "little")
    with open(dst, "wb") as f:
        f.write(header)
        for level in levels:
            f.write(level.tobytes())
    print("dds      ", dst.relative_to(ROOT))

for name in [
    "wood_maple",
    "wood_walnut",
    "wood_rosewood",
    "wood_frame",
    "wood_piece_light",
    "wood_piece_dark",
    "stone_dark",
]:
    write_dds(TEX / f"{name}.png", TEX / f"{name}.dds")
