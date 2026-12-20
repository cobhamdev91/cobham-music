#!/usr/bin/env python3
"""Automated verification tests for Mobile 10-Variant Cobham Music Logos & Seasonal Overlays."""

from __future__ import annotations

import json
import unittest
import xml.etree.ElementTree as ET
from pathlib import Path
from PIL import Image

REPO_ROOT = Path(__file__).resolve().parent.parent

VARIANTS = [
    # (logical_id, ios_appiconset, ios_png_name, ios_preview_slug, android_mipmap_name, android_slug)
    ("classic",  "AppIcon",         "AppIcon-1024.png", "default",  "ic_launcher",          "default"),
    ("crimson",  "AppIconCrimson",  "icon.png",         "crimson",  "ic_launcher_crimson",  "crimson"),
    ("pearl",    "AppIconPearl",    "icon.png",         "pearl",    "ic_launcher_pearl",    "pearl"),
    ("copper",   "AppIconCopper",   "icon.png",         "copper",   "ic_launcher_copper",   "copper"),
    ("emerald",  "AppIconEmerald",  "icon.png",         "emerald",  "ic_launcher_emerald",  "emerald"),
    ("graphite", "AppIconObsidian", "icon.png",         "obsidian", "ic_launcher_obsidian", "obsidian"),
    ("amber",    "AppIconGold",     "icon.png",         "gold",     "ic_launcher_gold",     "gold"),
    ("ocean",    "AppIconOcean",    "icon.png",         "ocean",    "ic_launcher_ocean",    "ocean"),
    ("aurora",   "AppIconAurora",   "icon.png",         "aurora",   "ic_launcher_aurora",   "aurora"),
    ("sunset",   "AppIconSunset",   "icon.png",         "sunset",   "ic_launcher_sunset",   "sunset"),
]

OCCASIONS_15 = [
    "winter",
    "christmas",
    "tet",
    "spring",
    "summer",
    "autumn",
    "mid_autumn",
    "halloween",
    "valentine",
    "womens_day",
    "teachers_day",
    "birthday",
    "new_year",
    "hung_kings",
    "national_day",
]

SEASONAL_HOME_ICONS = [
    # (occasion_id, ios_appiconset, android_alias_suffix)
    ("winter",       "AppIconSeasonalWinter",      "LauncherSeasonalWinter"),
    ("christmas",    "AppIconSeasonalChristmas",   "LauncherSeasonalChristmas"),
    ("tet",          "AppIconSeasonalTet",         "LauncherSeasonalTet"),
    ("spring",       "AppIconSeasonalSpring",      "LauncherSeasonalSpring"),
    ("summer",       "AppIconSeasonalSummer",      "LauncherSeasonalSummer"),
    ("autumn",       "AppIconSeasonalAutumn",      "LauncherSeasonalAutumn"),
    ("mid_autumn",   "AppIconSeasonalMidAutumn",   "LauncherSeasonalMidAutumn"),
    ("halloween",    "AppIconSeasonalHalloween",   "LauncherSeasonalHalloween"),
    ("valentine",    "AppIconSeasonalValentine",   "LauncherSeasonalValentine"),
    ("womens_day",   "AppIconSeasonalWomensDay",   "LauncherSeasonalWomensDay"),
    ("teachers_day", "AppIconSeasonalTeachersDay", "LauncherSeasonalTeachersDay"),
    ("birthday",     "AppIconSeasonalBirthday",    "LauncherSeasonalBirthday"),
    ("new_year",     "AppIconSeasonalNewYear",     "LauncherSeasonalNewYear"),
    ("hung_kings",   "AppIconSeasonalHungKings",   "LauncherSeasonalHungKings"),
    ("national_day", "AppIconSeasonalNationalDay", "LauncherSeasonalNationalDay"),
]


