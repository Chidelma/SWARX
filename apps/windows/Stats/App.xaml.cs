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

    public MeterRefreshTimer? Timer { get; private set; }

    public App()
    {
        InitializeComponent();
    }

    protected override void OnLaunched(LaunchActivatedEventArgs args)
    {
        using var service = new HostService();
        var cpuMonitor = new CpuMonitor();
        var memoryMonitor = new MemoryMonitor();
        var networkMonitor = new NetworkMonitor();
        var cpu = new ReadingModel(() => MeterPresentation.FromCpu(cpuMonitor.ReadLoad()));
        var memory = new ReadingModel(() => MeterPresentation.FromMemory(memoryMonitor.ReadLoad()));
        var network = new ReadingModel(() => MeterPresentation.FromNetwork(networkMonitor.ReadLoad()));
        window = new OverviewWindow(new OverviewLoader(service).Load(), cpu, memory, network);
        Tray = StartTray(window);
        Timer = new MeterRefreshTimer(() => Refresh(cpu, memory, network));
        Timer.Start();
        window.ShowOverview();
    }

    private void Refresh(ReadingModel cpu, ReadingModel memory, ReadingModel network)
    {
        cpu.Refresh();
        memory.Refresh();
        network.Refresh();
        Tray?.ShowStatus(cpu.Presentation, memory.Presentation, network.Presentation);
    }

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
