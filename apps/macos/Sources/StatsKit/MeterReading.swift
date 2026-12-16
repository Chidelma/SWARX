import StatsBridge

public protocol MeterReading: Equatable, Sendable {
    var headlineText: String { get }
    var fraction: Double { get }
    var detailValues: [String] { get }
    var barFractions: [Double] { get }
    var level: MeterLevel { get }
}

extension MeterReading {
    public var barFractions: [Double] {
        []
    }

    public var level: MeterLevel {
        .normal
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

    public var level: MeterLevel {
        LevelScale.level(for: fraction)
    }
}

extension MemoryLoad: MeterReading {
    public var headlineText: String {
        percentText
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
        [interfaceText, activityText]
    }
}

extension DiskLoad: MeterReading {
    public var headlineText: String {
        percentText
    }

    public var detailValues: [String] {
        [freeText, activityText]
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

    public var level: MeterLevel {
        LevelScale.level(for: fraction)
    }
}

extension DeviceBatteryList: MeterReading {
    public var fraction: Double {
        0
    }

    public var detailValues: [String] {
        items.map { "\($0.name) \($0.percentText)" }
    }
}
