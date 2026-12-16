using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Media;
using Stats.Bridge;

namespace Stats;

public static class LevelBrushes
{
    private const string TextName = "TextFillColorPrimaryBrush";
    private const string GraphName = "AccentFillColorDefaultBrush";
    private const string HighName = "SystemFillColorCautionBrush";
    private const string CriticalName = "SystemFillColorCriticalBrush";

    public static Brush Text(MeterLevel level) => Find(NameFor(level, TextName));

    public static Brush Graph(MeterLevel level) => Find(NameFor(level, GraphName));

    private static Brush Find(string name) => (Brush)Application.Current.Resources[name];

    private static string NameFor(MeterLevel level, string normalName) => level switch
    {
        MeterLevel.High => HighName,
        MeterLevel.Critical => CriticalName,
        _ => normalName,
    };
}
