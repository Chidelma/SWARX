import StatsBridge

public enum LevelScale {
    private static let scale = LoadScale()

    public static func level(for fraction: Double) -> MeterLevel {
        scale.level(fraction: fraction)
    }
}
