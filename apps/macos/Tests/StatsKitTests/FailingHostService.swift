import StatsBridge

final class FailingHostService: HostServiceProtocol {
    private let message: String

    init(message: String) {
        self.message = message
    }

    func readOverview() throws -> HostOverview {
        throw BridgeError.Probe(message: message)
    }
}
