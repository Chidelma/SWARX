import SystemConfiguration

enum ComputerName {
    static func current(fallback: String) -> String {
        SCDynamicStoreCopyComputerName(nil, nil).map { $0 as String } ?? fallback
    }
}
