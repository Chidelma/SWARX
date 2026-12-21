import Foundation
import SwarxKit
import Testing

@MainActor
struct UpdateModelTests {
    private static func folder() -> URL {
        FileManager.default.temporaryDirectory.appending(path: "swarx-updates-\(UUID().uuidString)")
    }

    private static func model(
        _ network: FakeUpdateNetwork, version: String = "26.12.3.7", folder: URL = folder(),
        opened: @escaping @MainActor (URL) -> Void = { _ in }
    ) -> UpdateModel {
        UpdateModel(network: network, currentVersion: version, folder: folder, openFile: opened)
    }

    @Test func offersANewerVersion() async {
        let model = Self.model(FakeUpdateNetwork())
        await model.check()
        #expect(model.state.offer?.latestText == "26.12.04.01")
        #expect(model.state.text == "Version 26.12.04.01 is ready to install.")
    }

    @Test func saysTheAppIsUpToDate() async {
        let model = Self.model(FakeUpdateNetwork(), version: "26.12.401")
        await model.check()
        #expect(model.state == .current("26.12.04.01"))
        #expect(model.state.offer == nil)
    }

    @Test func opensAPackageThatMatchesItsChecksum() async {
        let folder = Self.folder()
        var opened: URL?
        let model = Self.model(FakeUpdateNetwork(), folder: folder, opened: { opened = $0 })
        await model.check()
        await model.install()
        #expect(model.state == .installerOpened("26.12.04.01"))
        #expect(opened == folder.appending(path: FakeUpdateNetwork.packageName))
        try? FileManager.default.removeItem(at: folder)
    }

    @Test func refusesAPackageThatDiffers() async {
        let folder = Self.folder()
        var opened: URL?
        let model = Self.model(FakeUpdateNetwork(packageText: "abcd"), folder: folder, opened: { opened = $0 })
        await model.check()
        await model.install()
        #expect(model.state == .failed("The download does not match its checksum. Swarx deleted it."))
        #expect(opened == nil)
        let package = folder.appending(path: FakeUpdateNetwork.packageName)
        #expect(!FileManager.default.fileExists(atPath: package.path(percentEncoded: false)))
    }

    @Test func explainsAFailedCheck() async {
        let model = Self.model(FakeUpdateNetwork(fails: true))
        await model.check()
        #expect(model.state == .failed("GitHub answered with status 503."))
        #expect(!model.state.isBusy)
    }

    @Test func doesNothingWithoutAnOffer() async {
        let model = Self.model(FakeUpdateNetwork())
        await model.install()
        #expect(model.state == .idle)
    }
}
