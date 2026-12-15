import StatsBridge

public enum CpuState: Equatable, Sendable {
    case waiting
    case loaded(CpuLoad)
    case failed(String)
}
