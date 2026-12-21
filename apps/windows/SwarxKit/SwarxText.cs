using System.Globalization;
using System.Resources;

namespace Swarx.Kit;

public static class SwarxText
{
    public const string TableName = "Swarx.Kit.Strings";

    private static readonly ResourceManager Manager = new(TableName, typeof(SwarxText).Assembly);

    public static string Cpu => Text(nameof(Cpu));

    public static string Gpu => Text(nameof(Gpu));

    public static string Memory => Text(nameof(Memory));

    public static string Network => Text(nameof(Network));

    public static string Disk => Text(nameof(Disk));

    public static string Drives => Text(nameof(Drives));

    public static string InternalDrives => Text(nameof(InternalDrives));

    public static string ExternalDrives => Text(nameof(ExternalDrives));

    public static string Battery => Text(nameof(Battery));

    public static string User => Text(nameof(User));

    public static string System => Text(nameof(System));

    public static string MemoryInUse => Text(nameof(MemoryInUse));

    public static string HighestThisSession => Text(nameof(HighestThisSession));

    public static string Used => Text(nameof(Used));

    public static string Pressure => Text(nameof(Pressure));

    public static string Download => Text(nameof(Download));

    public static string Upload => Text(nameof(Upload));

    public static string Free => Text(nameof(Free));

    public static string Read => Text(nameof(Read));

    public static string Write => Text(nameof(Write));

    public static string Interface => Text(nameof(Interface));

    public static string State => Text(nameof(State));

    public static string TimeRemaining => Text(nameof(TimeRemaining));

    public static string ProcessorCores => Text(nameof(ProcessorCores));

    public static string UsePerCore => Text(nameof(UsePerCore));

    public static string LaunchAtLogin => Text(nameof(LaunchAtLogin));

    public static string FlashTray => Text(nameof(FlashTray));

    public static string TrayIconShows => Text(nameof(TrayIconShows));

    public static string QuitSwarx => Text(nameof(QuitSwarx));

    public static string Settings => Text(nameof(Settings));

    public static string Taskbar => Text(nameof(Taskbar));

    public static string ShowOrHideDetails => Text(nameof(ShowOrHideDetails));

    public static string Now => Text(nameof(Now));

    public static string Updates => Text(nameof(Updates));

    public static string CheckDaily => Text(nameof(CheckDaily));

    public static string CheckNow => Text(nameof(CheckNow));

    public static string UpdateChecking => Text(nameof(UpdateChecking));

    public static string UpdateDownloading => Text(nameof(UpdateDownloading));

    public static string UpdateRestarting => Text(nameof(UpdateRestarting));

    public static string UpdateChecksumMismatch => Text(nameof(UpdateChecksumMismatch));

    public static string EmptyAt(string time) => string.Format(CultureInfo.CurrentCulture, Text(nameof(EmptyAt)), time);

    public static string FullAt(string time) => string.Format(CultureInfo.CurrentCulture, Text(nameof(FullAt)), time);

    public static string CoreCount(string count) => string.Format(CultureInfo.CurrentCulture, Text(nameof(CoreCount)), count);

    public static string MeterUse(string title) => string.Format(CultureInfo.CurrentCulture, Text(nameof(MeterUse)), title);

    public static string UpdateTo(string version) => string.Format(CultureInfo.CurrentCulture, Text(nameof(UpdateTo)), version);

    public static string UpdateCurrent(string version) => string.Format(CultureInfo.CurrentCulture, Text(nameof(UpdateCurrent)), version);

    public static string UpdateAvailable(string version) => string.Format(CultureInfo.CurrentCulture, Text(nameof(UpdateAvailable)), version);

    private static string Text(string name) => Manager.GetString(name, CultureInfo.CurrentUICulture) ?? name;
}
