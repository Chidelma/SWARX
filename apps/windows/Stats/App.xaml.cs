using System;
using System.Diagnostics;
using Microsoft.UI.Xaml;
using Stats.Bridge;
using Stats.Kit;

namespace Stats;

public partial class App : Application
{
    private OverviewWindow? window;

    public TrayIconController? Tray { get; private set; }

    public CpuRefreshTimer? CpuTimer { get; private set; }

    public App()
    {
        InitializeComponent();
    }

    protected override void OnLaunched(LaunchActivatedEventArgs args)
    {
        using var service = new HostService();
        var cpu = new CpuLoadModel(() => new CpuMonitor());
        window = new OverviewWindow(new OverviewLoader(service).Load(), cpu);
        Tray = StartTray(window);
        CpuTimer = new CpuRefreshTimer(cpu, ShowInTray);
        CpuTimer.Start();
        window.ShowOverview();
    }

    private void ShowInTray(CpuPresentation presentation) => Tray?.ShowCpu(presentation);

    private static TrayIconController? StartTray(OverviewWindow window)
    {
        try
        {
            return TrayIconController.Create(window);
        }
        catch (Exception error) when (error is InvalidOperationException or System.Runtime.InteropServices.COMException)
        {
            Trace.TraceWarning("Stats could not add a notification area icon, so closing the window quits: {0}", error.Message);
            window.ExitOnClose();
            return null;
        }
    }
}
