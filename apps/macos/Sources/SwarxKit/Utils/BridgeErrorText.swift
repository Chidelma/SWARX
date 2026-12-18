import Foundation
import SwarxBridge

public enum BridgeErrorText {
    public static func message(for error: any Error) -> String {
        switch error as? BridgeError {
        case .Probe(let message)?, .Update(let message)?: message
        case nil: otherMessage(for: error)
        }
    }

    private static func otherMessage(for error: any Error) -> String {
        switch error {
        case let failure as UpdateFailure: failure.localizedDescription
        case let failure as URLError: failure.localizedDescription
        default: String(describing: error)
        }
    }
}
