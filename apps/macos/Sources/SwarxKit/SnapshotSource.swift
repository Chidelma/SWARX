public struct SnapshotSource {
    public let title: String
    public let read: () throws -> any MeterReading

    public init(title: String, read: @escaping () throws -> any MeterReading) {
        self.title = title
        self.read = read
    }
}
