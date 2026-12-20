#!/usr/bin/env python3
"""Automated verification tests for Mobile Multi-Account Switcher (iOS & Android)."""

from __future__ import annotations

import unittest
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent


class TestIosMultiAccount(unittest.TestCase):
    def test_saved_account_model_and_keychain_persistence(self) -> None:
        models = (REPO_ROOT / "ios/CobhamMusic/Sources/Models.swift").read_text(encoding="utf-8")
        keychain = (REPO_ROOT / "ios/CobhamMusic/Sources/KeychainStore.swift").read_text(encoding="utf-8")
        self.assertIn("struct SavedGoogleAccount:", models)
        self.assertIn("static func loadSavedAccounts()", keychain)
        self.assertIn("static func saveSavedAccounts(", keychain)
        self.assertIn("static func loadActiveAccountId()", keychain)
        self.assertIn("static func saveActiveAccountId(", keychain)

    def test_audio_player_manager_multi_account_api(self) -> None:
        src = (REPO_ROOT / "ios/CobhamMusic/Sources/AudioPlayerManager.swift").read_text(encoding="utf-8")
        self.assertIn("@Published var savedAccounts: [SavedGoogleAccount]", src)
        self.assertIn("@Published var activeAccountId: String?", src)
        self.assertIn("func switchAccount(id: String)", src)
        self.assertIn("func removeAccount(id: String)", src)
        self.assertIn("func applySignedInCookie(_ newCookie: String)", src)

    def test_google_signin_sheet_supports_ephemeral_fresh_session(self) -> None:
        src = (REPO_ROOT / "ios/CobhamMusic/Sources/GoogleSignInSheet.swift").read_text(encoding="utf-8")
        self.assertIn("var freshSession: Bool", src)
        self.assertIn(".nonPersistent()", src)

    def test_account_settings_page_and_home_refresh(self) -> None:
        settings = (REPO_ROOT / "ios/CobhamMusic/Sources/SettingsView.swift").read_text(encoding="utf-8")
        home = (REPO_ROOT / "ios/CobhamMusic/Sources/HomeView.swift").read_text(encoding="utf-8")
        self.assertIn("player.savedAccounts", settings)
        self.assertIn("player.switchAccount(id:", settings)
        self.assertIn("player.removeAccount(id:", settings)
        self.assertIn("GoogleSignInSheet(freshSession:", settings)
        self.assertIn(".onChange(of: player.cookie)", home)

    def test_ios_l10n_has_multi_account_strings(self) -> None:
        l10n = (REPO_ROOT / "ios/CobhamMusic/Sources/L10n.swift").read_text(encoding="utf-8")
        for sym in [
            "var switchAccountTitle: String",
            "var switchAccountDesc: String",
            "var addAccountLabel: String",
            "var switchAccountBtn: String",
            "var activeAccountBadge: String",
            "var removeAccountLabel: String",
            "var pasteCookiesBtn: String",
        ]:
            self.assertIn(sym, l10n, f"Missing iOS L10n property: {sym}")


class TestAndroidMultiAccount(unittest.TestCase):
    def test_saved_account_model_and_controller_api(self) -> None:
        models = (REPO_ROOT / "android/app/src/main/java/com/cobham/music/core/Models.kt").read_text(encoding="utf-8")
        player = (REPO_ROOT / "android/app/src/main/java/com/cobham/music/player/PlayerController.kt").read_text(encoding="utf-8")
        self.assertIn("data class SavedGoogleAccount(", models)
        self.assertIn("val savedAccounts: StateFlow<List<SavedGoogleAccount>>", player)
        self.assertIn("val activeAccountId: StateFlow<String?>", player)
        self.assertIn("fun switchAccount(id: String)", player)
        self.assertIn("fun removeAccount(id: String)", player)

    def test_google_signin_dialog_supports_fresh_session(self) -> None:
        comp = (REPO_ROOT / "android/app/src/main/java/com/cobham/music/ui/Components.kt").read_text(encoding="utf-8")
        self.assertIn("freshSession: Boolean = false", comp)
        self.assertIn("removeAllCookies", comp)

    def test_settings_screen_wires_account_switcher_add_and_cookie_paste(self) -> None:
        settings = (REPO_ROOT / "android/app/src/main/java/com/cobham/music/ui/SettingsScreen.kt").read_text(encoding="utf-8")
        self.assertIn("controller.savedAccounts.collectAsState()", settings)
        self.assertIn("controller.switchAccount(", settings)
        self.assertIn("controller.removeAccount(", settings)
        self.assertIn("onRequestAddAccount", settings)
        self.assertIn("paste_cookies", settings)

    def test_android_l10n_has_all_multi_account_keys_in_4_locales(self) -> None:
        l10n = (REPO_ROOT / "android/app/src/main/java/com/cobham/music/core/L10n.kt").read_text(encoding="utf-8")
        for key in [
            "switch_account",
            "switch_account_desc",
            "add_account",
            "switch_btn",
            "active_account",
            "remove_account",
            "account_switched",
            "paste_cookies",
            "paste_cookies_hint",
            "apply_cookie",
        ]:
            count = l10n.count(f'"{key}" to ')
            self.assertEqual(count, 4, f"Expected key {key} in all 4 locale maps, found {count}")


if __name__ == "__main__":
    unittest.main()
