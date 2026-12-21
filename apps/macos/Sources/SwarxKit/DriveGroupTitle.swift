import SwarxBridge

public enum DriveGroupTitle {
    public static func text(for kind: DriveKind) -> String {
        switch kind {
        case .internal:
            SwarxText.internalDrives
        case .external:
            SwarxText.externalDrives
        case .network:
            SwarxText.network
        }
    }
}
