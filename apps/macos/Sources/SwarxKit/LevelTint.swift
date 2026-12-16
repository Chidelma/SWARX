import SwarxBridge
import SwiftUI

public enum LevelTint {
    public static func color(for level: MeterLevel) -> Color? {
        switch level {
        case .normal:
            return nil
        case .high:
            return .yellow
        case .critical:
            return .red
        }
    }
}
