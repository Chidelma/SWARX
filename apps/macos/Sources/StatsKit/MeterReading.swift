import StatsBridge

public protocol MeterReading: Equatable, Sendable {
    var percentText: String { get }
    var fraction: Double { get }
    var detailValues: [String] { get }
}

extension CpuLoad: MeterReading {
    public var detailValues: [String] {
        [userText, systemText]
    }
}

extension MemoryLoad: MeterReading {
    public var detailValues: [String] {
        [usedText, availableText]
    }
}
