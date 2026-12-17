using Swarx.Bridge;

namespace Swarx.Kit;

public sealed record DriveRow(string Name, string PercentText, string ReadText, string WriteText, double Fraction, MeterLevel Level)
{
    private const double PercentScale = 100;

    public double Percent => Fraction * PercentScale;

    public static DriveRow FromItem(DriveItem item) =>
        new(item.Name, item.PercentText, item.ReadText, item.WriteText, item.Fraction, LevelScale.Of(item.Fraction));
}
