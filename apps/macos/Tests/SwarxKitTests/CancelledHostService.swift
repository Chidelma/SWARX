import SwarxBridge

final class CancelledHostService: HostServiceProtocol {
    func readOverview() throws -> HostOverview {
        throw CancellationError()
    }
}
