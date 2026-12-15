import StatsBridge

extension MeterChoice {
    public static var all: [MeterChoice] {
        [.cpu, .gpu, .memory, .network, .disk, .battery]
    }

    public var title: String {
        switch self {
        case .cpu:
            "CPU"
        case .gpu:
            "GPU"
        case .memory:
            "Memory"
        case .network:
            "Network"
        case .disk:
            "Disk"
        case .battery:
            "Battery"
        }
    }
}
