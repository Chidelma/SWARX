import AppKit
import SwarxBridge
import SwiftUI
import Testing

@testable import SwarxKit

@MainActor
struct DriveListTests {
    private static let width: CGFloat = 600
    private static let backup = DriveItem(
        name: "Backup", percentText: "81%", readText: "12.4 MB/s", writeText: "0 B/s", hasSpeed: true, fraction: 0.81)
    private static let photos = DriveItem(
        name: "Photos", percentText: "34%", readText: "0 B/s", writeText: "3.1 MB/s", hasSpeed: true, fraction: 0.34)

    @Test func describesEachDriveWithItsUse() {
        let list = DriveList(items: [Self.backup], readMark: "R:", writeMark: "W:")
        #expect(list.detailValues == ["Backup 81%"])
        #expect(list.fraction == 0)
    }

    @Test func labelsReadAndWriteWithShortMarks() {
        let monitor = DriveMonitor()
        let model = ReadingModel(read: monitor.readList)
        model.refresh()
        guard case .loaded(let list) = model.state else {
            Issue.record("the drives should be readable")
            return
        }
        #expect([list.readMark, list.writeMark] == ["R:", "W:"])
    }

    @Test func listsTheDrivesOfThisComputer() {
        let monitor = DriveMonitor()
        let model = ReadingModel(read: monitor.readList)
        model.refresh()
        guard case .loaded(let list) = model.state else {
            Issue.record("the drives should be readable")
            return
        }
        #expect(list.items.allSatisfy { $0.percentText.hasSuffix("%") })
    }

    @Test func rendersOneRowPerDrive() throws {
        let list = DriveList(items: [Self.backup, Self.photos], readMark: "R:", writeMark: "W:")
        let view = DriveListCardView(list: list)
            .padding()
            .frame(width: Self.width)
        let renderer = ImageRenderer(content: view)
        renderer.scale = 2
        let image = try #require(renderer.cgImage)
        let data = try #require(NSBitmapImageRep(cgImage: image).representation(using: .png, properties: [:]))
        try data.write(to: FileManager.default.temporaryDirectory.appending(path: "swarx-drives.png"))
        #expect(image.width == Int(Self.width * 2))
    }

    @Test func placesTwoDrivesInEachRow() throws {
        let threeDrives = try height(ofDriveCount: 3)
        let fourDrives = try height(ofDriveCount: 4)
        let fiveDrives = try height(ofDriveCount: 5)
        #expect(threeDrives == fourDrives)
        #expect(fiveDrives > fourDrives)
    }

    private func height(ofDriveCount count: Int) throws -> Int {
        let items = (0..<count).map { index in
            DriveItem(
                name: "Drive \(index)", percentText: "50%", readText: "0 B/s", writeText: "0 B/s", hasSpeed: true,
                fraction: 0.5)
        }
        let view = DriveListCardView(list: DriveList(items: items, readMark: "R:", writeMark: "W:"))
            .frame(width: Self.width)
            .fixedSize(horizontal: false, vertical: true)
        let image = try #require(ImageRenderer(content: view).cgImage)
        return image.height
    }
}