class TestMobileIconAssets(unittest.TestCase):
    """Validates all 10 iOS and Android icon assets, adaptive XMLs, and safe zones."""

    def test_ios_appiconsets_are_1024_opaque_rgb(self) -> None:
        xcassets = REPO_ROOT / "ios/CobhamMusic/Resources/Assets.xcassets"
        for logical_id, appiconset, png_name, *_ in VARIANTS:
            with self.subTest(variant=logical_id, set=appiconset):
                folder = xcassets / f"{appiconset}.appiconset"
                self.assertTrue(folder.is_dir(), f"Missing {folder}")
                contents_path = folder / "Contents.json"
                self.assertTrue(contents_path.is_file(), f"Missing {contents_path}")
                data = json.loads(contents_path.read_text(encoding="utf-8"))
                self.assertEqual(data["images"][0]["filename"], png_name)
                self.assertEqual(data["images"][0]["size"], "1024x1024")
                img_path = folder / png_name
                self.assertTrue(img_path.is_file(), f"Missing {img_path}")
                with Image.open(img_path) as im:
                    self.assertEqual(im.size, (1024, 1024), f"{img_path} size must be 1024x1024")
                    self.assertEqual(im.mode, "RGB", f"{img_path} must be opaque RGB (no alpha)")

    def test_ios_preview_imagesets_are_180_rgb(self) -> None:
        xcassets = REPO_ROOT / "ios/CobhamMusic/Resources/Assets.xcassets"
        for logical_id, _, _, preview_slug, *_ in VARIANTS:
            with self.subTest(variant=logical_id, preview=preview_slug):
                folder = xcassets / f"IconPreview_{preview_slug}.imageset"
                self.assertTrue(folder.is_dir(), f"Missing {folder}")
                contents_path = folder / "Contents.json"
                data = json.loads(contents_path.read_text(encoding="utf-8"))
                self.assertEqual(data["images"][0]["filename"], "preview.png")
                self.assertEqual(data["images"][0]["scale"], "3x")
                img_path = folder / "preview.png"
                self.assertTrue(img_path.is_file(), f"Missing {img_path}")
                with Image.open(img_path) as im:
                    self.assertEqual(im.size, (180, 180))
                    self.assertEqual(im.mode, "RGB")

    def test_android_legacy_mipmaps_are_512_opaque_rgb(self) -> None:
        mipmap_dir = REPO_ROOT / "android/app/src/main/res/mipmap-xxxhdpi"
        for logical_id, _, _, _, mipmap_name, _ in VARIANTS:
            with self.subTest(variant=logical_id, mipmap=mipmap_name):
                img_path = mipmap_dir / f"{mipmap_name}.png"
                self.assertTrue(img_path.is_file(), f"Missing {img_path}")
                with Image.open(img_path) as im:
                    self.assertEqual(im.size, (512, 512))
                    self.assertEqual(im.mode, "RGB")

    def test_android_adaptive_icons_and_layers_exist_with_safe_zone(self) -> None:
        res_dir = REPO_ROOT / "android/app/src/main/res"
        anydpi_dir = res_dir / "mipmap-anydpi-v26"
        drawable_dir = res_dir / "drawable-nodpi"
        for logical_id, _, _, _, mipmap_name, android_slug in VARIANTS:
            with self.subTest(variant=logical_id, mipmap=mipmap_name):
                xml_path = anydpi_dir / f"{mipmap_name}.xml"
                self.assertTrue(xml_path.is_file(), f"Missing {xml_path}")
                root = ET.parse(xml_path).getroot()
                self.assertEqual(root.tag, "adaptive-icon")
                android_ns = "{http://schemas.android.com/apk/res/android}"
                bg_elem = root.find("background")
                fg_elem = root.find("foreground")
                self.assertIsNotNone(bg_elem)
                self.assertIsNotNone(fg_elem)
                self.assertEqual(bg_elem.attrib.get(f"{android_ns}drawable"), f"@drawable/ic_launcher_bg_{android_slug}")
                self.assertEqual(fg_elem.attrib.get(f"{android_ns}drawable"), f"@drawable/ic_launcher_fg_{android_slug}")

                bg_path = drawable_dir / f"ic_launcher_bg_{android_slug}.png"
                fg_path = drawable_dir / f"ic_launcher_fg_{android_slug}.png"
                self.assertTrue(bg_path.is_file(), f"Missing {bg_path}")
                self.assertTrue(fg_path.is_file(), f"Missing {fg_path}")
                with Image.open(bg_path) as bg:
                    self.assertEqual(bg.size, (432, 432))
                    self.assertEqual(bg.mode, "RGB")
                with Image.open(fg_path) as fg:
                    self.assertEqual(fg.size, (432, 432))
                    self.assertEqual(fg.mode, "RGBA")
                    # Corners outside the adaptive icon safe zone must be fully transparent
                    for corner in [(0, 0), (431, 0), (0, 431), (431, 431), (20, 216), (411, 216)]:
                        self.assertEqual(fg.getpixel(corner)[3], 0, f"{fg_path} corner {corner} must be transparent")
                    # Center region must contain non-transparent emblem pixels
                    alpha = fg.getchannel("A")
                    bbox = alpha.getbbox()
                    self.assertIsNotNone(bbox, f"{fg_path} has empty foreground")

    def test_android_compose_previews_are_192_rgb(self) -> None:
        drawable_dir = REPO_ROOT / "android/app/src/main/res/drawable-nodpi"
        for logical_id, _, _, _, _, android_slug in VARIANTS:
            with self.subTest(variant=logical_id, preview=android_slug):
                img_path = drawable_dir / f"icon_preview_{android_slug}.png"
                self.assertTrue(img_path.is_file(), f"Missing {img_path}")
                with Image.open(img_path) as im:
                    self.assertEqual(im.size, (192, 192))
                    self.assertEqual(im.mode, "RGB")

    def test_no_legacy_variant_svgs_remain(self) -> None:
        svgs = list((REPO_ROOT / "assets/icon/variants").glob("*.svg"))
        self.assertEqual(svgs, [], f"Legacy variant SVGs should be removed: {svgs}")

    def test_seasonal_15_ios_and_android_home_screen_icons_exist(self) -> None:
        xcassets = REPO_ROOT / "ios/CobhamMusic/Resources/Assets.xcassets"
        res_dir = REPO_ROOT / "android/app/src/main/res"
        android_ns = "{http://schemas.android.com/apk/res/android}"
        for occ_id, ios_set, _ in SEASONAL_HOME_ICONS:
            with self.subTest(occasion=occ_id):
                # iOS 1024px RGB appiconset
                app_dir = xcassets / f"{ios_set}.appiconset"
                self.assertTrue(app_dir.is_dir(), f"Missing {app_dir}")
                with Image.open(app_dir / "icon.png") as im:
                    self.assertEqual(im.size, (1024, 1024))
                    self.assertEqual(im.mode, "RGB")
                # iOS 180px RGB preview
                prev_dir = xcassets / f"IconPreview_seasonal_{occ_id}.imageset"
                self.assertTrue(prev_dir.is_dir(), f"Missing {prev_dir}")
                with Image.open(prev_dir / "preview.png") as im:
                    self.assertEqual(im.size, (180, 180))
                    self.assertEqual(im.mode, "RGB")
                # Android adaptive XML reusing ic_launcher_bg_default + dedicated fg
                xml_path = res_dir / "mipmap-anydpi-v26" / f"ic_launcher_seasonal_{occ_id}.xml"
                self.assertTrue(xml_path.is_file(), f"Missing {xml_path}")
                root = ET.parse(xml_path).getroot()
                self.assertEqual(root.find("background").attrib.get(f"{android_ns}drawable"), "@drawable/ic_launcher_bg_default")
                self.assertEqual(root.find("foreground").attrib.get(f"{android_ns}drawable"), f"@drawable/ic_launcher_fg_seasonal_{occ_id}")
                with Image.open(res_dir / "drawable-nodpi" / f"ic_launcher_fg_seasonal_{occ_id}.png") as fg:
                    self.assertEqual(fg.size, (432, 432))
                    self.assertEqual(fg.mode, "RGBA")
                with Image.open(res_dir / "mipmap-xxxhdpi" / f"ic_launcher_seasonal_{occ_id}.png") as leg:
                    self.assertEqual(leg.size, (512, 512))
                    self.assertEqual(leg.mode, "RGB")
                with Image.open(res_dir / "drawable-nodpi" / f"icon_preview_seasonal_{occ_id}.png") as aprev:
                    self.assertEqual(aprev.size, (192, 192))
                    self.assertEqual(aprev.mode, "RGB")


