import SwiftUI

@main
struct CobhamMusicApp: App {
    @StateObject private var player = AudioPlayerManager()

    var body: some Scene {
        WindowGroup {
            ContentView()
                .environmentObject(player)
                .preferredColorScheme(.dark)
                .tint(Color(red: 1.0, green: 0.30, blue: 0.42))
        }
    }
}
