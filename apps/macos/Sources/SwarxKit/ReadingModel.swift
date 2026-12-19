import Observation
import SwarxBridge

@MainActor
@Observable
public final class ReadingModel<Value: MeterReading> {
    public private(set) var state: ReadingState<Value> = .waiting
    public private(set) var graphPoints: [GraphCoordinate] = []
    public private(set) var secondGraphPoints: [GraphCoordinate] = []
    public private(set) var jumped = false
    @ObservationIgnored private let read: () throws -> Value
    @ObservationIgnored private let history = HistoryRecorder()
    @ObservationIgnored private let secondHistory = HistoryRecorder()
    @ObservationIgnored private let jumps = JumpWatcher()

    public init(read: @escaping () throws -> Value) {
        self.read = read
    }

    public var menuBarText: String {
        Self.menuBarText(for: state)
    }

    public var statusBarText: String {
        Self.statusBarText(for: state)
    }

    public var level: MeterLevel {
        Self.level(for: state)
    }

    public var rateMarks: [String] {
        guard case .loaded(let value) = state else { return [] }
        return value.rateMarks
    }

    public func refresh() {
        state = readState()
        recordHistory()
        recordSecondHistory()
    }

    private func recordHistory() {
        jumped = false
        guard case .loaded(let value) = state else {
            return
        }
        history.push(fraction: value.historyFraction)
        graphPoints = history.areaPoints(width: 1, height: 1)
        jumped = jumps.observe(fraction: value.fraction)
    }

    private func recordSecondHistory() {
        guard case .loaded(let value) = state, let fraction = value.secondHistoryFraction else {
            return
        }
        secondHistory.push(fraction: fraction)
        secondGraphPoints = secondHistory.areaPoints(width: 1, height: 1)
    }

    private func readState() -> ReadingState<Value> {
        do {
            return .loaded(try read())
        } catch {
            return .failed(BridgeErrorText.message(for: error))
        }
    }

    private static func level(for state: ReadingState<Value>) -> MeterLevel {
        switch state {
        case .loaded(let value):
            return value.level
        case .waiting, .failed:
            return .normal
        }
    }

    private static func statusBarText(for state: ReadingState<Value>) -> String {
        switch state {
        case .loaded(let value):
            return value.barText
        case .waiting, .failed:
            return "--"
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
