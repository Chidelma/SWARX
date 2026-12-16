import StatsBridge

extension MeterChoice {
    public static var all: [MeterChoice] {
        [.cpu, .gpu, .memory, .network, .disk, .battery]
    }

    public var title: String {
        switch self {
        case .cpu:
            StatsText.cpu
        case .gpu:
            StatsText.gpu
        case .memory:
            StatsText.memory
        case .network:
            StatsText.network
        case .disk:
            StatsText.disk
        case .battery:
            StatsText.battery
        }
    }
}
