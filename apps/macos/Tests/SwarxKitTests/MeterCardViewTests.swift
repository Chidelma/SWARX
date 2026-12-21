import AppKit
import SwarxBridge
import SwiftUI
import Testing

@testable import SwarxKit

@MainActor
struct MeterCardViewTests {
    private static let width: CGFloat = 600
    private static let cpu = CpuLoad(
        percentText: "23%", userText: "15%", systemText: "8%", fraction: 0.23,
        coreFractions: [0.4, 0.1, 0.3, 0.05, 0.2, 0.6, 0.1, 0.0], coresText: "--")
    private static let memory = MemoryLoad(
        percentText: "61%", usedText: "14.6 GB", availableText: "9.4 GB", totalText: "24 GB",
        pressureText: "Normal", fraction: 0.61)

    private static let readingCount = 40

    private static func cpu(at index: Int) -> CpuLoad {
        let fraction = 0.3 + 0.25 * sin(Double(index) / 4)
        return CpuLoad(
            percentText: cpu.percentText, userText: cpu.userText, systemText: cpu.systemText, fraction: fraction,
            coreFractions: cpu.coreFractions, coresText: cpu.coresText)
    }

    @Test func rendersTwoCardsSideBySide() throws {
        let readings = ReadingCounter()
        let cpuModel = ReadingModel { Self.cpu(at: readings.next()) }
        let memoryModel = ReadingModel { Self.memory }
        for _ in 0..<Self.readingCount {
            cpuModel.refresh()
            memoryModel.refresh()
        }
        let view = Grid(horizontalSpacing: 12) {
            GridRow {
                MeterCardView(
                    title: "CPU", icon: MeterIconImage.view(MeterIcon.cpu, description: "CPU"),
                    detailNames: ["User", "System"], model: cpuModel)
                MeterCardView(
                    title: "Memory", icon: MeterIconImage.view(MeterIcon.memory, description: "Memory"),
                    detailNames: ["Used", "Pressure"], model: memoryModel)
            }
        }
        .padding()
        .frame(width: Self.width)
        let renderer = ImageRenderer(content: view)
        renderer.scale = 2
        let image = try #require(renderer.cgImage)
        let data = try #require(NSBitmapImageRep(cgImage: image).representation(using: .png, properties: [:]))
        try data.write(to: FileManager.default.temporaryDirectory.appending(path: "swarx-cards.png"))
        #expect(image.width == Int(Self.width * 2))
    }

    @Test func aWideCardIsShorterThanANormalCard() throws {
        let model = ReadingModel { Self.memory }
        model.refresh()
        let normal = try height(of: model, isWide: false)
        let wide = try height(of: model, isWide: true)
        #expect(wide < normal)
    }

    private func height(of model: ReadingModel<MemoryLoad>, isWide: Bool) throws -> Int {
        let view = MeterCardView(
            title: "Disk", icon: MeterIconImage.view(MeterIcon.disk, description: "Disk"),
            detailNames: ["Used", "Pressure"], model: model, isWide: isWide
        )
        .frame(width: Self.width)
        .fixedSize(horizontal: false, vertical: true)
        let image = try #require(ImageRenderer(content: view).cgImage)
        return image.height
    }
}
