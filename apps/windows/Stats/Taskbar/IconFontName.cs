using Microsoft.Win32;

namespace Stats.Taskbar;

public static class IconFontName
{
    private const string FontsKey = @"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Fonts";
    private const string FluentName = "Segoe Fluent Icons";
    private const string FluentValueName = "Segoe Fluent Icons (TrueType)";
    private const string OlderName = "Segoe MDL2 Assets";

    public static string Installed() => Registry.GetValue(FontsKey, FluentValueName, null) is null ? OlderName : FluentName;
}
