using System;
using Microsoft.UI.Dispatching;

namespace Swarx;

public sealed class MeterRefreshTimer
{
    private static readonly TimeSpan Interval = TimeSpan.FromSeconds(1);

    private readonly DispatcherQueueTimer timer;

    public MeterRefreshTimer(Action tick)
    {
        timer = DispatcherQueue.GetForCurrentThread().CreateTimer();
        timer.Interval = Interval;
        timer.IsRepeating = true;
        timer.Tick += (_, _) => tick();
    }

    public void Start() => timer.Start();
}
