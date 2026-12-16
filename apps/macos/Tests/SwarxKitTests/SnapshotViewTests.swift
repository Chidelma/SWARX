import AppKit
import SwiftUI
import Testing

@testable import SwarxKit

@MainActor
struct SnapshotViewTests {
    private static let size = CGSize(width: 300, height: 120)

    @Test func rendersTheMediumLayout() throws {
        let view = SnapshotView(snapshot: .preview, columns: 2)
            .frame(width: Self.size.width, height: Self.size.height)
            .padding()
        let renderer = ImageRenderer(content: view)
        renderer.scale = 2
        let image = try #require(renderer.cgImage)
        let data = try #require(NSBitmapImageRep(cgImage: image).representation(using: .png, properties: [:]))
        try data.write(to: FileManager.default.temporaryDirectory.appending(path: "swarx-widget-medium.png"))
        #expect(image.width > Int(Self.size.width))
    }
}
