import SwarxBridge

public enum OverviewState: Equatable {
    case loaded(HostOverview)
    case failed(String)
}
