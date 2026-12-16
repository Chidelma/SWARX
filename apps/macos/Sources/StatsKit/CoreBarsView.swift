import SwiftUI

public struct CoreBarsView: View {
    private static var height: CGFloat { 22 }
    private static var spacing: CGFloat { 2 }
    private static var cornerRadius: CGFloat { 1 }
    private static var trackOpacity: Double { 0.15 }
    let fractions: [Double]

    public init(fractions: [Double]) {
        self.fractions = fractions
    }

    public var body: some View {
        HStack(alignment: .bottom, spacing: Self.spacing) {
            ForEach(Array(fractions.enumerated()), id: \.offset) { _, fraction in
                bar(fraction)
            }
        }
        .frame(height: Self.height)
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(StatsText.usePerCore)
        .accessibilityValue(fractions.map { "\(Int(($0 * 100).rounded()))%" }.joined(separator: ", "))
    }

    private func bar(_ fraction: Double) -> some View {
        GeometryReader { proxy in
            VStack(spacing: 0) {
                Spacer(minLength: 0)
                RoundedRectangle(cornerRadius: Self.cornerRadius)
                    .fill(Color.accentColor)
                    .frame(height: proxy.size.height * fraction)
            }
        }
        .background(Color.secondary.opacity(Self.trackOpacity))
    }
}
