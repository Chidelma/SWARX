using System.Runtime.InteropServices;
using Swarx.Taskbar;

namespace Swarx.Utils;

public static class TaskbarChildWindow
{
    private const uint PopupStyle = 0x80000000;
    private const uint ChildStyle = 0x40000000 | 0x10000000 | 0x04000000;
    private const uint LayeredStyle = 0x00080000;
    private const uint NoActivateStyle = 0x08000000;
    private const int StyleIndex = -16;

    public static void Register(string className, WindowProcedure procedure, nint background)
    {
        var windowClass = new WindowClass
        {
            Size = (uint)Marshal.SizeOf<WindowClass>(),
            Procedure = Marshal.GetFunctionPointerForDelegate(procedure),
            Instance = TaskbarNative.GetModuleHandle(null),
            Background = background,
            ClassName = Marshal.StringToHGlobalUni(className),
        };
        TaskbarNative.RegisterClass(windowClass);
    }

    public static nint Create(nint taskbar, string className)
    {
        var created = TaskbarNative.CreateWindow(LayeredStyle | NoActivateStyle, className, string.Empty, PopupStyle, 0, 0, 0, 0, 0, 0, TaskbarNative.GetModuleHandle(null), 0);
        TaskbarNative.SetParent(created, taskbar);
        TaskbarNative.SetWindowLong(created, StyleIndex, unchecked((nint)ChildStyle));
        return created;
    }
}
