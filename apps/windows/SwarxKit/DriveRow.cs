using Swarx.Bridge;

namespace Swarx.Kit;

public sealed record DriveRow(string Name, string PercentText, string ReadText, string WriteText, bool HasSpeed, double Fraction, MeterLevel Level)
{
    private const double PercentScale = 100;

    public string ReadMark { get; init; } = string.Empty;

    public string WriteMark { get; init; } = string.Empty;

    public double Percent => Fraction * PercentScale;

    public static DriveRow FromItem(DriveItem item, DriveList list) =>
        new(item.Name, item.PercentText, item.ReadText, item.WriteText, item.HasSpeed, item.Fraction, LevelScale.Of(item.Fraction)) { ReadMark = list.ReadMark, WriteMark = list.WriteMark };
}
