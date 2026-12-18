import Foundation

public enum UpdateFailure: LocalizedError, Equatable {
    case badStatus(Int)
    case badAddress(String)
    case checksumMismatch

    public var errorDescription: String? {
        switch self {
        case .badStatus(let status): SwarxText.updateBadStatus(String(status))
        case .badAddress(let address): SwarxText.updateBadAddress(address)
        case .checksumMismatch: SwarxText.updateChecksumMismatch
        }
    }
}
