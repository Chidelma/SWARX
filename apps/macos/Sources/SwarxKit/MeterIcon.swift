import CoreGraphics

public enum MeterIcon {
    public static let gridSize: CGFloat = 24
    public static let strokeWidth: CGFloat = 1.7

    public static let cpu: [IconShape] = [
        .box(6, 6, 18, 18, radius: 2.5),
        .box(9.5, 9.5, 14.5, 14.5, radius: 1),
        .line(9, 2.5, 9, 6),
        .line(12, 2.5, 12, 6),
        .line(15, 2.5, 15, 6),
        .line(9, 18, 9, 21.5),
        .line(12, 18, 12, 21.5),
        .line(15, 18, 15, 21.5),
        .line(2.5, 9, 6, 9),
        .line(2.5, 12, 6, 12),
        .line(2.5, 15, 6, 15),
        .line(18, 9, 21.5, 9),
        .line(18, 12, 21.5, 12),
        .line(18, 15, 21.5, 15),
    ]

    public static let gpu: [IconShape] = [
        .box(2.5, 4, 21.5, 16.5, radius: 2.5),
        .line(12, 16.5, 12, 20),
        .line(8, 20, 16, 20),
    ]

    public static let memory: [IconShape] = [
        .box(2.5, 6.5, 21.5, 15.5, radius: 2),
        .box(6, 9.5, 10.5, 12.5, radius: 0.8),
        .box(13.5, 9.5, 18, 12.5, radius: 0.8),
        .line(6, 15.5, 6, 18.5),
        .line(10, 15.5, 10, 18.5),
        .line(14, 15.5, 14, 18.5),
        .line(18, 15.5, 18, 18.5),
    ]

    public static let network: [IconShape] = [
        .circle(3, 3, 21, 21),
        .circle(8, 3, 16, 21),
        .line(3, 12, 21, 12),
    ]

    public static let disk: [IconShape] = [
        .box(2.5, 7, 21.5, 17, radius: 3),
        .line(6.5, 12, 11.5, 12),
        .dot(15.8, 10.8, 18.2, 13.2),
    ]
}
