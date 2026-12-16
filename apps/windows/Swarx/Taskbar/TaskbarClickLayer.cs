using System;
using Microsoft.UI.Dispatching;
using Swarx.Utils;

namespace Swarx.Taskbar;

public sealed class TaskbarClickLayer
{
    private const string ClassName = "SwarxTaskbarClick";
    private const uint AlphaFlag = 2;
    private const byte NearlyClear = 1;
    private const uint Black = 0;
    private const uint ClickMessage = 0x0202;
    private const uint PlaceFlags = 0x0010 | 0x0040;
    private const nint OnTop = 0;
    private readonly Action clicked;
    private readonly WindowProcedure procedure;
    private readonly DispatcherQueue queue = DispatcherQueue.GetForCurrentThread();
    private nint window;

    public TaskbarClickLayer(Action clicked)
    {
        this.clicked = clicked;
        procedure = HandleMessage;
        TaskbarChildWindow.Register(ClassName, procedure, TaskbarNative.CreateSolidBrush(Black));
    }

    public void Cover(nint taskbar, NativeRect area)
    {
        EnsureWindow(taskbar);
        TaskbarNative.SetWindowPos(window, OnTop, area.Left, area.Top, area.Right - area.Left, area.Bottom - area.Top, PlaceFlags);
    }

    private void EnsureWindow(nint taskbar)
    {
        if (TaskbarNative.IsWindow(window) != 0)
        {
            return;
        }
        window = TaskbarChildWindow.Create(taskbar, ClassName);
        TaskbarNative.SetLayeredWindowAttributes(window, Black, NearlyClear, AlphaFlag);
    }

    private nint HandleMessage(nint target, uint message, nint wordParameter, nint longParameter)
    {
        if (message != ClickMessage)
        {
            return TaskbarNative.DefaultProcedure(target, message, wordParameter, longParameter);
        }
        queue.TryEnqueue(() => clicked());
        return 0;
    }
}
