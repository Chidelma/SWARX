import SwiftUI

struct CardBackground: ViewModifier {
    private static var padding: CGFloat { 12 }
    private static var cornerRadius: CGFloat { 10 }

    func body(content: Content) -> some View {
        content
            .padding(Self.padding)
            .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
            .background(.quinary, in: RoundedRectangle(cornerRadius: Self.cornerRadius))
    }
}

extension View {
    public func cardBackground() -> some View {
        modifier(CardBackground())
    }
}
