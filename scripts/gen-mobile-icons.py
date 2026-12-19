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


def main() -> None:
    parser = argparse.ArgumentParser(description="Generate Cobham Music mobile icon assets")
    parser.add_argument("--contact-sheet", type=Path, default=None, help="Optional path to save visual comparison PNG")
    args = parser.parse_args()

    for spec in VARIANTS:
        icon_1024 = render_composite_rgb(spec, 1024, scale=1.0)
        write_ios_assets(spec, icon_1024)
        write_android_assets(spec, icon_1024)
        print(f"Generated {spec.logical_id:10s} -> iOS:{spec.ios_appiconset} / Android:{spec.android_mipmap_name}")

    if args.contact_sheet:
        build_contact_sheet(args.contact_sheet)


if __name__ == "__main__":
    main()
