import Observation
import StatsBridge

@MainActor
@Observable
public final class ReadingModel<Value: MeterReading> {
    public private(set) var state: ReadingState<Value> = .waiting
    public private(set) var graphPoints: [GraphCoordinate] = []
    public private(set) var jumped = false
    @ObservationIgnored private let read: () throws -> Value
    @ObservationIgnored private let history = HistoryRecorder()
    @ObservationIgnored private let jumps = JumpWatcher()

    public init(read: @escaping () throws -> Value) {
        self.read = read
    }

    public var menuBarText: String {
        Self.menuBarText(for: state)
    }

    public func refresh() {
        state = readState()
        recordHistory()
    }

    private func recordHistory() {
        jumped = false
        guard case .loaded(let value) = state else {
            return
        }
        history.push(fraction: value.fraction)
        graphPoints = history.areaPoints(width: 1, height: 1)
        jumped = jumps.observe(fraction: value.fraction)
    }

    private func readState() -> ReadingState<Value> {
        do {
            return .loaded(try read())
        } catch {
            return .failed(BridgeErrorText.message(for: error))
        }
    }

    private static func menuBarText(for state: ReadingState<Value>) -> String {
        switch state {
        case .loaded(let value):
            return value.headlineText
        case .waiting, .failed:
            return "--"
        }
    }
}
