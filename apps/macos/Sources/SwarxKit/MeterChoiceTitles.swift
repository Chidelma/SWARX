import SwarxBridge

extension MeterChoice {
    public static var all: [MeterChoice] {
        [.cpu, .gpu, .memory, .network, .disk, .battery]
    }

    public var title: String {
        switch self {
        case .cpu:
            SwarxText.cpu
        case .gpu:
            SwarxText.gpu
        case .memory:
            SwarxText.memory
        case .network:
            SwarxText.network
        case .disk:
            SwarxText.disk
        case .battery:
            SwarxText.battery
        }
    }
}
