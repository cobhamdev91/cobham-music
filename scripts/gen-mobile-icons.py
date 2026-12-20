#!/usr/bin/env python3
"""Generate all 10 Cobham Music mobile icon variants for iOS and Android.

Replicates Desktop v0.8.6's 3 per-variant visual templates at native high resolution:
  - 5 charcoal 3-bar beveled variants: Cobham, Crimson, Copper, Graphite, Amber
  - 3 deep-navy 4-bar neon variants:   Emerald, Ocean, Aurora
  - 2 flat 3-bar variants:             Pearl, Sunset

Outputs:
  - iOS: 10 x 1024x1024 opaque RGB AppIcon*.appiconset + Contents.json
         10 x 180x180 opaque RGB IconPreview_*.imageset (3x) + Contents.json
  - Android: 10 x mipmap-anydpi-v26/ic_launcher*.xml (<adaptive-icon>)
             10 x 432x432 drawable-nodpi/ic_launcher_bg_*.png (RGB)
             10 x 432x432 drawable-nodpi/ic_launcher_fg_*.png (RGBA safe-zone)
             10 x 512x512 mipmap-xxxhdpi/ic_launcher*.png (RGB legacy fallback)
             10 x 192x192 drawable-nodpi/icon_preview_*.png (RGB Compose preview)
"""

from __future__ import annotations

import argparse
import json
import math
from dataclasses import dataclass
from pathlib import Path
from PIL import Image, ImageChops, ImageDraw, ImageFilter

REPO_ROOT = Path(__file__).resolve().parent.parent


@dataclass(frozen=True)
class VariantSpec:
    logical_id: str
    template: str  # "bevel3" | "neon4" | "pearl3" | "sunset3"
    ios_appiconset: str
    ios_png_name: str
    ios_preview_slug: str
    android_mipmap_name: str
    android_slug: str
    bg_outer: tuple[int, int, int]
    bg_center: tuple[int, int, int]
    # Gradient stops for emblem (bottom-left -> mid -> top-right)
    c0: tuple[int, int, int]
    c1: tuple[int, int, int]
    c2: tuple[int, int, int]
    glow_color: tuple[int, int, int]
    glow_alpha: float


VARIANTS: list[VariantSpec] = [
    VariantSpec(
        logical_id="classic",
        template="bevel3",
        ios_appiconset="AppIcon",
        ios_png_name="AppIcon-1024.png",
        ios_preview_slug="default",
        android_mipmap_name="ic_launcher",
        android_slug="default",
        bg_outer=(16, 15, 21),
        bg_center=(32, 26, 34),
        c0=(255, 52, 92),
        c1=(255, 108, 76),
        c2=(255, 178, 86),
        glow_color=(255, 92, 76),
        glow_alpha=0.42,
    ),
    VariantSpec(
        logical_id="crimson",
        template="bevel3",
        ios_appiconset="AppIconCrimson",
        ios_png_name="icon.png",
        ios_preview_slug="crimson",
        android_mipmap_name="ic_launcher_crimson",
        android_slug="crimson",
        bg_outer=(15, 14, 20),
        bg_center=(34, 20, 32),
        c0=(255, 36, 142),
        c1=(255, 68, 104),
        c2=(255, 106, 78),
        glow_color=(255, 48, 118),
        glow_alpha=0.45,
    ),
    VariantSpec(
        logical_id="pearl",
        template="pearl3",
        ios_appiconset="AppIconPearl",
        ios_png_name="icon.png",
        ios_preview_slug="pearl",
        android_mipmap_name="ic_launcher_pearl",
        android_slug="pearl",
        bg_outer=(244, 245, 247),
        bg_center=(250, 250, 252),
        c0=(248, 66, 100),
        c1=(250, 94, 108),
        c2=(255, 126, 114),
        glow_color=(180, 175, 185),
        glow_alpha=0.22,
    ),
    VariantSpec(
        logical_id="copper",
        template="bevel3",
        ios_appiconset="AppIconCopper",
        ios_png_name="icon.png",
        ios_preview_slug="copper",
        android_mipmap_name="ic_launcher_copper",
        android_slug="copper",
        bg_outer=(16, 15, 21),
        bg_center=(34, 27, 26),
        c0=(255, 96, 62),
        c1=(255, 162, 74),
        c2=(255, 220, 100),
        glow_color=(255, 148, 68),
        glow_alpha=0.44,
    ),
    VariantSpec(
        logical_id="emerald",
        template="neon4",
        ios_appiconset="AppIconEmerald",
        ios_png_name="icon.png",
        ios_preview_slug="emerald",
        android_mipmap_name="ic_launcher_emerald",
        android_slug="emerald",
        bg_outer=(11, 20, 31),
        bg_center=(16, 36, 48),
        c0=(42, 255, 118),
        c1=(72, 246, 206),
        c2=(68, 166, 255),
        glow_color=(62, 245, 178),
        glow_alpha=0.52,
    ),
    VariantSpec(
        logical_id="graphite",
        template="bevel3",
        ios_appiconset="AppIconObsidian",
        ios_png_name="icon.png",
        ios_preview_slug="obsidian",
        android_mipmap_name="ic_launcher_obsidian",
        android_slug="obsidian",
        bg_outer=(15, 14, 19),
        bg_center=(32, 30, 34),
        c0=(192, 188, 186),
        c1=(218, 215, 213),
        c2=(236, 234, 232),
        glow_color=(210, 206, 204),
        glow_alpha=0.34,
    ),
    VariantSpec(
        logical_id="amber",
        template="bevel3",
        ios_appiconset="AppIconGold",
        ios_png_name="icon.png",
        ios_preview_slug="gold",
        android_mipmap_name="ic_launcher_gold",
        android_slug="gold",
        bg_outer=(17, 15, 21),
        bg_center=(34, 29, 25),
        c0=(255, 152, 72),
        c1=(255, 214, 88),
        c2=(252, 248, 122),
        glow_color=(255, 202, 76),
        glow_alpha=0.45,
    ),
    VariantSpec(
        logical_id="ocean",
        template="neon4",
        ios_appiconset="AppIconOcean",
        ios_png_name="icon.png",
        ios_preview_slug="ocean",
        android_mipmap_name="ic_launcher_ocean",
        android_slug="ocean",
        bg_outer=(12, 17, 33),
        bg_center=(20, 30, 56),
        c0=(48, 242, 255),
        c1=(88, 152, 255),
        c2=(114, 68, 255),
        glow_color=(72, 176, 255),
        glow_alpha=0.52,
    ),
    VariantSpec(
        logical_id="aurora",
        template="neon4",
        ios_appiconset="AppIconAurora",
        ios_png_name="icon.png",
        ios_preview_slug="aurora",
        android_mipmap_name="ic_launcher_aurora",
        android_slug="aurora",
        bg_outer=(12, 16, 33),
        bg_center=(22, 26, 54),
        c0=(68, 198, 255),
        c1=(118, 118, 252),
        c2=(174, 72, 255),
        glow_color=(116, 128, 252),
        glow_alpha=0.52,
    ),
    VariantSpec(
        logical_id="sunset",
        template="sunset3",
        ios_appiconset="AppIconSunset",
        ios_png_name="icon.png",
        ios_preview_slug="sunset",
        android_mipmap_name="ic_launcher_sunset",
        android_slug="sunset",
        bg_outer=(255, 50, 102),
        bg_center=(255, 126, 56),
        c0=(255, 255, 255),
        c1=(255, 255, 255),
        c2=(255, 255, 255),
        glow_color=(255, 255, 255),
        glow_alpha=0.18,
    ),
]

