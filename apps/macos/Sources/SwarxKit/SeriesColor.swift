import SwiftUI

public enum SeriesColor {
    public static let first = Color.blue
    public static let second = Color.purple
    static let rows = [first, second]

    static func row(_ index: Int) -> Color? {
        rows.indices.contains(index) ? rows[index] : nil
    }
}
