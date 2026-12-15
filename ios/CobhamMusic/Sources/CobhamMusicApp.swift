import SwiftUI

@main
struct CobhamMusicApp: App {
    @StateObject private var player = AudioPlayerManager()

    var body: some Scene {
        WindowGroup {
            ContentView()
                .environmentObject(player)
                .preferredColorScheme(player.resolvedColorScheme)
                .tint(player.accent)
        }
    }
}
