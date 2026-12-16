using System.Runtime.InteropServices;

namespace Stats.Taskbar;

[UnmanagedFunctionPointer(CallingConvention.Winapi)]
public delegate nint WindowProcedure(nint window, uint message, nint wordParameter, nint longParameter);
