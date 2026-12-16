using System.Runtime.InteropServices;

namespace Stats.Taskbar;

[StructLayout(LayoutKind.Sequential)]
public unsafe struct PaintInfo
{
    public nint Context;
    public int Erase;
    public NativeRect Area;
    public int Restore;
    public int IncrementalUpdate;
    public fixed byte Reserved[32];
}
