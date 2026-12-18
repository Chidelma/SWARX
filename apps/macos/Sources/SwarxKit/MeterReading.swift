import SwarxBridge

public protocol MeterReading: Equatable, Sendable {
    var headlineText: String { get }
    var barText: String { get }
    var fraction: Double { get }
    var detailValues: [String] { get }
    var barFractions: [Double] { get }
    var level: MeterLevel { get }
    var historyFraction: Double { get }
    var secondHistoryFraction: Double? { get }
    var forecast: ChargeForecast? { get }
    var rateMarks: [String] { get }
}

extension MeterReading {
    public var barText: String {
        headlineText
    }

    public var rateMarks: [String] {
        ["\u{2193}", "\u{2191}"]
    }

    public var barFractions: [Double] {
        []
    }

    public var level: MeterLevel {
        .normal
    }

    public var historyFraction: Double {
        fraction
    }

    public var secondHistoryFraction: Double? {
        nil
    }

    public var forecast: ChargeForecast? {
        nil
    }
}

extension CpuLoad: MeterReading {
    public var headlineText: String {
        percentText
    }

    public var detailValues: [String] {
        [userText, systemText]
    }

    public var barFractions: [Double] {
        coreFractions
    }

    public var barText: String {
        "\(percentText) \(coresText)"
    }

    public var level: MeterLevel {
        LevelScale.level(for: fraction)
    }
}

extension MemoryLoad: MeterReading {
    public var headlineText: String {
        percentText
    }

    public var barText: String {
        "\(percentText) \(usedText)"
    }

    public var detailValues: [String] {
        [usedText, pressureText]
    }

    public var level: MeterLevel {
        LevelScale.level(for: fraction)
    }
}

extension NetworkLoad: MeterReading {
    public var detailValues: [String] {
        [downloadText, uploadText, interfaceText]
    }

    public var historyFraction: Double {
        downloadFraction
    }

    public var secondHistoryFraction: Double? {
        uploadFraction
    }
}

extension DiskLoad: MeterReading {
    public var headlineText: String {
        percentText
    }

    public var barText: String {
        "\(percentText) \(ratesText)"
    }

    public var rateMarks: [String] {
        [readMark, writeMark]
    }

    public var detailValues: [String] {
        [readText, writeText, freeText]
    }

    public var historyFraction: Double {
        readFraction
    }

    public var secondHistoryFraction: Double? {
        writeFraction
    }

    public var level: MeterLevel {
        LevelScale.level(for: fraction)
    }
}

extension BatteryLoad: MeterReading {
    public var headlineText: String {
        percentText
    }

    public var detailValues: [String] {
        [stateText, timeText]
    }
}

extension GpuLoad: MeterReading {
    public var headlineText: String {
        percentText
    }

    public var detailValues: [String] {
        [memoryText, peakText]
    }

    public var barText: String {
        "\(percentText) \(inUseText)"
    }

    public var level: MeterLevel {
        LevelScale.level(for: fraction)
    }
}

extension DriveList: MeterReading {
    public var headlineText: String {
        ""
    }

    public var fraction: Double {
        0
    }

    public var detailValues: [String] {
        items.map { "\($0.name) \($0.percentText)" }
    }
}