SEASONAL_OCCASIONS: list[tuple[str, str]] = [
    ("winter",       "AppIconSeasonalWinter"),
    ("christmas",    "AppIconSeasonalChristmas"),
    ("tet",          "AppIconSeasonalTet"),
    ("spring",       "AppIconSeasonalSpring"),
    ("summer",       "AppIconSeasonalSummer"),
    ("autumn",       "AppIconSeasonalAutumn"),
    ("mid_autumn",   "AppIconSeasonalMidAutumn"),
    ("halloween",    "AppIconSeasonalHalloween"),
    ("valentine",    "AppIconSeasonalValentine"),
    ("womens_day",   "AppIconSeasonalWomensDay"),
    ("teachers_day", "AppIconSeasonalTeachersDay"),
    ("birthday",     "AppIconSeasonalBirthday"),
    ("new_year",     "AppIconSeasonalNewYear"),
    ("hung_kings",   "AppIconSeasonalHungKings"),
    ("national_day", "AppIconSeasonalNationalDay"),
]


def lerp(a: float, b: float, t: float) -> float:
    return a + (b - a) * t


def lerp_rgb(c0: tuple[int, int, int], c1: tuple[int, int, int], t: float) -> tuple[int, int, int]:
    t = max(0.0, min(1.0, t))
    return (
        int(round(lerp(c0[0], c1[0], t))),
        int(round(lerp(c0[1], c1[1], t))),
        int(round(lerp(c0[2], c1[2], t))),
    )


def tri_lerp_rgb(
    c0: tuple[int, int, int],
    c1: tuple[int, int, int],
    c2: tuple[int, int, int],
    t: float,
) -> tuple[int, int, int]:
    t = max(0.0, min(1.0, t))
    if t <= 0.5:
        return lerp_rgb(c0, c1, t * 2.0)
    return lerp_rgb(c1, c2, (t - 0.5) * 2.0)


def make_background(spec: VariantSpec, size: int) -> Image.Image:
    """Create a smooth full-bleed opaque RGB background (rendered at low grid + bicubic)."""
    grid = 256
    img = Image.new("RGB", (grid, grid))
    px = img.load()
    if spec.template == "sunset3":
        # Rich multi-stop sunset mesh matching Desktop fluent.ico:
        # TL hot coral-pink, TR golden-orange, BL warm orange, BR electric violet
        tl = (255, 36, 112)
        tr = (255, 154, 42)
        bl = (255, 134, 40)
        br = (132, 52, 255)
        for y in range(grid):
            v = y / (grid - 1)
            for x in range(grid):
                u = x / (grid - 1)
                # Slightly sharpen corner transitions so the center stays vibrant instead of greying out
                su = 0.5 - 0.5 * math.cos(math.pi * u)
                sv = 0.5 - 0.5 * math.cos(math.pi * v)
                top = lerp_rgb(tl, tr, su)
                bot = lerp_rgb(bl, br, su)
                px[x, y] = lerp_rgb(top, bot, sv)
    else:
        for y in range(grid):
            dy = (y / (grid - 1) - 0.5) * 2.0
            for x in range(grid):
                dx = (x / (grid - 1) - 0.5) * 2.0
                r = min(1.0, math.hypot(dx, dy) / 1.15)
                # Smooth radial falloff
                t = (1.0 - r * r) ** 1.6
                px[x, y] = lerp_rgb(spec.bg_outer, spec.bg_center, t)
    return img.resize((size, size), Image.BICUBIC)


def make_emblem_gradient(spec: VariantSpec, size: int) -> Image.Image:
    """Create diagonal gradient texture for the emblem mask."""
    if spec.template == "sunset3":
        return Image.new("RGB", (size, size), (255, 255, 255))
    grid = 256
    img = Image.new("RGB", (grid, grid))
    px = img.load()
    for y in range(grid):
        v = y / (grid - 1)
        for x in range(grid):
            u = x / (grid - 1)
            if spec.template == "neon4":
                # Emerald/Ocean/Aurora flow cleanly top -> bottom with subtle left-to-right tilt
                t = (v * 0.85 + u * 0.25 - 0.26) / 0.56
            else:
                # Charcoal 3-bar & Pearl flow bottom-left -> top-right
                t = (u * 0.65 + (1.0 - v) * 0.65 - 0.22) / 0.84
            px[x, y] = tri_lerp_rgb(spec.c0, spec.c1, spec.c2, t)
    return img.resize((size, size), Image.BICUBIC)


