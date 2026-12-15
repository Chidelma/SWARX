import StatsBridge

public protocol MeterReading: Equatable, Sendable {
    var headlineText: String { get }
    var fraction: Double { get }
    var detailValues: [String] { get }
    var barFractions: [Double] { get }
}

extension MeterReading {
    public var barFractions: [Double] {
        []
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
}

extension MemoryLoad: MeterReading {
    public var headlineText: String {
        percentText
    }

    public var detailValues: [String] {
        [usedText, pressureText]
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
}

extension DeviceBatteryList: MeterReading {
    public var fraction: Double {
        0
    }

    public var detailValues: [String] {
        items.map { "\($0.name) \($0.percentText)" }
    }
}
