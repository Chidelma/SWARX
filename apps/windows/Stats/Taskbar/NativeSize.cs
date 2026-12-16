using System.Runtime.InteropServices;

namespace Stats.Taskbar;

[StructLayout(LayoutKind.Sequential)]
public struct NativeSize
{
    public int Width;
    public int Height;
}