def draw_thick_arc_mask(
    draw: ImageDraw.ImageDraw,
    cx: float,
    cy: float,
    radius: float,
    stroke: float,
    start_deg: float,
    end_deg: float,
    steps: int = 360,
) -> None:
    """Draw a smooth round-capped circular arc into a grayscale mask using overlapping discs."""
    half = stroke * 0.5
    for i in range(steps + 1):
        ang = math.radians(start_deg + (end_deg - start_deg) * (i / steps))
        x = cx + math.cos(ang) * radius
        y = cy + math.sin(ang) * radius
        draw.ellipse((x - half, y - half, x + half, y + half), fill=255)


def draw_pill_mask(
    draw: ImageDraw.ImageDraw,
    cx: float,
    cy: float,
    width: float,
    height: float,
) -> None:
    """Draw a vertical pill (rounded rectangle with semicircular ends)."""
    x0 = cx - width * 0.5
    x1 = cx + width * 0.5
    y0 = cy - height * 0.5
    y1 = cy + height * 0.5
    r = min(width, height) * 0.5
    draw.rounded_rectangle((x0, y0, x1, y1), radius=r, fill=255)


def build_emblem_mask(template: str, size: int, scale: float = 1.0) -> Image.Image:
    """Render crisp supersampled alpha mask for the template's C + soundwave bars."""
    ss = size * 2
    mask = Image.new("L", (ss, ss), 0)
    draw = ImageDraw.Draw(mask)
    cx = ss * 0.5
    cy = ss * 0.5
    u = ss * scale

    if template == "bevel3":
        # Charcoal 3-bar beveled family (Cobham, Crimson, Copper, Graphite, Amber)
        c_cx = cx + u * 0.005
        radius = u * 0.226
        stroke = u * 0.062
        draw_thick_arc_mask(draw, c_cx, cy, radius, stroke, start_deg=41.0, end_deg=319.0)
        bars = [
            (-0.052, 0.052, 0.258),
            (0.028, 0.052, 0.172),
            (0.108, 0.052, 0.088),
        ]
        for bx, bw, bh in bars:
            draw_pill_mask(draw, cx + u * bx, cy, u * bw, u * bh)

    elif template == "neon4":
        # Deep-navy 4-bar neon family (Emerald, Ocean, Aurora)
        c_cx = cx + u * 0.004
        radius = u * 0.223
        stroke = u * 0.046
        draw_thick_arc_mask(draw, c_cx, cy, radius, stroke, start_deg=42.0, end_deg=318.0)
        bars = [
            (-0.070, 0.032, 0.236),
            (-0.016, 0.032, 0.174),
            (0.038, 0.032, 0.116),
            (0.092, 0.032, 0.066),
        ]
        for bx, bw, bh in bars:
            draw_pill_mask(draw, cx + u * bx, cy, u * bw, u * bh)

    elif template == "pearl3":
        # Pearl flat 3-bar coral on white
        c_cx = cx + u * 0.004
        radius = u * 0.244
        stroke = u * 0.058
        draw_thick_arc_mask(draw, c_cx, cy, radius, stroke, start_deg=42.0, end_deg=318.0)
        bars = [
            (-0.004, 0.056, 0.264),
            (0.084, 0.056, 0.174),
            (0.172, 0.056, 0.088),
        ]
        for bx, bw, bh in bars:
            draw_pill_mask(draw, cx + u * bx, cy, u * bw, u * bh)

    elif template == "sunset3":
        # Sunset crisp white 3-bar on diagonal gradient
        c_cx = cx + u * 0.008
        radius = u * 0.272
        stroke = u * 0.050
        draw_thick_arc_mask(draw, c_cx, cy, radius, stroke, start_deg=43.0, end_deg=317.0)
        bars = [
            (-0.068, 0.048, 0.296),
            (0.020, 0.048, 0.200),
            (0.108, 0.048, 0.100),
        ]
        for bx, bw, bh in bars:
            draw_pill_mask(draw, cx + u * bx, cy, u * bw, u * bh)
    else:
        raise ValueError(f"Unknown template: {template}")

    return mask.resize((size, size), Image.LANCZOS)


