using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Threading;
using System.Threading.Tasks;
using Interop.UIAutomationClient;

namespace Swarx.Taskbar;

public sealed class TaskbarButtons
{
    private const int ControlTypeProperty = 30003;
    private const int ButtonControlType = 50000;
    private static readonly TimeSpan LookupInterval = TimeSpan.FromSeconds(10);
    private readonly Stopwatch sinceLookup = new();
    private IReadOnlyList<TaskbarButton> buttons = [];
    private int looking;

    public IReadOnlyList<TaskbarButton> All(nint taskbar)
    {
        StartLookupWhenDue(taskbar);
        return buttons;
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
            buttons = Find(taskbar);
        }
        catch (COMException error)
        {
            Trace.TraceWarning("Swarx could not read the taskbar buttons: {0}", error.Message);
            buttons = [];
        }
        finally
        {
            Volatile.Write(ref looking, 0);
        }
    }

    private static List<TaskbarButton> Find(nint taskbar)
    {
        var automation = new CUIAutomation();
        var condition = automation.CreatePropertyCondition(ControlTypeProperty, ButtonControlType);
        return Read(automation.ElementFromHandle(taskbar).FindAll(TreeScope.TreeScope_Descendants, condition));
    }

    private static List<TaskbarButton> Read(IUIAutomationElementArray found)
    {
        var read = new List<TaskbarButton>();
        for (var index = 0; index < found.Length; index++)
        {
            var element = found.GetElement(index);
            read.Add(new TaskbarButton(element.CurrentAutomationId ?? string.Empty, ToRect(element.CurrentBoundingRectangle)));
        }
        return read;
    }

    private static NativeRect ToRect(tagRECT rect) =>
        new() { Left = rect.left, Top = rect.top, Right = rect.right, Bottom = rect.bottom };
}
