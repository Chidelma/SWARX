using System;
using Microsoft.UI.Dispatching;
using Swarx.Taskbar;

namespace Swarx;

public sealed class FocusWatch
{
    private static readonly TimeSpan Interval = TimeSpan.FromMilliseconds(200);
    private readonly DispatcherQueueTimer timer;
    private readonly nint window;
    private readonly Action left;
    private bool seenInFront;

    public FocusWatch(nint window, Action left)
    {
        this.window = window;
        this.left = left;
        timer = DispatcherQueue.GetForCurrentThread().CreateTimer();
        timer.Interval = Interval;
        timer.IsRepeating = true;
        timer.Tick += (_, _) => Check();
    }

    public void Start()
    {
        seenInFront = false;
        timer.Start();
    }

    public void Stop() => timer.Stop();

    private void Check()
    {
        var inFront = TaskbarNative.GetForegroundWindow() == window;
        seenInFront = seenInFront || inFront;
        if (!seenInFront || inFront)
        {
            return;
        }
        timer.Stop();
        left();
    }
}