def render_emblem_rgba(spec: VariantSpec, size: int, scale: float = 1.0) -> Image.Image:
    """Render the emblem (with glow/shadow/bevel) onto a transparent RGBA canvas."""
    mask = build_emblem_mask(spec.template, size, scale=scale)
    grad = make_emblem_gradient(spec, size)
    layer = Image.new("RGBA", (size, size), (0, 0, 0, 0))

    # 1. Soft shadow (Pearl) or luminous glow (Dark/Neon/Sunset)
    if spec.template == "pearl3":
        # Subtle grounding shadow under the C emblem matching Desktop smilering.ico
        shadow = Image.new("RGBA", (size, size), (0, 0, 0, 0))
        sd = ImageDraw.Draw(shadow)
        ew = size * 0.34 * scale
        eh = size * 0.045 * scale
        scx = size * 0.50
        scy = size * (0.50 + 0.315 * scale)
        sd.ellipse((scx - ew * 0.5, scy - eh * 0.5, scx + ew * 0.5, scy + eh * 0.5), fill=(70, 65, 80, 56))
        shadow = shadow.filter(ImageFilter.GaussianBlur(radius=size * 0.032 * scale))
        layer = Image.alpha_composite(layer, shadow)
    else:
        # Outer colored bloom halo
        blur_r = size * (0.048 if spec.template == "neon4" else 0.036) * scale
        glow_mask = mask.filter(ImageFilter.GaussianBlur(radius=blur_r))
        glow_alpha = glow_mask.point(lambda a: int(min(255, a * spec.glow_alpha * 1.45)))
        if spec.template == "neon4":
            # Use emblem gradient itself for rich multi-color neon halo
            glow_img = grad.copy()
            glow_img.putalpha(glow_alpha)
        else:
            glow_img = Image.new("RGBA", (size, size), (*spec.glow_color, 0))
            glow_img.putalpha(glow_alpha)
        layer = Image.alpha_composite(layer, glow_img)

        # Tight secondary inner bloom for neon variants
        if spec.template == "neon4":
            tight_mask = mask.filter(ImageFilter.GaussianBlur(radius=size * 0.014 * scale))
            tight_alpha = tight_mask.point(lambda a: int(min(255, a * 0.55)))
            tight_img = grad.copy()
            tight_img.putalpha(tight_alpha)
            layer = Image.alpha_composite(layer, tight_img)

    # 2. Sharp foreground emblem body
    emblem = grad.convert("RGBA")
    if spec.template == "bevel3":
        # Crisp 3D specular highlight along top-left & shadow along bottom-right
        shift = max(1, int(round(size * 0.0055 * scale)))
        shifted_tl = ImageChops.offset(mask, shift, shift)
        hi_edge = ImageChops.subtract(mask, shifted_tl).filter(ImageFilter.GaussianBlur(radius=max(0.8, size * 0.003 * scale)))
        hi_alpha = hi_edge.point(lambda a: int(min(255, a * 0.42)))
        hi_layer = Image.new("RGBA", (size, size), (255, 255, 255, 0))
        hi_layer.putalpha(hi_alpha)

        shifted_br = ImageChops.offset(mask, -shift, -shift)
        lo_edge = ImageChops.subtract(mask, shifted_br).filter(ImageFilter.GaussianBlur(radius=max(0.8, size * 0.0035 * scale)))
        lo_alpha = lo_edge.point(lambda a: int(min(255, a * 0.36)))
        lo_layer = Image.new("RGBA", (size, size), (0, 0, 0, 0))
        lo_layer.putalpha(lo_alpha)

        emblem = Image.alpha_composite(emblem, hi_layer)
        emblem = Image.alpha_composite(emblem, lo_layer)

    emblem.putalpha(mask)
    layer = Image.alpha_composite(layer, emblem)
    return layer


def render_composite_rgb(spec: VariantSpec, size: int, scale: float = 1.0) -> Image.Image:
    """Render full-bleed opaque RGB icon (background + emblem)."""
    bg = make_background(spec, size).convert("RGBA")
    fg = render_emblem_rgba(spec, size, scale=scale)
    out = Image.alpha_composite(bg, fg)
    return out.convert("RGB")