class TestIosLogoIntegration(unittest.TestCase):
    """Validates iOS 10-icon catalog, reactive state, 15 seasonal overlays, and UI wiring."""

    def test_cobham_brand_logo_covers_all_15_occasions_unclipped(self) -> None:
        logo_swift = REPO_ROOT / "ios/CobhamMusic/Sources/CobhamBrandLogo.swift"
        self.assertTrue(logo_swift.is_file(), "Missing CobhamBrandLogo.swift")
        text = logo_swift.read_text(encoding="utf-8")
        self.assertIn("struct CobhamBrandLogo: View", text)
        self.assertIn("struct SeasonalLogoOverlay: View", text)
        for occ in OCCASIONS_15:
            with self.subTest(occasion=occ):
                self.assertIn(f'"{occ}"', text, f"Occasion {occ} missing in CobhamBrandLogo.swift")
        # Ensure canvas allows drawing outside [0, 1] bounds (hats/blossoms extend beyond top rim)
        self.assertNotIn(".clipped()", text)

    def test_app_icon_option_maps_all_10_variants_and_legacy_names(self) -> None:
        src = (REPO_ROOT / "ios/CobhamMusic/Sources/SpotifySyncView.swift").read_text(encoding="utf-8")
        for expected_alt in [
            "AppIconCrimson",
            "AppIconPearl",
            "AppIconCopper",
            "AppIconEmerald",
            "AppIconObsidian",
            "AppIconGold",
            "AppIconOcean",
            "AppIconAurora",
            "AppIconSunset",
        ]:
            self.assertIn(f'"{expected_alt}"', src, f"Missing alternateIconName {expected_alt}")
        for expected_raw in [
            '"default"', '"crimson"', '"pearl"', '"copper"', '"emerald"',
            '"obsidian"', '"gold"', '"ocean"', '"aurora"', '"sunset"',
        ]:
            self.assertIn(expected_raw, src, f"Missing rawValue {expected_raw}")
        self.assertIn("CobhamBrandLogo(", src)
        self.assertIn("player.selectedAppIcon", src)

    def test_audio_player_publishes_selected_app_icon_and_logo_occasion(self) -> None:
        src = (REPO_ROOT / "ios/CobhamMusic/Sources/AudioPlayerManager.swift").read_text(encoding="utf-8")
        self.assertIn("@Published var selectedAppIcon: AppIconOption", src)
        self.assertIn("var activeLogoOccasionId: String?", src)

    def test_l10n_localizes_all_10_icon_names_and_section_title(self) -> None:
        src = (REPO_ROOT / "ios/CobhamMusic/Sources/L10n.swift").read_text(encoding="utf-8")
        self.assertIn("var appIconSectionTitle: String", src)
        self.assertIn("func appIconName(_ option: AppIconOption) -> String", src)
        for label in ["Cobham", "Crimson", "Ngọc trai", "Đồng ấm", "Ngọc lục", "Titan", "Hổ phách", "Đại dương", "Cực quang", "Hoàng hôn"]:
            self.assertIn(label, src, f"Missing localized icon label {label}")

    def test_home_and_about_render_cobham_brand_logo(self) -> None:
        home = (REPO_ROOT / "ios/CobhamMusic/Sources/HomeView.swift").read_text(encoding="utf-8")
        settings = (REPO_ROOT / "ios/CobhamMusic/Sources/SettingsView.swift").read_text(encoding="utf-8")
        self.assertIn("CobhamBrandLogo(", home)
        self.assertIn("player.activeLogoOccasionId", home)
        self.assertIn("CobhamBrandLogo(", settings)
        self.assertIn("player.activeLogoOccasionId", settings)

    def test_ios_workflow_mentions_10_alternate_app_icons(self) -> None:
        wf = (REPO_ROOT / ".github/workflows/build-ios.yml").read_text(encoding="utf-8")
        self.assertIn("10 alternate app icons", wf)
        self.assertIn("15 seasonal Home Screen icons", wf)
        self.assertNotIn("5 alternate app icons", wf)

    def test_ios_seasonal_home_screen_icons_wired_for_all_15_occasions(self) -> None:
        sync_swift = (REPO_ROOT / "ios/CobhamMusic/Sources/SpotifySyncView.swift").read_text(encoding="utf-8")
        player_swift = (REPO_ROOT / "ios/CobhamMusic/Sources/AudioPlayerManager.swift").read_text(encoding="utf-8")
        l10n_swift = (REPO_ROOT / "ios/CobhamMusic/Sources/L10n.swift").read_text(encoding="utf-8")
        self.assertIn("enum SeasonalHomeIcon:", sync_swift)
        for occ_id, ios_set, _ in SEASONAL_HOME_ICONS:
            with self.subTest(occasion=occ_id):
                self.assertIn(f'"{ios_set}"', sync_swift, f"Missing iOS seasonal icon {ios_set}")
        self.assertIn("selectedSeasonalHomeIcon", player_swift)
        self.assertIn("applyCurrentSeasonalHomeIcon", l10n_swift)


