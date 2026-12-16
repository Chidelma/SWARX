using Microsoft.UI.Xaml;
using Swarx.Taskbar;
using WinRT.Interop;

namespace Swarx.Utils;

public static class ForegroundWindow
{
    private const int Attach = 1;
    private const int Detach = 0;
    private const nint NoProcess = 0;

    public static void Bring(Window window)
    {
        var handle = WindowNative.GetWindowHandle(window);
        var ownThread = TaskbarNative.GetCurrentThreadId();
        var frontThread = TaskbarNative.GetWindowThreadProcessId(TaskbarNative.GetForegroundWindow(), NoProcess);
        TaskbarNative.AttachThreadInput(ownThread, frontThread, Attach);
        TaskbarNative.SetForegroundWindow(handle);
        TaskbarNative.BringWindowToTop(handle);
        TaskbarNative.AttachThreadInput(ownThread, frontThread, Detach);
    }
}