def render_seasonal_accessory_rgba(
    occasion_id: str,
    size: int,
    *,
    safe_margin: float = 0.08,
) -> Image.Image:
    """Render a crisp 2x-supersampled seasonal accessory layer matching `src/seasonal.rs:paint_logo_overlay`.

    Coordinates are mapped into the inner `[safe_margin, 1 - safe_margin]` box so hats,
    blossoms, and badges sit comfortably inside both iOS squircle and Android circular
    adaptive icon masks without getting clipped at the corners.
    """
    ss = size * 2
    layer = Image.new("RGBA", (ss, ss), (0, 0, 0, 0))
    draw = ImageDraw.Draw(layer)

    box = ss * (1.0 - 2.0 * safe_margin)
    ox = ss * safe_margin
    oy = ss * safe_margin
    s = box

    # Map desktop normalized (u, v) where hats reach v=-0.18..0 and u=1.03 cleanly inside [0, 1] of box
    def pt(u: float, v: float) -> tuple[float, float]:
        # Shift slightly down/left inside box so top-right hats stay inside circular safe zone
        nu = 0.06 + u * 0.84
        nv = 0.16 + v * 0.80
        return (ox + nu * box, oy + nv * box)

    def circle(center: tuple[float, float], r: float, color: tuple[int, int, int, int]) -> None:
        cx, cy = center
        draw.ellipse((cx - r, cy - r, cx + r, cy + r), fill=color)

    def poly(points: list[tuple[float, float]], color: tuple[int, int, int, int]) -> None:
        draw.polygon(points, fill=color)

    def seg(p0: tuple[float, float], p1: tuple[float, float], width: float, color: tuple[int, int, int, int]) -> None:
        w = max(2, int(round(width)))
        draw.line([p0, p1], fill=color, width=w)
        r = width * 0.5
        circle(p0, r, color)
        circle(p1, r, color)

    def blossom(center: tuple[float, float], radius: float, petal: tuple[int, int, int, int], core: tuple[int, int, int, int]) -> None:
        for i in range(5):
            a = i * (2.0 * math.pi / 5.0) - math.pi * 0.5
            p = (center[0] + math.cos(a) * radius * 0.58, center[1] + math.sin(a) * radius * 0.58)
            circle(p, radius * 0.48, petal)
        circle(center, radius * 0.34, core)

    def sparkle(center: tuple[float, float], r: float, color: tuple[int, int, int, int]) -> None:
        w = max(r * 0.24, 2.0)
        seg((center[0] - r, center[1]), (center[0] + r, center[1]), w, color)
        seg((center[0], center[1] - r), (center[0], center[1] + r), w, color)
        circle(center, r * 0.28, (255, 255, 255, 255))

    def star5(center: tuple[float, float], outer: float, inner: float, color: tuple[int, int, int, int]) -> None:
        pts = []
        for i in range(10):
            r = outer if i % 2 == 0 else inner
            a = i * (math.pi / 5.0) - math.pi * 0.5
            pts.append((center[0] + math.cos(a) * r, center[1] + math.sin(a) * r))
        poly(pts, color)

    sc = s * 0.84
    if occasion_id == "winter":
        snow = (245, 250, 255, 248)
        shade = (186, 224, 255, 210)
        poly([pt(0.10, 0.08), pt(0.24, 0.0), pt(0.76, 0.0), pt(0.90, 0.08), pt(0.86, 0.21), pt(0.14, 0.21)], shade)
        for u, v, r in [
            (0.20, 0.10, 0.095), (0.34, 0.07, 0.11), (0.50, 0.08, 0.115),
            (0.66, 0.07, 0.105), (0.80, 0.10, 0.09), (0.26, 0.16, 0.068),
            (0.44, 0.17, 0.072), (0.62, 0.15, 0.064), (0.75, 0.16, 0.058),
        ]:
            circle(pt(u, v), sc * r, snow)
        sparkle(pt(0.84, 0.30), sc * 0.075, (165, 230, 255, 245))
    elif occasion_id == "christmas":
        red = (220, 38, 52, 255)
        red_dark = (172, 24, 38, 255)
        fur = (250, 250, 252, 255)
        circle(pt(0.74, 0.19), sc * 0.19, (0, 0, 0, 75))
        poly([pt(0.44, 0.18), pt(0.90, 0.16), pt(0.79, -0.14)], red)
        poly([pt(0.72, -0.12), pt(1.00, 0.03), pt(0.86, 0.08)], red_dark)
        for u, v, r in [(0.47, 0.18, 0.074), (0.58, 0.17, 0.080), (0.70, 0.165, 0.080), (0.81, 0.17, 0.078), (0.91, 0.185, 0.070)]:
            circle(pt(u, v), sc * r, fur)
        circle(pt(0.99, 0.03), sc * 0.082, fur)
    elif occasion_id == "tet":
        blossom(pt(0.80, 0.13), sc * 0.135, (255, 208, 46, 255), (217, 119, 6, 255))
        blossom(pt(0.61, 0.09), sc * 0.098, (255, 138, 174, 255), (255, 218, 92, 255))
    elif occasion_id == "spring":
        blossom(pt(0.80, 0.13), sc * 0.130, (255, 182, 208, 255), (251, 113, 133, 255))
        blossom(pt(0.61, 0.10), sc * 0.095, (255, 214, 228, 255), (244, 114, 182, 255))
    elif occasion_id == "summer":
        c = pt(0.80, 0.14)
        sun = (255, 204, 51, 255)
        core = (255, 232, 128, 255)
        circle(c, sc * 0.16, (255, 196, 46, 100))
        for i in range(8):
            a = i * (2.0 * math.pi / 8.0)
            p0 = (c[0] + math.cos(a) * sc * 0.135, c[1] + math.sin(a) * sc * 0.135)
            p1 = (c[0] + math.cos(a) * sc * 0.215, c[1] + math.sin(a) * sc * 0.215)
            seg(p0, p1, sc * 0.034, sun)
        circle(c, sc * 0.11, sun)
        circle(c, sc * 0.068, core)
    elif occasion_id == "autumn":
        leaf = (234, 88, 12, 255)
        tip = (251, 191, 36, 255)
        circle(pt(0.80, 0.14), sc * 0.115, (234, 88, 12, 85))
        poly([
            pt(0.80, -0.02), pt(0.85, 0.09), pt(0.96, 0.07),
            pt(0.88, 0.16), pt(0.93, 0.24), pt(0.82, 0.21),
            pt(0.80, 0.28), pt(0.78, 0.21), pt(0.67, 0.24),
            pt(0.72, 0.16), pt(0.64, 0.07), pt(0.75, 0.09),
        ], leaf)
        circle(pt(0.80, 0.13), sc * 0.045, tip)
    elif occasion_id == "mid_autumn":
        c = pt(0.81, 0.13)
        circle(c, sc * 0.18, (253, 224, 71, 65))
        circle(c, sc * 0.125, (253, 224, 71, 255))
        circle(pt(0.86, 0.095), sc * 0.105, (18, 22, 42, 255))
        sparkle(pt(0.63, 0.11), sc * 0.068, (254, 240, 138, 255))
    elif occasion_id == "halloween":
        hat = (88, 28, 135, 255)
        band = (249, 115, 22, 255)
        brim = (66, 20, 104, 255)
        poly([pt(0.45, 0.17), pt(0.95, 0.19), pt(0.74, -0.16)], hat)
        seg(pt(0.39, 0.18), pt(1.00, 0.20), sc * 0.075, brim)
        seg(pt(0.54, 0.13), pt(0.88, 0.145), sc * 0.045, band)
        bc = pt(0.71, 0.14)
        bw, bh = sc * 0.062, sc * 0.052
        draw.rounded_rectangle((bc[0] - bw * 0.5, bc[1] - bh * 0.5, bc[0] + bw * 0.5, bc[1] + bh * 0.5), radius=max(2, int(sc * 0.01)), fill=(253, 224, 71, 255))
    elif occasion_id == "valentine":
        c = pt(0.80, 0.15)
        r = sc * 0.084
        heart = (244, 63, 94, 255)
        circle(c, sc * 0.15, (244, 63, 94, 75))
        circle((c[0] - r * 0.65, c[1] - r * 0.35), r, heart)
        circle((c[0] + r * 0.65, c[1] - r * 0.35), r, heart)
        poly([(c[0] - r * 1.55, c[1] - r * 0.05), (c[0] + r * 1.55, c[1] - r * 0.05), (c[0], c[1] + r * 1.75)], heart)
    elif occasion_id == "womens_day":
        circle(pt(0.71, 0.19), sc * 0.062, (34, 197, 94, 255))
        blossom(pt(0.80, 0.13), sc * 0.13, (244, 114, 182, 255), (190, 24, 93, 255))
    elif occasion_id == "teachers_day":
        blossom(pt(0.80, 0.14), sc * 0.14, (250, 204, 21, 255), (120, 53, 15, 255))
    elif occasion_id == "birthday":
        hat = (236, 72, 153, 255)
        stripe = (250, 204, 21, 255)
        poly([pt(0.54, 0.19), pt(0.92, 0.14), pt(0.70, -0.15)], hat)
        seg(pt(0.60, 0.09), pt(0.86, 0.05), sc * 0.04, stripe)
        circle(pt(0.70, -0.15), sc * 0.065, stripe)
        circle(pt(0.18, 0.17), sc * 0.042, (56, 189, 248, 255))
        circle(pt(0.89, 0.34), sc * 0.038, stripe)
    elif occasion_id == "new_year":
        sparkle(pt(0.80, 0.13), sc * 0.15, (253, 224, 71, 255))
        sparkle(pt(0.61, 0.09), sc * 0.085, (251, 146, 60, 255))
    elif occasion_id == "hung_kings":
        c = pt(0.80, 0.14)
        circle(c, sc * 0.16, (245, 158, 11, 80))
        sparkle(c, sc * 0.125, (252, 211, 77, 255))
    elif occasion_id == "national_day":
        c = pt(0.80, 0.14)
        circle(c, sc * 0.145, (218, 37, 29, 255))
        star5(c, sc * 0.098, sc * 0.042, (255, 222, 0, 255))
    else:
        raise ValueError(f"Unknown occasion: {occasion_id}")

    return layer.resize((size, size), Image.LANCZOS)


