using System.Runtime.InteropServices;

namespace Swarx.Taskbar;

[StructLayout(LayoutKind.Sequential)]
public struct GdiPlusStartInput
{
    public uint Version;
    public nint DebugCallback;
    public int SuppressBackgroundThread;
    public int SuppressExternalCodecs;
}
