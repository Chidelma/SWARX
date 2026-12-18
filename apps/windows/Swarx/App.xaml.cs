using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;
using Microsoft.UI.Xaml;
using Swarx.Bridge;
using Swarx.Kit;
using Swarx.Taskbar;
using Swarx.Utils;

namespace Swarx;

public partial class App : Application
{
    private const string SettingsFolderName = "Swarx";
    private const string SettingsFileName = "settings.txt";
    private const string ShowArgument = "--show";
    private OverviewWindow? window;

    public TrayIconController? Tray { get; private set; }

    public MeterRefreshTimer? Timer { get; private set; }

    public TaskbarStrip? Strip { get; private set; }

    public App()
    {
        InitializeComponent();
        UnhandledException += (_, args) => CrashLog.Write(args.Exception);
        AppDomain.CurrentDomain.UnhandledException += (_, args) => CrashLog.Write(args.ExceptionObject);
    }

    protected override void OnLaunched(LaunchActivatedEventArgs args)
    {
        using var service = new HostService();
        var meters = CreateMeters();
        var traySetting = new TraySetting(new SettingsStore(SettingsPath()), meters);
        traySetting.Apply();
        var updates = new UpdateModel(new WebUpdateNetwork(), AppVersion.Current, AppVersion.UpdateFolder, ZipUpdateInstaller.Start);
        var settings = new SettingsWindow(meters, traySetting, updates);
        var driveMonitor = new DriveMonitor();
        var drives = new DriveListModel(() => DriveListPresentation.FromList(driveMonitor.ReadList()));
        window = new OverviewWindow(new OverviewLoader(service).Load(), meters, drives, settings.ShowSettings);
        Strip = new TaskbarStrip(window.Toggle);
        Tray = Strip.CanShow() ? null : StartTray(window, meters);
        settings.UseTray(Tray is not null);
        var refresh = new BackgroundRefresh(meters, drives, () => ShowReadings(meters, traySetting));
        Timer = new MeterRefreshTimer(refresh.Tick);
        Timer.Start();
        updates.SetDaily(traySetting.CheckUpdates);
        ShowAtStart(window, !Strip.CanShow() && Tray is null);
    }

    private static string SettingsPath() =>
        Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), SettingsFolderName, SettingsFileName);

    private static MeterList CreateMeters()
    {
        var cpuMonitor = new CpuMonitor();
        var gpuMonitor = new GpuMonitor();
        var memoryMonitor = new MemoryMonitor();
        var networkMonitor = new NetworkMonitor();
        var diskMonitor = new DiskMonitor();
        var batteryMonitor = new BatteryMonitor();
        List<MeterDefinition> meters =
        [
            new(SwarxText.Cpu, SwarxText.User, SwarxText.System, new ReadingModel(() => MeterPresentation.FromCpu(cpuMonitor.ReadLoad()))) { Icon = MeterIcon.Cpu },
            new(SwarxText.Gpu, SwarxText.MemoryInUse, SwarxText.HighestThisSession, new ReadingModel(() => MeterPresentation.FromGpu(gpuMonitor.ReadLoad()))) { Icon = MeterIcon.Gpu },
            new(SwarxText.Memory, SwarxText.Used, SwarxText.Pressure, new ReadingModel(() => MeterPresentation.FromMemory(memoryMonitor.ReadLoad()))) { Icon = MeterIcon.Memory },
            new(SwarxText.Network, SwarxText.Download, SwarxText.Upload, new ReadingModel(() => MeterPresentation.FromNetwork(networkMonitor.ReadLoad()))) { ThirdDetailName = SwarxText.Interface, Icon = MeterIcon.Network },
            new(SwarxText.Disk, SwarxText.Read, SwarxText.Write, new ReadingModel(() => MeterPresentation.FromDisk(diskMonitor.ReadLoad()))) { ThirdDetailName = SwarxText.Free, Icon = MeterIcon.Disk },
            .. BatteryMeters(batteryMonitor, HasBattery(batteryMonitor)),
        ];
        return new MeterList(meters);
    }

    private static List<MeterDefinition> BatteryMeters(BatteryMonitor monitor, bool present)
    {
        if (!present)
        {
            return [];
        }
        return [new(SwarxText.Battery, SwarxText.State, SwarxText.TimeRemaining, new ReadingModel(() => MeterPresentation.FromBattery(monitor.ReadLoad()))) { ShowsOnBar = false }];
    }

    private static bool HasBattery(BatteryMonitor monitor)
    {
        try
        {
            monitor.ReadLoad();
            return true;
        }
        catch (UniffiException)
        {
            return false;
        }
    }

    private void ShowReadings(MeterList meters, TraySetting traySetting)
    {
        Tray?.ShowStatus(meters, traySetting.FlashOnJump);
        Strip?.Show(TaskbarStripText.For(meters, traySetting.IsShown));
    }

    private static void ShowAtStart(OverviewWindow window, bool unreachable)
    {
        if (unreachable || Environment.GetCommandLineArgs().Contains(ShowArgument))
        {
            window.ShowOverview();
        }
    }

    private static TrayIconController? StartTray(OverviewWindow window, MeterList meters)
    {
        try
        {
            return TrayIconController.Create(window, meters);
        }
        catch (Exception error) when (error is InvalidOperationException or System.Runtime.InteropServices.COMException)
        {
            Trace.TraceWarning("Swarx could not add a notification area icon, so closing the window quits: {0}", error.Message);
            window.UseAsNormalWindow();
            return null;
        }
    }
}
