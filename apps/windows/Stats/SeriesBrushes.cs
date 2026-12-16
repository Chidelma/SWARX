using Microsoft.UI.Xaml.Media;
using Windows.UI;

namespace Stats;

public static class SeriesBrushes
{
    private const byte Opaque = 255;

    public static Brush Download { get; } = new SolidColorBrush(Color.FromArgb(Opaque, 0, 120, 212));

    public static Brush Upload { get; } = new SolidColorBrush(Color.FromArgb(Opaque, 136, 23, 152));
}