def render_seasonal_flagship_rgba(
    flagship: VariantSpec,
    occasion_id: str,
    size: int,
    *,
    emblem_scale: float,
    safe_margin: float,
    y_shift_frac: float = 0.045,
) -> Image.Image:
    """Render flagship Cobham emblem slightly shifted down + crisp seasonal accessory on transparent RGBA."""
    emblem = render_emblem_rgba(flagship, size, scale=emblem_scale)
    shift_y = int(round(size * y_shift_frac))
    shifted = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    shifted.paste(emblem, (0, shift_y), emblem)
    acc = render_seasonal_accessory_rgba(occasion_id, size, safe_margin=safe_margin)
    return Image.alpha_composite(shifted, acc)


def write_seasonal_mobile_assets(flagship: VariantSpec, occasion_id: str, ios_appiconset: str) -> None:
    xcassets = REPO_ROOT / "ios/CobhamMusic/Resources/Assets.xcassets"
    res_dir = REPO_ROOT / "android/app/src/main/res"
    mipmap_dir = res_dir / "mipmap-xxxhdpi"
    anydpi_dir = res_dir / "mipmap-anydpi-v26"
    drawable_dir = res_dir / "drawable-nodpi"

    # 1. iOS 1024x1024 opaque RGB + 180x180 preview
    bg_1024 = make_background(flagship, 1024).convert("RGBA")
    fg_1024 = render_seasonal_flagship_rgba(
        flagship,
        occasion_id,
        1024,
        emblem_scale=0.90,
        safe_margin=0.06,
        y_shift_frac=0.045,
    )
    icon_1024 = Image.alpha_composite(bg_1024, fg_1024).convert("RGB")

    appicon_dir = xcassets / f"{ios_appiconset}.appiconset"
    appicon_dir.mkdir(parents=True, exist_ok=True)
    icon_1024.save(appicon_dir / "icon.png", format="PNG", optimize=True)
    write_json(
        appicon_dir / "Contents.json",
        {
            "images": [
                {
                    "filename": "icon.png",
                    "idiom": "universal",
                    "platform": "ios",
                    "size": "1024x1024",
                }
            ],
            "info": {"author": "xcode", "version": 1},
        },
    )

    preview_dir = xcassets / f"IconPreview_seasonal_{occasion_id}.imageset"
    preview_dir.mkdir(parents=True, exist_ok=True)
    icon_1024.resize((180, 180), Image.LANCZOS).save(preview_dir / "preview.png", format="PNG", optimize=True)
    write_json(
        preview_dir / "Contents.json",
        {
            "images": [
                {
                    "filename": "preview.png",
                    "idiom": "universal",
                    "scale": "3x",
                }
            ],
            "info": {"author": "xcode", "version": 1},
        },
    )

    # 2. Android legacy 512x512 RGB + Compose 192x192 preview + Adaptive foreground 432x432 (reuses ic_launcher_bg_default)
    icon_1024.resize((512, 512), Image.LANCZOS).save(
        mipmap_dir / f"ic_launcher_seasonal_{occasion_id}.png", format="PNG", optimize=True
    )
    icon_1024.resize((192, 192), Image.LANCZOS).save(
        drawable_dir / f"icon_preview_seasonal_{occasion_id}.png", format="PNG", optimize=True
    )

    fg_432 = render_seasonal_flagship_rgba(
        flagship,
        occasion_id,
        432,
        emblem_scale=0.58,
        safe_margin=0.20,
        y_shift_frac=0.032,
    )
    fade_mask = Image.new("L", (432, 432), 0)
    ImageDraw.Draw(fade_mask).ellipse((24, 24, 408, 408), fill=255)
    fade_mask = fade_mask.filter(ImageFilter.GaussianBlur(radius=10))
    fg_432.putalpha(ImageChops.multiply(fg_432.getchannel("A"), fade_mask))
    fg_432.save(drawable_dir / f"ic_launcher_fg_seasonal_{occasion_id}.png", format="PNG", optimize=True)

    xml_text = (
        '<?xml version="1.0" encoding="utf-8"?>\n'
        '<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">\n'
        '    <background android:drawable="@drawable/ic_launcher_bg_default" />\n'
        f'    <foreground android:drawable="@drawable/ic_launcher_fg_seasonal_{occasion_id}" />\n'
        '</adaptive-icon>\n'
    )
    (anydpi_dir / f"ic_launcher_seasonal_{occasion_id}.xml").write_text(xml_text, encoding="utf-8")


