using System;
using System.Collections.Generic;
using System.Threading;
using System.Threading.Tasks;
using Microsoft.UI.Dispatching;
using Swarx.Kit;

namespace Swarx;

public sealed class BackgroundRefresh(MeterList meters, Action shown)
{
    private readonly DispatcherQueue queue = DispatcherQueue.GetForCurrentThread();
    private int reading;

    public void Tick() => StartUnlessBusy();

    private void StartUnlessBusy()
    {
        if (Interlocked.Exchange(ref reading, 1) == 1)
        {
            return;
        }
        Task.Run(Read);
    }

    private void Read()
    {
        try
        {
            var readings = meters.ReadAll();
            queue.TryEnqueue(() => Show(readings));
        }
        finally
        {
            Volatile.Write(ref reading, 0);
        }
    }

    private void Show(IReadOnlyList<MeterPresentation> readings)
    {
        meters.ShowAll(readings);
        shown();
    }
}
