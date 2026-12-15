import SwiftUI

/// Root mobile shell using a deterministic `VStack` so MiniPlayerBar and Bottom TabBar
/// never overlap content or each other on any iPhone/iPad (portrait or landscape).
struct ContentView: View {
    @EnvironmentObject private var player: AudioPlayerManager

    enum AppTab: Hashable { case home, search, explore, library, settings }
    @State private var selectedTab: AppTab = .home
    @State private var showNowPlaying = false

    var body: some View {
        let l10n = player.l10n
        let _ = player.themeRevision
        ZStack {
            VStack(spacing: 0) {
                // Main tab viewport (preserves scroll/nav state per tab cleanly)
                ZStack {
                    HomeView(mode: .home)
                        .opacity(selectedTab == .home ? 1 : 0)
                        .allowsHitTesting(selectedTab == .home)
                    SearchView()
                        .opacity(selectedTab == .search ? 1 : 0)
                        .allowsHitTesting(selectedTab == .search)
                    HomeView(mode: .explore)
                        .opacity(selectedTab == .explore ? 1 : 0)
                        .allowsHitTesting(selectedTab == .explore)
                    LibraryView(isSelected: selectedTab == .library)
                        .opacity(selectedTab == .library ? 1 : 0)
                        .allowsHitTesting(selectedTab == .library)
                    SettingsView()
                        .opacity(selectedTab == .settings ? 1 : 0)
                        .allowsHitTesting(selectedTab == .settings)
                }
                .frame(maxWidth: .infinity, maxHeight: .infinity)

                // Docked Mini Player above the tab bar — zero overlap guaranteed
                if let cur = player.current {
                    MiniPlayerBar(item: cur) {
                        showNowPlaying = true
                    }
                    .transition(.move(edge: .bottom).combined(with: .opacity))
                }

                // Custom translucent bottom tab bar honoring device bottom safe area
                MobileTabBar(selected: $selectedTab, downloadsCount: player.downloads.count, accent: player.accent, l10n: l10n)
            }

            SeasonalAtmosphereOverlay(
                occasion: player.activeOccasion,
                intensity: player.effectIntensity
            )
        }
        .background(AppTheme.obsidian.ignoresSafeArea())
        .sheet(isPresented: $showNowPlaying) {
            NowPlayingSheet()
                .environmentObject(player)
                .preferredColorScheme(player.resolvedColorScheme)
                .tint(player.accent)
        }
    }
}

private struct MobileTabBar: View {
    @Binding var selected: ContentView.AppTab
    let downloadsCount: Int
    let accent: Color
    let l10n: L10n

    var body: some View {
        VStack(spacing: 0) {
            Rectangle()
                .fill(AppTheme.subtleBorder)
                .frame(height: 0.5)

            HStack(spacing: 0) {
                tabButton(.home, icon: "house.fill", title: l10n.tabHome)
                tabButton(.search, icon: "magnifyingglass", title: l10n.tabSearch)
                tabButton(.explore, icon: "safari.fill", title: l10n.tabExplore)
                tabButton(
                    .library,
                    icon: "books.vertical.fill",
                    title: l10n.tabLibrary,
                    badge: downloadsCount > 0 ? downloadsCount : nil
                )
                tabButton(.settings, icon: "gearshape.fill", title: l10n.tabSettings)
            }
            .padding(.top, 8)
            .padding(.bottom, 6)
        }
        .background(AppTheme.obsidian.opacity(0.96).ignoresSafeArea(edges: .bottom))
    }

    private func tabButton(
        _ tab: ContentView.AppTab,
        icon: String,
        title: String,
        badge: Int? = nil
    ) -> some View {
        let active = selected == tab
        return Button {
            selected = tab
        } label: {
            VStack(spacing: 4) {
                ZStack(alignment: .topTrailing) {
                    Image(systemName: icon)
                        .font(.system(size: 18, weight: .semibold))
                        .frame(width: 26, height: 22)
                    if let badge {
                        Text("\(min(badge, 99))")
                            .font(.system(size: 9, weight: .bold))
                            .foregroundStyle(.white)
                            .padding(.horizontal, 4)
                            .padding(.vertical, 1)
                            .background(accent, in: Capsule())
                            .offset(x: 9, y: -4)
                    }
                }
                Text(title)
                    .font(.system(size: 10, weight: active ? .semibold : .medium))
                    .lineLimit(1)
                    .minimumScaleFactor(0.75)
            }
            .foregroundStyle(active ? accent : AppTheme.textSecondary)
            .frame(maxWidth: .infinity)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
    }
}
