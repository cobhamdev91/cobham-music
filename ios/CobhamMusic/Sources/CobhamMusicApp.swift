import SwiftUI
import UIKit

@main
struct CobhamMusicApp: App {
    @StateObject private var player = AudioPlayerManager()

    init() {
        // On iOS 15, SwiftUI List/Form renders an opaque UITableView background unless cleared.
        if #available(iOS 16.0, *) {
            // iOS 16+ uses `.scrollContentBackground(.hidden)` via `compatHiddenScrollBackground()`.
        } else {
            UITableView.appearance().backgroundColor = .clear
        }
    }

    var body: some Scene {
        WindowGroup {
            ContentView()
                .environmentObject(player)
                .preferredColorScheme(player.resolvedColorScheme)
                .tint(player.accent)
        }
    }
}
