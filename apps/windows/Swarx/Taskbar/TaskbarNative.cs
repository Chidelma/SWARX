using System.Runtime.InteropServices;

namespace Swarx.Taskbar;

public static partial class TaskbarNative
{
    private const string User = "user32.dll";
    private const string Graphics = "gdi32.dll";
    private const string Kernel = "kernel32.dll";

    [LibraryImport(User, StringMarshalling = StringMarshalling.Utf16, EntryPoint = "FindWindowW")]
    public static partial nint FindWindow(string? className, string? windowName);

    [LibraryImport(User, StringMarshalling = StringMarshalling.Utf16, EntryPoint = "FindWindowExW")]
    public static partial nint FindChildWindow(nint parent, nint after, string? className, string? windowName);

    [LibraryImport(User, EntryPoint = "RegisterClassExW")]
    public static partial ushort RegisterClass(in WindowClass windowClass);

    [LibraryImport(User, StringMarshalling = StringMarshalling.Utf16, EntryPoint = "CreateWindowExW")]
    public static partial nint CreateWindow(uint extendedStyle, string className, string windowName, uint style, int left, int top, int width, int height, nint parent, nint menu, nint instance, nint parameter);

    [LibraryImport(User, EntryPoint = "DefWindowProcW")]
    public static partial nint DefaultProcedure(nint window, uint message, nint wordParameter, nint longParameter);

    [LibraryImport(User)]
    public static partial nint SetParent(nint child, nint parent);

    [LibraryImport(User, EntryPoint = "SetWindowLongPtrW")]
    public static partial nint SetWindowLong(nint window, int index, nint value);

    [LibraryImport(User)]
    public static partial int SetLayeredWindowAttributes(nint window, uint key, byte alpha, uint flags);

    [LibraryImport(User)]
    public static partial int SetWindowPos(nint window, nint after, int left, int top, int width, int height, uint flags);

    [LibraryImport(User)]
    public static partial int IsWindow(nint window);

    [LibraryImport(User)]
    public static partial int GetWindowRect(nint window, out NativeRect rect);

    [LibraryImport(User)]
    public static partial int GetClientRect(nint window, out NativeRect rect);

    [LibraryImport(User)]
    public static partial int InvalidateRect(nint window, nint rect, int erase);

    [LibraryImport(User)]
    public static partial uint GetDpiForWindow(nint window);

    [LibraryImport(User)]
    public static partial nint BeginPaint(nint window, out PaintInfo paint);

    [LibraryImport(User)]
    public static partial int EndPaint(nint window, in PaintInfo paint);

    [LibraryImport(User)]
    public static partial nint GetDC(nint window);

    [LibraryImport(User)]
    public static partial int ReleaseDC(nint window, nint context);

    [LibraryImport(User)]
    public static partial int FillRect(nint context, in NativeRect rect, nint brush);

    [LibraryImport(Graphics)]
    public static partial nint CreateSolidBrush(uint color);

    [LibraryImport(Graphics, StringMarshalling = StringMarshalling.Utf16, EntryPoint = "CreateFontW")]
    public static partial nint CreateFont(int height, int width, int escapement, int orientation, int weight, uint italic, uint underline, uint strikeOut, uint characterSet, uint outputPrecision, uint clipPrecision, uint quality, uint pitchAndFamily, string faceName);

    [LibraryImport(Graphics)]
    public static partial nint SelectObject(nint context, nint graphicsObject);

    [LibraryImport(Graphics)]
    public static partial int DeleteObject(nint graphicsObject);

    [LibraryImport(Graphics)]
    public static partial int SetBkMode(nint context, int mode);

    [LibraryImport(Graphics)]
    public static partial uint SetTextColor(nint context, uint color);

    [LibraryImport(Graphics, StringMarshalling = StringMarshalling.Utf16, EntryPoint = "TextOutW")]
    public static partial int TextOut(nint context, int left, int top, string text, int length);

    [LibraryImport(Graphics, StringMarshalling = StringMarshalling.Utf16, EntryPoint = "GetTextExtentPoint32W")]
    public static partial int MeasureText(nint context, string text, int length, out NativeSize size);

    [LibraryImport(Kernel, StringMarshalling = StringMarshalling.Utf16, EntryPoint = "GetModuleHandleW")]
    public static partial nint GetModuleHandle(string? moduleName);

    [LibraryImport(Kernel, EntryPoint = "GetCurrentThreadId")]
    public static partial uint GetCurrentThreadId();

    [LibraryImport(User, EntryPoint = "GetForegroundWindow")]
    public static partial nint GetForegroundWindow();

    [LibraryImport(User, EntryPoint = "GetWindowThreadProcessId")]
    public static partial uint GetWindowThreadProcessId(nint window, nint processId);

    [LibraryImport(User, EntryPoint = "AttachThreadInput")]
    public static partial int AttachThreadInput(uint thread, uint otherThread, int attach);

    [LibraryImport(User, EntryPoint = "SetForegroundWindow")]
    public static partial int SetForegroundWindow(nint window);

    [LibraryImport(User, EntryPoint = "BringWindowToTop")]
    public static partial int BringWindowToTop(nint window);
}
