using System.Runtime.InteropServices;

namespace Stats.Taskbar;

[StructLayout(LayoutKind.Sequential)]
public struct WindowClass
{
    public uint Size;
    public uint Style;
    public nint Procedure;
    public int ClassExtra;
    public int WindowExtra;
    public nint Instance;
    public nint Icon;
    public nint Cursor;
    public nint Background;
    public nint MenuName;
    public nint ClassName;
    public nint SmallIcon;
}
