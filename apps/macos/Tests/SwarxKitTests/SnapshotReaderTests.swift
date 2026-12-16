import SwarxBridge
import Testing

@testable import SwarxKit

struct SnapshotReaderTests {
    private static let load = MemoryLoad(
        percentText: "40%", usedText: "4 GB", availableText: "12 GB", totalText: "16 GB",
        usageText: "4/16 GB", pressureText: "Normal", fraction: 0.4)

    @Test func turnsEachReadingIntoARow() {
        let reader = SnapshotReader(sources: [SnapshotSource(title: "Memory", read: { Self.load })])
        #expect(reader.read().rows == [SnapshotRow(title: "Memory", valueText: "40%", fraction: 0.4)])
    }

    @Test func leavesOutAReadingThatFails() {
        let reader = SnapshotReader(sources: [
            SnapshotSource(title: "Battery", read: { throw BridgeError.Probe(message: "no battery") }),
            SnapshotSource(title: "Memory", read: { Self.load }),
        ])
        #expect(reader.read().rows.map(\.title) == ["Memory"])
    }

    @Test func limitsTheNumberOfRows() {
        #expect(SystemSnapshot.preview.limited(to: 4).rows.count == 4)
    }
}
