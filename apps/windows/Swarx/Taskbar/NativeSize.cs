using System.Runtime.InteropServices;

namespace Swarx.Taskbar;

[StructLayout(LayoutKind.Sequential)]
public struct NativeSize
{
    public int Width;
    public int Height;
}
