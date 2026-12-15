import Observation

@MainActor
@Observable
public final class ReadingModel<Value: MeterReading> {
    public private(set) var state: ReadingState<Value> = .waiting
    @ObservationIgnored private let read: () throws -> Value

    public init(read: @escaping () throws -> Value) {
        self.read = read
    }

    public var menuBarText: String {
        Self.menuBarText(for: state)
    }

    public func refresh() {
        state = readState()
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
