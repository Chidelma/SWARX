import Foundation
import SwarxKit

struct FakeUpdateNetwork: UpdateNetwork {
    static let download = "https://github.com/Chidelma/SWARX/releases/download/v26.12.04.01/"
    static let abcHash = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    static let packageName = "Swarx-v26.12.04.01-macos-universal.pkg"

    let packageText: String
    let fails: Bool

    init(packageText: String = "abc", fails: Bool = false) {
        self.packageText = packageText
        self.fails = fails
    }

    func text(from url: URL) async throws -> String {
        try requireWorking()
        return url.host() == "api.github.com" ? Self.answer : Self.checksums
    }

    func file(from url: URL) async throws -> URL {
        try requireWorking()
        let file = FileManager.default.temporaryDirectory.appending(path: "swarx-fake-\(UUID().uuidString)")
        try packageText.write(to: file, atomically: true, encoding: .utf8)
        return file
    }

    private func requireWorking() throws {
        if fails {
            throw UpdateFailure.badStatus(503)
        }
    }

    private static var checksums: String {
        "\(abcHash)  \(packageName)\n"
    }

    private static var answer: String {
        """
        {"tag_name": "v26.12.04.01", "html_url": "https://github.com/Chidelma/SWARX/releases/tag/v26.12.04.01",
         "assets": [
           {"name": "\(packageName)", "browser_download_url": "\(download)\(packageName)"},
           {"name": "SHA256SUMS.txt", "browser_download_url": "\(download)SHA256SUMS.txt"}
         ]}
        """
    }
}
