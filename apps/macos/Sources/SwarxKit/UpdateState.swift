import SwarxBridge

public enum UpdateState: Equatable {
    case idle
    case checking
    case current(String)
    case available(AvailableUpdate)
    case downloading(AvailableUpdate)
    case installerOpened(String)
    case failed(String)

    public var offer: AvailableUpdate? {
        guard case .available(let offer) = self else {
            return nil
        }
        return offer
    }

    public var isBusy: Bool {
        switch self {
        case .checking, .downloading: true
        default: false
        }
    }

    public var text: String {
        switch self {
        case .idle: ""
        case .checking: SwarxText.updateChecking
        case .current(let version): SwarxText.updateCurrent(version)
        case .available(let offer): SwarxText.updateAvailable(offer.latestText)
        case .downloading: SwarxText.updateDownloading
        case .installerOpened: SwarxText.updateInstallerOpened
        case .failed(let message): message
        }
    }
}
