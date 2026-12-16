using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Linq;
using System.Runtime.InteropServices;
using Stats.Kit;

namespace Stats.Taskbar;

public sealed class TaskbarStrip
{
    private const string ClassName = "StatsTaskbarStrip";
    private const string TaskbarClass = "Shell_TrayWnd";
    private const string TrayClass = "TrayNotifyWnd";
    private const string FontName = "Segoe UI";
    private const double BaseDpi = 96;
    private const double FontSize = 12;
    private const double Margin = 10;
    private const uint PopupStyle = 0x80000000;
    private const uint ChildStyle = 0x40000000 | 0x10000000 | 0x04000000;
    private const uint LayeredStyle = 0x00080000;
    private const uint NoActivateStyle = 0x08000000;
    private const int StyleIndex = -16;
    private const uint ColorKey = 1;
    private const uint PlaceFlags = 0x0010 | 0x0040;
    private const uint PaintMessage = 0x000F;
    private const uint ClickMessage = 0x0202;
    private const int TransparentText = 1;
    private const uint SmoothText = 4;
    private const uint DefaultCharacters = 1;
    private const int NormalWeight = 400;
    private readonly Action clicked;
    private readonly WindowProcedure procedure;
    private readonly nint instance = TaskbarNative.GetModuleHandle(null);
    private IReadOnlyList<StripSegment> segments = [];
    private TaskbarPalette palette = TaskbarPalette.ForCurrentTheme();
    private nint window;
    private nint font;
    private nint background;
    private int left;

    public TaskbarStrip(Action clicked)
    {
        this.clicked = clicked;
        procedure = HandleMessage;
        RegisterWindowClass();
    }

    public void Show(IReadOnlyList<StripSegment> next)
    {
        segments = next;
        var taskbar = TaskbarNative.FindWindow(TaskbarClass, null);
        EnsureWindow(taskbar);
        Place(taskbar);
        TaskbarNative.InvalidateRect(window, 0, 1);
    }

    private void RegisterWindowClass()
    {
        var windowClass = new WindowClass
        {
            Size = (uint)Marshal.SizeOf<WindowClass>(),
            Procedure = Marshal.GetFunctionPointerForDelegate(procedure),
            Instance = instance,
            ClassName = Marshal.StringToHGlobalUni(ClassName),
        };
        TaskbarNative.RegisterClass(windowClass);
    }

    private void EnsureWindow(nint taskbar)
    {
        if (TaskbarNative.IsWindow(window) != 0)
        {
            return;
        }
        window = CreateChild(taskbar);
    }

    private nint CreateChild(nint taskbar)
    {
        palette = TaskbarPalette.ForCurrentTheme();
        background = TaskbarNative.CreateSolidBrush(palette.Background);
        font = CreateFont(Scale(taskbar));
        var created = TaskbarNative.CreateWindow(LayeredStyle | NoActivateStyle, ClassName, string.Empty, PopupStyle, 0, 0, 0, 0, 0, 0, instance, 0);
        TaskbarNative.SetParent(created, taskbar);
        TaskbarNative.SetWindowLong(created, StyleIndex, unchecked((nint)ChildStyle));
        TaskbarNative.SetLayeredWindowAttributes(created, palette.Background, 0, ColorKey);
        Trace.TraceInformation("Stats taskbar strip created under the taskbar {0}", taskbar);
        return created;
    }

    private static double Scale(nint taskbar) => Math.Max(TaskbarNative.GetDpiForWindow(taskbar), BaseDpi) / BaseDpi;

    private static nint CreateFont(double scale) =>
        TaskbarNative.CreateFont(-(int)Math.Round(FontSize * scale), 0, 0, 0, NormalWeight, 0, 0, 0, DefaultCharacters, 0, 0, SmoothText, 0, FontName);

    private void Place(nint taskbar)
    {
        TaskbarNative.GetWindowRect(taskbar, out var bar);
        TaskbarNative.GetWindowRect(TaskbarNative.FindChildWindow(taskbar, 0, TrayClass, null), out var tray);
        var margin = (int)Math.Round(Margin * Scale(taskbar));
        var width = MeasureWidth() + (margin * 2);
        left = margin;
        TaskbarNative.SetWindowPos(window, 0, tray.Left - bar.Left - width, 0, width, bar.Bottom - bar.Top, PlaceFlags);
    }

    private int MeasureWidth()
    {
        var context = TaskbarNative.GetDC(window);
        TaskbarNative.SelectObject(context, font);
        var width = segments.Sum(segment => Measure(context, segment.Text).Width);
        TaskbarNative.ReleaseDC(window, context);
        return width;
    }

    private static NativeSize Measure(nint context, string text)
    {
        TaskbarNative.MeasureText(context, text, text.Length, out var size);
        return size;
    }

    private nint HandleMessage(nint target, uint message, nint wordParameter, nint longParameter)
    {
        switch (message)
        {
            case PaintMessage:
                Paint(target);
                return 0;
            case ClickMessage:
                clicked();
                return 0;
            default:
                return TaskbarNative.DefaultProcedure(target, message, wordParameter, longParameter);
        }
    }

    private void Paint(nint target)
    {
        var context = TaskbarNative.BeginPaint(target, out var paint);
        TaskbarNative.GetClientRect(target, out var area);
        TaskbarNative.FillRect(context, area, background);
        TaskbarNative.SelectObject(context, font);
        TaskbarNative.SetBkMode(context, TransparentText);
        DrawSegments(context, area.Bottom);
        TaskbarNative.EndPaint(target, paint);
    }

    private void DrawSegments(nint context, int height)
    {
        var x = left;
        foreach (var segment in segments)
        {
            var size = Measure(context, segment.Text);
            TaskbarNative.SetTextColor(context, palette.ColorOf(segment.Tone));
            TaskbarNative.TextOut(context, x, (height - size.Height) / 2, segment.Text, segment.Text.Length);
            x += size.Width;
        }
    }
}
