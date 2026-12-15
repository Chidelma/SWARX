using System;
using Microsoft.UI.Dispatching;
using Stats.Kit;

namespace Stats;

public sealed class CpuRefreshTimer
{
    private static readonly TimeSpan Interval = TimeSpan.FromSeconds(1);

    private readonly DispatcherQueueTimer timer;

    public CpuRefreshTimer(CpuLoadModel model, Action<CpuPresentation> refreshed)
    {
        timer = DispatcherQueue.GetForCurrentThread().CreateTimer();
        timer.Interval = Interval;
        timer.IsRepeating = true;
        timer.Tick += (_, _) => Refresh(model, refreshed);
    }

    public void Start() => timer.Start();

    private static void Refresh(CpuLoadModel model, Action<CpuPresentation> refreshed)
    {
        model.Refresh();
        refreshed(model.Presentation);
    }
}
