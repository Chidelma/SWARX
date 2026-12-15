import StatsBridge

public enum BridgeErrorText {
    public static func message(for error: any Error) -> String {
        guard case .Probe(let message)? = error as? BridgeError else {
            return String(describing: error)
        }
        return message
    }
}
