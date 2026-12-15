using System;
using System.ComponentModel;
using System.Diagnostics;
using Stats.Bridge;
using Stats.Kit.Utils;

namespace Stats.Kit;

public sealed class CpuLoadModel : INotifyPropertyChanged
{
    private readonly ICpuMonitor monitor;

    public CpuLoadModel(Func<ICpuMonitor> start)
    {
        monitor = StartMonitor(start);
    }

    public event PropertyChangedEventHandler? PropertyChanged;

    public CpuPresentation Presentation { get; private set; } = CpuPresentation.Waiting;

    public void Refresh()
    {
        Presentation = ReadPresentation();
        Notify(nameof(Presentation));
    }

    private CpuPresentation ReadPresentation()
    {
        try
        {
            return CpuPresentation.FromLoad(monitor.ReadLoad());
        }
        catch (UniffiException error)
        {
            return CpuPresentation.FromFailure(BridgeErrorText.MessageOf(error));
        }
    }

    private void Notify(string propertyName) => PropertyChanged?.Invoke(this, new PropertyChangedEventArgs(propertyName));

    private static ICpuMonitor StartMonitor(Func<ICpuMonitor> start)
    {
        try
        {
            return start();
        }
        catch (UniffiException error)
        {
            var message = BridgeErrorText.MessageOf(error);
            Trace.TraceWarning("Stats could not start the CPU monitor: {0}", message);
            return new UnavailableCpuMonitor(message);
        }
    }
}
