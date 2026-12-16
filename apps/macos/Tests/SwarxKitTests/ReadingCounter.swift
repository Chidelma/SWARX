@MainActor
final class ReadingCounter {
    private var count = 0

    func next() -> Int {
        count += 1
        return count
    }
}
