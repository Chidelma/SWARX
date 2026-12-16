public enum ReadingState<Value: MeterReading>: Equatable, Sendable {
    case waiting
    case loaded(Value)
    case failed(String)
}
