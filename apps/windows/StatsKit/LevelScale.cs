using Stats.Bridge;

namespace Stats.Kit;

public static class LevelScale
{
    private static readonly LoadScale Scale = new();

    public static MeterLevel Of(double fraction) => Scale.Level(fraction);
}
