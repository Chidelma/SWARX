using System.Collections.Generic;

namespace Swarx.Kit;

public static class MeterIcon
{
    public const double GridSize = 24;
    public const double StrokeWidth = 1.7;

    public static readonly IReadOnlyList<IconShape> Cpu =
    [
        IconShape.Box(6, 6, 18, 18, 2.5),
        IconShape.Box(9.5, 9.5, 14.5, 14.5, 1),
        IconShape.Line(9, 2.5, 9, 6),
        IconShape.Line(12, 2.5, 12, 6),
        IconShape.Line(15, 2.5, 15, 6),
        IconShape.Line(9, 18, 9, 21.5),
        IconShape.Line(12, 18, 12, 21.5),
        IconShape.Line(15, 18, 15, 21.5),
        IconShape.Line(2.5, 9, 6, 9),
        IconShape.Line(2.5, 12, 6, 12),
        IconShape.Line(2.5, 15, 6, 15),
        IconShape.Line(18, 9, 21.5, 9),
        IconShape.Line(18, 12, 21.5, 12),
        IconShape.Line(18, 15, 21.5, 15),
    ];

    public static readonly IReadOnlyList<IconShape> Gpu =
    [
        IconShape.Box(2.5, 4, 21.5, 16.5, 2.5),
        IconShape.Line(12, 16.5, 12, 20),
        IconShape.Line(8, 20, 16, 20),
    ];

    public static readonly IReadOnlyList<IconShape> Memory =
    [
        IconShape.Box(2.5, 6.5, 21.5, 15.5, 2),
        IconShape.Box(6, 9.5, 10.5, 12.5, 0.8),
        IconShape.Box(13.5, 9.5, 18, 12.5, 0.8),
        IconShape.Line(6, 15.5, 6, 18.5),
        IconShape.Line(10, 15.5, 10, 18.5),
        IconShape.Line(14, 15.5, 14, 18.5),
        IconShape.Line(18, 15.5, 18, 18.5),
    ];

    public static readonly IReadOnlyList<IconShape> Network =
    [
        IconShape.Circle(3, 3, 21, 21),
        IconShape.Circle(8, 3, 16, 21),
        IconShape.Line(3, 12, 21, 12),
    ];

    public static readonly IReadOnlyList<IconShape> Disk =
    [
        IconShape.Box(2.5, 7, 21.5, 17, 3),
        IconShape.Line(6.5, 12, 11.5, 12),
        IconShape.Dot(15.8, 10.8, 18.2, 13.2),
    ];

    public static readonly IReadOnlyList<IconShape> None = [];
}