def write_json(path: Path, payload: dict) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(payload, indent=2) + "\n", encoding="utf-8")


def write_ios_assets(spec: VariantSpec, icon_1024: Image.Image) -> None:
    xcassets = REPO_ROOT / "ios/CobhamMusic/Resources/Assets.xcassets"

    # 1. AppIcon*.appiconset (1024x1024 opaque RGB)
    appicon_dir = xcassets / f"{spec.ios_appiconset}.appiconset"
    appicon_dir.mkdir(parents=True, exist_ok=True)
    icon_1024.save(appicon_dir / spec.ios_png_name, format="PNG", optimize=True)
    write_json(
        appicon_dir / "Contents.json",
        {
            "images": [
                {
                    "filename": spec.ios_png_name,
                    "idiom": "universal",
                    "platform": "ios",
                    "size": "1024x1024",
                }
            ],
            "info": {"author": "xcode", "version": 1},
        },
    )

    # 2. IconPreview_<slug>.imageset (180x180 opaque RGB, 3x)
    preview_dir = xcassets / f"IconPreview_{spec.ios_preview_slug}.imageset"
    preview_dir.mkdir(parents=True, exist_ok=True)
    preview_180 = icon_1024.resize((180, 180), Image.LANCZOS)
    preview_180.save(preview_dir / "preview.png", format="PNG", optimize=True)
    write_json(
        preview_dir / "Contents.json",
        {
            "images": [
                {
                    "filename": "preview.png",
                    "idiom": "universal",
                    "scale": "3x",
                }
            ],
            "info": {"author": "xcode", "version": 1},
        },
    )


def write_android_assets(spec: VariantSpec, icon_1024: Image.Image) -> None:
    res_dir = REPO_ROOT / "android/app/src/main/res"
    mipmap_dir = res_dir / "mipmap-xxxhdpi"
    anydpi_dir = res_dir / "mipmap-anydpi-v26"
    drawable_dir = res_dir / "drawable-nodpi"
    mipmap_dir.mkdir(parents=True, exist_ok=True)
    anydpi_dir.mkdir(parents=True, exist_ok=True)
    drawable_dir.mkdir(parents=True, exist_ok=True)

    # 1. Legacy 512x512 RGB fallback mipmap
    legacy_512 = icon_1024.resize((512, 512), Image.LANCZOS)
    legacy_512.save(mipmap_dir / f"{spec.android_mipmap_name}.png", format="PNG", optimize=True)

    # 2. Compose 192x192 RGB in-app preview drawable
    preview_192 = icon_1024.resize((192, 192), Image.LANCZOS)
    preview_192.save(drawable_dir / f"icon_preview_{spec.android_slug}.png", format="PNG", optimize=True)

    # 3. Adaptive Icon layers (432x432 = 108dp @ xxxhdpi)
    # Visible launcher viewport is 72/108 (66.7%) and safe zone is 66/108 (61.1%);
    # scaling emblem to 0.64 (0.56 for sunset3) gives identical visual breathing room as Desktop/iOS.
    bg_432 = make_background(spec, 432)
    bg_432.save(drawable_dir / f"ic_launcher_bg_{spec.android_slug}.png", format="PNG", optimize=True)

    fg_scale = 0.56 if spec.template == "sunset3" else 0.64
    fg_432 = render_emblem_rgba(spec, 432, scale=fg_scale)
    # Guarantee outer bleed margin stays strictly transparent outside safe-zone + glow radius
    fade_mask = Image.new("L", (432, 432), 0)
    fd = ImageDraw.Draw(fade_mask)
    fd.ellipse((24, 24, 408, 408), fill=255)
    fade_mask = fade_mask.filter(ImageFilter.GaussianBlur(radius=10))
    fg_alpha = ImageChops.multiply(fg_432.getchannel("A"), fade_mask)
    fg_432.putalpha(fg_alpha)
    fg_432.save(drawable_dir / f"ic_launcher_fg_{spec.android_slug}.png", format="PNG", optimize=True)

    # 4. Adaptive Icon XML descriptor
    xml_text = (
        '<?xml version="1.0" encoding="utf-8"?>\n'
        '<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">\n'
        f'    <background android:drawable="@drawable/ic_launcher_bg_{spec.android_slug}" />\n'
        f'    <foreground android:drawable="@drawable/ic_launcher_fg_{spec.android_slug}" />\n'
        '</adaptive-icon>\n'
    )
    (anydpi_dir / f"{spec.android_mipmap_name}.xml").write_text(xml_text, encoding="utf-8")


