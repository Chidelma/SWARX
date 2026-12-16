using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Linq;
using System.Runtime.InteropServices;
using Microsoft.UI.Dispatching;
using Swarx.Kit;

namespace Swarx.Taskbar;

public sealed class TaskbarStrip
{
    private const string ClassName = "SwarxTaskbarStrip";
    private const string TaskbarClass = "Shell_TrayWnd";
    private const string TrayClass = "TrayNotifyWnd";
    private const string FontName = "Segoe UI";
    private const double IconSize = 20;
    private const double IconGap = 6;
    private const double ColumnGap = 22;
    private const double SmallestGap = 8;
    private const string WidgetsId = "WidgetsButton";
    private const double RowGap = 1;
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
    private readonly DispatcherQueue queue = DispatcherQueue.GetForCurrentThread();
    private readonly WindowProcedure procedure;
    private readonly TaskbarButtons buttons = new();
    private readonly nint instance = TaskbarNative.GetModuleHandle(null);
    private IReadOnlyList<StripColumn> columns = [];
    private StripFit fit = new(0, 0, 0);
    private TaskbarPalette palette = TaskbarPalette.ForCurrentTheme();
    private nint window;
    private nint font;
    private double scale = 1;
    private nint background;

    public TaskbarStrip(Action clicked)
    {
        this.clicked = clicked;
        procedure = HandleMessage;
        RegisterWindowClass();
    }

    public bool CanShow() => TaskbarNative.FindWindow(TaskbarClass, null) != 0;

    public void Show(IReadOnlyList<StripColumn> next)
    {
        columns = next;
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
        scale = Math.Max(TaskbarNative.GetDpiForWindow(taskbar), BaseDpi) / BaseDpi;
        ReleaseDrawingObjects();
        background = TaskbarNative.CreateSolidBrush(palette.Background);
        font = CreateFont(FontSize, FontName);
        var created = TaskbarNative.CreateWindow(LayeredStyle | NoActivateStyle, ClassName, string.Empty, PopupStyle, 0, 0, 0, 0, 0, 0, instance, 0);
        TaskbarNative.SetParent(created, taskbar);
        TaskbarNative.SetWindowLong(created, StyleIndex, unchecked((nint)ChildStyle));
        TaskbarNative.SetLayeredWindowAttributes(created, palette.Background, 0, ColorKey);
        Trace.TraceInformation("Swarx taskbar strip created under the taskbar {0}", taskbar);
        return created;
    }

    private void ReleaseDrawingObjects()
    {
        foreach (var drawingObject in new[] { background, font })
        {
            TaskbarNative.DeleteObject(drawingObject);
        }
    }

    private int Scaled(double size) => (int)Math.Round(size * scale);

    private nint CreateFont(double size, string faceName) =>
        TaskbarNative.CreateFont(-Scaled(size), 0, 0, 0, NormalWeight, 0, 0, 0, DefaultCharacters, 0, 0, SmoothText, 0, faceName);

    private void Place(nint taskbar)
    {
        TaskbarNative.GetWindowRect(taskbar, out var bar);
        TaskbarNative.GetWindowRect(TaskbarNative.FindChildWindow(taskbar, 0, TrayClass, null), out var tray);
        var found = buttons.All(taskbar);
        var right = RightEdge(bar, tray, Widgets(found));
        var context = TaskbarNative.GetDC(window);
        fit = Fit(context, right - LeftLimit(found, bar, right));
        TaskbarNative.ReleaseDC(window, context);
        var width = fit.Width + (Scaled(Margin) * 2);
        TaskbarNative.SetWindowPos(window, 0, right - bar.Left - width, 0, width, bar.Bottom - bar.Top, PlaceFlags);
    }

    private static int RightEdge(NativeRect bar, NativeRect tray, NativeRect? button)
    {
        if (button is not { } found || !IsBesideTray(bar, tray, found))
        {
            return tray.Left;
        }
        return found.Left;
    }

    private static bool IsBesideTray(NativeRect bar, NativeRect tray, NativeRect button) =>
        button.Right <= tray.Left && button.Left > (bar.Left + bar.Right) / 2;

    private static NativeRect? Widgets(IReadOnlyList<TaskbarButton> found) =>
        found.FirstOrDefault(button => button.AutomationId == WidgetsId)?.Bounds;

    private static int LeftLimit(IReadOnlyList<TaskbarButton> found, NativeRect bar, int right) =>
        found.Where(button => IsLeftOf(button, bar, right)).Select(button => button.Bounds.Right).DefaultIfEmpty(bar.Left).Max();

    private static bool IsLeftOf(TaskbarButton button, NativeRect bar, int right) =>
        button.AutomationId != WidgetsId && button.Bounds.Right <= right && button.Bounds.Left >= bar.Left;

    private StripFit Fit(nint context, int room) =>
        StripFit.For(columns.Select(column => ColumnWidth(context, column)).ToList(), new StripGaps(Scaled(ColumnGap), Scaled(SmallestGap)), room - (Scaled(Margin) * 2));

    private int ColumnWidth(nint context, StripColumn column) =>
        Scaled(IconSize) + Scaled(IconGap) + ValuesWidth(context, column);

    private int ValuesWidth(nint context, StripColumn column) =>
        Math.Max(RowWidth(context, column.Top), RowWidth(context, column.Bottom));

    private int RowWidth(nint context, IReadOnlyList<StripSegment> row) =>
        row.Sum(segment => Measure(context, font, segment.Text).Width);

    private static NativeSize Measure(nint context, nint withFont, string text)
    {
        TaskbarNative.SelectObject(context, withFont);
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
                queue.TryEnqueue(() => clicked());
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
        TaskbarNative.SetBkMode(context, TransparentText);
        DrawColumns(context, area.Bottom);
        TaskbarNative.EndPaint(target, paint);
    }

    private void DrawColumns(nint context, int height)
    {
        var x = Scaled(Margin);
        foreach (var column in columns.Take(fit.Count))
        {
            DrawColumn(context, column, x, height);
            x += ColumnWidth(context, column) + fit.Gap;
        }
    }

    private void DrawColumn(nint context, StripColumn column, int x, int height)
    {
        var size = Scaled(IconSize);
        IconPainter.Draw(context, column.Icon, new IconPlacement(x, (height - size) / 2, size / MeterIcon.GridSize), palette.ColorOf(StripTone.Label));
        DrawValues(context, column, x + size + Scaled(IconGap), height);
    }

    private void DrawValues(nint context, StripColumn column, int x, int height)
    {
        var rowHeight = Measure(context, font, FontName).Height;
        if (column.Bottom.Count == 0)
        {
            DrawRow(context, column.Top, x, (height - rowHeight) / 2);
            return;
        }
        var top = (height - (rowHeight * 2) - Scaled(RowGap)) / 2;
        DrawRow(context, column.Top, x, top);
        DrawRow(context, column.Bottom, x, top + rowHeight + Scaled(RowGap));
    }

    private void DrawRow(nint context, IReadOnlyList<StripSegment> row, int x, int top)
    {
        foreach (var segment in row)
        {
            var size = Measure(context, font, segment.Text);
            TaskbarNative.SetTextColor(context, palette.ColorOf(segment.Tone));
            TaskbarNative.TextOut(context, x, top, segment.Text, segment.Text.Length);
            x += size.Width;
        }
    }
}
