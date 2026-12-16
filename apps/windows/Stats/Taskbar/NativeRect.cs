using System.Runtime.InteropServices;

namespace Stats.Taskbar;

[StructLayout(LayoutKind.Sequential)]
public struct NativeRect
{
    public int Left;
    public int Top;
    public int Right;
    public int Bottom;
}
