import Foundation
import SwiftUI

struct AltStoreSourceDoc: Decodable {
    let apps: [AltStoreApp]
}

struct AltStoreApp: Decodable {
    let bundleIdentifier: String
    let versions: [AltStoreVersion]
}

struct AltStoreVersion: Decodable {
    let version: String
    let buildVersion: String?
    let date: String?
    let localizedDescription: String?
    let downloadURL: String
    let size: Int64?
}

/// Checks `altstore-source.json` on GitHub for newer CI builds and deep-links into SideStore.
@MainActor
final class UpdateChecker: ObservableObject {
    static let sourceURLString =
        "https://raw.githubusercontent.com/cobhamdev91/cobham-music/ios-15/docs/ios/altstore-source-ios15.json"

    static var sideStoreAddSourceURL: URL? {
        let encoded = sourceURLString.addingPercentEncoding(withAllowedCharacters: .urlQueryAllowed) ?? sourceURLString
        return URL(string: "sidestore://source?url=\(encoded)")
    }

    @Published var checking = false
    @Published var latest: AltStoreVersion?
    @Published var hasUpdate = false
    @Published var errorMessage: String?

    var currentVersion: String {
        Bundle.main.infoDictionary?["CFBundleShortVersionString"] as? String ?? "0.1.0"
    }

    var currentBuild: Int {
        Int(Bundle.main.infoDictionary?["CFBundleVersion"] as? String ?? "1") ?? 1
    }

    func check() async {
        guard !checking, let url = URL(string: Self.sourceURLString) else { return }
        checking = true
        errorMessage = nil
        defer { checking = false }

        do {
            var req = URLRequest(url: url, cachePolicy: .reloadIgnoringLocalCacheData, timeoutInterval: 12)
            req.setValue("CobhamMusic-iOS/\(currentVersion)", forHTTPHeaderField: "User-Agent")
            let (data, resp) = try await URLSession.shared.data(for: req)
            if let http = resp as? HTTPURLResponse, !(200...299).contains(http.statusCode) {
                throw NSError(domain: "UpdateChecker", code: http.statusCode, userInfo: [
                    NSLocalizedDescriptionKey: "HTTP \(http.statusCode)"
                ])
            }
            let doc = try JSONDecoder().decode(AltStoreSourceDoc.self, from: data)
            guard let app = doc.apps.first(where: { $0.bundleIdentifier == "com.cobham.music" }) ?? doc.apps.first,
                  let newest = app.versions.first else {
                return
            }
            latest = newest
            let remoteBuild = Int(newest.buildVersion ?? "0") ?? 0
            let versionChanged = newest.version != currentVersion
            hasUpdate = versionChanged || remoteBuild > currentBuild
        } catch {
            errorMessage = error.localizedDescription
        }
    }
}
