using Microsoft.Win32;
using Stats.Kit;

namespace Stats.Taskbar;

public sealed class TaskbarPalette
{
    private const string ThemeKey = @"HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
    private const string LightValueName = "SystemUsesLightTheme";
    private const int LightValue = 1;
    private readonly bool light;

    private TaskbarPalette(bool light)
    {
        this.light = light;
    }

    public uint Background => light ? Rgb(238, 238, 238) : Rgb(31, 31, 31);

    public static TaskbarPalette ForCurrentTheme() => new(Registry.GetValue(ThemeKey, LightValueName, 0) is LightValue);

    public uint ColorOf(StripTone tone) => light ? LightColor(tone) : DarkColor(tone);

    private static uint DarkColor(StripTone tone) => tone switch
    {
        StripTone.Label => Rgb(200, 200, 200),
        StripTone.High => Rgb(252, 225, 0),
        StripTone.Critical => Rgb(255, 153, 164),
        StripTone.Download => Rgb(96, 205, 255),
        StripTone.Upload => Rgb(214, 140, 255),
        _ => Rgb(255, 255, 255),
    };

    private static uint LightColor(StripTone tone) => tone switch
    {
        StripTone.Label => Rgb(90, 90, 90),
        StripTone.High => Rgb(157, 93, 0),
        StripTone.Critical => Rgb(196, 43, 28),
        StripTone.Download => Rgb(0, 95, 184),
        StripTone.Upload => Rgb(136, 23, 152),
        _ => Rgb(0, 0, 0),
    };

    private static uint Rgb(byte red, byte green, byte blue) => (uint)(red | (green << 8) | (blue << 16));
}