class TestAndroidLogoIntegration(unittest.TestCase):
    """Validates Android manifest aliases, adaptive preview decoupling, 15 overlays, and UI wiring."""

    def test_android_manifest_declares_all_10_activity_aliases_cleanly(self) -> None:
        manifest_path = REPO_ROOT / "android/app/src/main/AndroidManifest.xml"
        root = ET.parse(manifest_path).getroot()
        ns = "{http://schemas.android.com/apk/res/android}"
        app = root.find("application")
        self.assertIsNotNone(app)
        aliases = app.findall("activity-alias")
        self.assertEqual(len(aliases), 25, f"Expected 25 activity-alias entries (10 base + 15 seasonal), found {len(aliases)}")

        expected = {
            ".LauncherDefault": ("true", "@mipmap/ic_launcher"),
            ".LauncherCrimson": ("false", "@mipmap/ic_launcher_crimson"),
            ".LauncherPearl": ("false", "@mipmap/ic_launcher_pearl"),
            ".LauncherCopper": ("false", "@mipmap/ic_launcher_copper"),
            ".LauncherEmerald": ("false", "@mipmap/ic_launcher_emerald"),
            ".LauncherObsidian": ("false", "@mipmap/ic_launcher_obsidian"),
            ".LauncherGold": ("false", "@mipmap/ic_launcher_gold"),
            ".LauncherOcean": ("false", "@mipmap/ic_launcher_ocean"),
            ".LauncherAurora": ("false", "@mipmap/ic_launcher_aurora"),
            ".LauncherSunset": ("false", "@mipmap/ic_launcher_sunset"),
        }
        for occ_id, _, alias_suffix in SEASONAL_HOME_ICONS:
            expected[f".{alias_suffix}"] = ("false", f"@mipmap/ic_launcher_seasonal_{occ_id}")
        seen = {}
        for a in aliases:
            name = a.attrib.get(f"{ns}name")
            enabled = a.attrib.get(f"{ns}enabled")
            icon = a.attrib.get(f"{ns}icon")
            round_icon = a.attrib.get(f"{ns}roundIcon")
            self.assertEqual(icon, round_icon, f"Alias {name} icon != roundIcon")
            seen[name] = (enabled, icon)
        self.assertEqual(seen, expected)

    def test_app_icon_manager_uses_drawable_previews_never_adaptive_mipmaps(self) -> None:
        src = (REPO_ROOT / "android/app/src/main/java/com/cobham/music/core/AppIconManager.kt").read_text(encoding="utf-8")
        # Crucial: painterResource() crashes on AdaptiveIconDrawable XML in R.mipmap.*
        self.assertNotIn("R.mipmap.", src, "AppIconManager must use R.drawable.icon_preview_*, never R.mipmap.*")
        for slug in ["default", "crimson", "pearl", "copper", "emerald", "obsidian", "gold", "ocean", "aurora", "sunset"]:
            self.assertIn(f"R.drawable.icon_preview_{slug}", src, f"Missing R.drawable.icon_preview_{slug}")
        for alias in [
            "com.cobham.music.LauncherDefault",
            "com.cobham.music.LauncherCrimson",
            "com.cobham.music.LauncherPearl",
            "com.cobham.music.LauncherCopper",
            "com.cobham.music.LauncherEmerald",
            "com.cobham.music.LauncherObsidian",
            "com.cobham.music.LauncherGold",
            "com.cobham.music.LauncherOcean",
            "com.cobham.music.LauncherAurora",
            "com.cobham.music.LauncherSunset",
        ]:
            self.assertIn(alias, src, f"Missing alias {alias}")
        self.assertIn("enum class SeasonalHomeIcon(", src)
        for occ_id, _, alias_suffix in SEASONAL_HOME_ICONS:
            self.assertIn(f"com.cobham.music.{alias_suffix}", src, f"Missing seasonal alias {alias_suffix}")
            self.assertIn(f"R.drawable.icon_preview_seasonal_{occ_id}", src, f"Missing seasonal preview {occ_id}")

    def test_android_cobham_brand_logo_covers_all_15_occasions_unclipped(self) -> None:
        logo_kt = REPO_ROOT / "android/app/src/main/java/com/cobham/music/ui/CobhamBrandLogo.kt"
        self.assertTrue(logo_kt.is_file(), "Missing CobhamBrandLogo.kt")
        text = logo_kt.read_text(encoding="utf-8")
        self.assertIn("fun CobhamBrandLogo(", text)
        self.assertIn("clip = false", text)
        for occ in OCCASIONS_15:
            with self.subTest(occasion=occ):
                self.assertIn(f'"{occ}"', text, f"Occasion {occ} missing in CobhamBrandLogo.kt")

    def test_android_l10n_has_all_10_icon_keys_across_all_4_languages(self) -> None:
        src = (REPO_ROOT / "android/app/src/main/java/com/cobham/music/core/L10n.kt").read_text(encoding="utf-8")
        self.assertIn("fun appIconName(", src)
        for key in [
            "icon_cobham", "icon_crimson", "icon_pearl", "icon_copper", "icon_emerald",
            "icon_graphite", "icon_amber", "icon_ocean", "icon_aurora", "icon_sunset",
        ]:
            count = src.count(f'"{key}" to ')
            self.assertEqual(count, 4, f"Expected key {key} in all 4 locale maps, found {count}")

    def test_android_player_home_and_settings_wire_cobham_brand_logo(self) -> None:
        player = (REPO_ROOT / "android/app/src/main/java/com/cobham/music/player/PlayerController.kt").read_text(encoding="utf-8")
        home = (REPO_ROOT / "android/app/src/main/java/com/cobham/music/ui/HomeScreen.kt").read_text(encoding="utf-8")
        settings = (REPO_ROOT / "android/app/src/main/java/com/cobham/music/ui/SettingsScreen.kt").read_text(encoding="utf-8")
        self.assertIn("val appIconChoice: StateFlow<AppIconChoice>", player)
        self.assertIn("fun setAppIcon(choice: AppIconChoice)", player)
        self.assertIn("CobhamBrandLogo(", home)
        self.assertIn("CobhamBrandLogo(", settings)
        self.assertIn("L10n.appIconName(", settings)

    def test_android_icon_picker_tile_has_headroom_for_tall_seasonal_hats(self) -> None:
        settings = (REPO_ROOT / "android/app/src/main/java/com/cobham/music/ui/SettingsScreen.kt").read_text(encoding="utf-8")
        picker_idx = settings.index("private fun AppIconPickerSheet(")
        picker_body = settings[picker_idx:]
        # Birthday hat pom-pom extends ~13.63dp above a 58dp logo; tile must provide >= 18.dp top padding
        self.assertIn("top = 18.dp", picker_body)


if __name__ == "__main__":
    unittest.main()