def build_contact_sheet(out_path: Path) -> None:
    """Create a side-by-side comparison sheet: Desktop (top) vs Generated iOS squircle (mid) vs Android adaptive circle (bot)."""
    desktop_paths = {
        "classic": REPO_ROOT / "assets/icon/icon.png",
        "crimson": REPO_ROOT / "assets/icon/variants/official.ico",
        "pearl": REPO_ROOT / "assets/icon/variants/smilering.ico",
        "copper": REPO_ROOT / "assets/icon/variants/gear.ico",
        "emerald": REPO_ROOT / "assets/icon/variants/wave.ico",
        "graphite": REPO_ROOT / "assets/icon/variants/vinyl.ico",
        "amber": REPO_ROOT / "assets/icon/variants/lyrics.ico",
        "ocean": REPO_ROOT / "assets/icon/variants/duet.ico",
        "aurora": REPO_ROOT / "assets/icon/variants/kawarp.ico",
        "sunset": REPO_ROOT / "assets/icon/variants/fluent.ico",
    }
    cell = 136
    pad = 16
    w = len(VARIANTS) * (cell + pad) + pad
    h = 3 * (cell + pad) + pad + 28
    sheet = Image.new("RGBA", (w, h), (26, 26, 32, 255))
    draw = ImageDraw.Draw(sheet)

    # Rounded squircle mask for iOS preview
    sq_mask = Image.new("L", (cell, cell), 0)
    ImageDraw.Draw(sq_mask).rounded_rectangle((0, 0, cell - 1, cell - 1), radius=int(cell * 0.23), fill=255)
    circ_mask = Image.new("L", (cell, cell), 0)
    ImageDraw.Draw(circ_mask).ellipse((0, 0, cell - 1, cell - 1), fill=255)

    xcassets = REPO_ROOT / "ios/CobhamMusic/Resources/Assets.xcassets"
    drawable_dir = REPO_ROOT / "android/app/src/main/res/drawable-nodpi"

    for i, spec in enumerate(VARIANTS):
        x = pad + i * (cell + pad)
        # Row 0: Desktop reference
        d_im = Image.open(desktop_paths[spec.logical_id]).convert("RGBA").resize((cell, cell), Image.LANCZOS)
        sheet.paste(d_im, (x, pad), d_im)
        # Row 1: Generated iOS 1024px masked as iOS squircle
        ios_im = Image.open(xcassets / f"{spec.ios_appiconset}.appiconset" / spec.ios_png_name).convert("RGBA").resize((cell, cell), Image.LANCZOS)
        sheet.paste(ios_im, (x, pad + (cell + pad)), sq_mask)
        # Row 2: Generated Android Adaptive (cropped to central 72/108 viewport + circular launcher mask)
        bg = Image.open(drawable_dir / f"ic_launcher_bg_{spec.android_slug}.png").convert("RGBA")
        fg = Image.open(drawable_dir / f"ic_launcher_fg_{spec.android_slug}.png").convert("RGBA")
        comp = Image.alpha_composite(bg, fg)
        margin = int(432 * (18 / 108))  # 72dp visible window out of 108dp
        comp = comp.crop((margin, margin, 432 - margin, 432 - margin)).resize((cell, cell), Image.LANCZOS)
        sheet.paste(comp, (x, pad + 2 * (cell + pad)), circ_mask)
        draw.text((x + 4, h - 22), spec.logical_id, fill=(235, 235, 245, 255))

    out_path.parent.mkdir(parents=True, exist_ok=True)
    sheet.save(out_path)
    print(f"Saved visual comparison sheet: {out_path}")


def build_seasonal_contact_sheet(out_path: Path) -> None:
    """Create a 5x3 grid preview of all 15 seasonal Home Screen icons (iOS squircle + Android circle)."""
    cell = 112
    pad = 14
    cols = 5
    rows = 3
    w = cols * (cell * 2 + pad * 2) + pad
    h = rows * (cell + pad + 20) + pad
    sheet = Image.new("RGBA", (w, h), (24, 24, 30, 255))
    draw = ImageDraw.Draw(sheet)

    sq_mask = Image.new("L", (cell, cell), 0)
    ImageDraw.Draw(sq_mask).rounded_rectangle((0, 0, cell - 1, cell - 1), radius=int(cell * 0.23), fill=255)
    circ_mask = Image.new("L", (cell, cell), 0)
    ImageDraw.Draw(circ_mask).ellipse((0, 0, cell - 1, cell - 1), fill=255)

    xcassets = REPO_ROOT / "ios/CobhamMusic/Resources/Assets.xcassets"
    drawable_dir = REPO_ROOT / "android/app/src/main/res/drawable-nodpi"
    bg_default = Image.open(drawable_dir / "ic_launcher_bg_default.png").convert("RGBA")

    for i, (occ_id, ios_set) in enumerate(SEASONAL_OCCASIONS):
        col = i % cols
        row = i // cols
        x = pad + col * (cell * 2 + pad * 2)
        y = pad + row * (cell + pad + 20)
        ios_im = Image.open(xcassets / f"{ios_set}.appiconset/icon.png").convert("RGBA").resize((cell, cell), Image.LANCZOS)
        sheet.paste(ios_im, (x, y), sq_mask)

        fg = Image.open(drawable_dir / f"ic_launcher_fg_seasonal_{occ_id}.png").convert("RGBA")
        comp = Image.alpha_composite(bg_default, fg)
        margin = int(432 * (18 / 108))
        comp = comp.crop((margin, margin, 432 - margin, 432 - margin)).resize((cell, cell), Image.LANCZOS)
        sheet.paste(comp, (x + cell + 8, y), circ_mask)
        draw.text((x + 4, y + cell + 3), occ_id, fill=(235, 235, 245, 255))

    out_path.parent.mkdir(parents=True, exist_ok=True)
    sheet.save(out_path)
    print(f"Saved seasonal visual sheet: {out_path}")


def main() -> None:
    parser = argparse.ArgumentParser(description="Generate Cobham Music mobile icon assets")
    parser.add_argument("--contact-sheet", type=Path, default=None, help="Optional path to save visual comparison PNG")
    parser.add_argument("--seasonal-sheet", type=Path, default=None, help="Optional path to save 15-occasion seasonal sheet PNG")
    args = parser.parse_args()

    for spec in VARIANTS:
        icon_1024 = render_composite_rgb(spec, 1024, scale=1.0)
        write_ios_assets(spec, icon_1024)
        write_android_assets(spec, icon_1024)
        print(f"Generated {spec.logical_id:10s} -> iOS:{spec.ios_appiconset} / Android:{spec.android_mipmap_name}")

    flagship = VARIANTS[0]
    for occ_id, ios_set in SEASONAL_OCCASIONS:
        write_seasonal_mobile_assets(flagship, occ_id, ios_set)
        print(f"Generated seasonal:{occ_id:13s} -> iOS:{ios_set} / Android:ic_launcher_seasonal_{occ_id}")

    if args.contact_sheet:
        build_contact_sheet(args.contact_sheet)
    if args.seasonal_sheet:
        build_seasonal_contact_sheet(args.seasonal_sheet)


if __name__ == "__main__":
    main()
