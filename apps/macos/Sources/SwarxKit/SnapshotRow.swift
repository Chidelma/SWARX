public struct SnapshotRow: Equatable, Identifiable, Sendable {
    public let title: String
    public let valueText: String
    public let fraction: Double

    public init(title: String, valueText: String, fraction: Double) {
        self.title = title
        self.valueText = valueText
        self.fraction = fraction
    }

    public var id: String {
        title
    }
}
