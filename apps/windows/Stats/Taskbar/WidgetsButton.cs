using System;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Threading;
using System.Threading.Tasks;
using Interop.UIAutomationClient;

namespace Stats.Taskbar;

public sealed class WidgetsButton
{
    private const int AutomationIdProperty = 30011;
    private const string AutomationId = "WidgetsButton";
    private static readonly TimeSpan LookupInterval = TimeSpan.FromSeconds(10);
    private readonly Stopwatch sinceLookup = new();
    private NativeRect? bounds;
    private int looking;

    public NativeRect? Bounds(nint taskbar)
    {
        StartLookupWhenDue(taskbar);
        return bounds;
    }

    private void StartLookupWhenDue(nint taskbar)
    {
        if (sinceLookup.IsRunning && sinceLookup.Elapsed < LookupInterval)
        {
            return;
        }
        sinceLookup.Restart();
        StartLookup(taskbar);
    }

    private void StartLookup(nint taskbar)
    {
        if (Interlocked.Exchange(ref looking, 1) == 1)
        {
            return;
        }
        Task.Run(() => Look(taskbar));
    }

    private void Look(nint taskbar)
    {
        try
        {
            bounds = Find(taskbar);
        }
        catch (COMException error)
        {
            Trace.TraceWarning("Stats could not find the Widgets button on the taskbar: {0}", error.Message);
            bounds = null;
        }
        finally
        {
            Volatile.Write(ref looking, 0);
        }
    }

    private static NativeRect? Find(nint taskbar)
    {
        var automation = new CUIAutomation();
        var condition = automation.CreatePropertyCondition(AutomationIdProperty, AutomationId);
        var button = automation.ElementFromHandle(taskbar).FindFirst(TreeScope.TreeScope_Descendants, condition);
        return button is null ? null : ToRect(button.CurrentBoundingRectangle);
    }

    private static NativeRect ToRect(tagRECT rect) =>
        new() { Left = rect.left, Top = rect.top, Right = rect.right, Bottom = rect.bottom };
}
