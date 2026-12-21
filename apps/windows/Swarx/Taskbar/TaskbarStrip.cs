using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Linq;
using Swarx.Kit;
using Swarx.Utils;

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
    private const uint ColorKey = 1;
    private const uint PlaceFlags = 0x0010 | 0x0040;
    private const uint PaintMessage = 0x000F;
    private const int TransparentText = 1;
    private const uint SmoothText = 4;
    private const uint DefaultCharacters = 1;
    private const int NormalWeight = 400;
    private readonly TaskbarClickLayer clickLayer;
    private readonly WindowProcedure procedure;
    private readonly TaskbarButtons buttons = new();
    private IReadOnlyList<StripColumn> columns = [];
    private StripFit fit = new(0, 0, 0);
    private TaskbarPalette palette = TaskbarPalette.ForCurrentTheme();
    private nint window;
    private nint font;
    private double scale = 1;
    private nint background;

    public TaskbarStrip(Action clicked)
    {
        clickLayer = new TaskbarClickLayer(clicked);
        procedure = HandleMessage;
        TaskbarChildWindow.Register(ClassName, procedure, 0);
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
        var created = TaskbarChildWindow.Create(taskbar, ClassName);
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
        var area = new NativeRect { Left = right - bar.Left - width, Top = 0, Right = right - bar.Left, Bottom = bar.Bottom - bar.Top };
        TaskbarNative.SetWindowPos(window, 0, area.Left, area.Top, width, area.Bottom, PlaceFlags);
        clickLayer.Cover(taskbar, area);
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
        LeadWidth(context, column) + Scaled(IconGap) + ValuesWidth(context, column);

    private int LeadWidth(nint context, StripColumn column) =>
        Math.Max(Scaled(IconSize), RowWidth(context, column.UnderIcon));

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
        if (message != PaintMessage)
        {
            return TaskbarNative.DefaultProcedure(target, message, wordParameter, longParameter);
        }
        Paint(target);
        return 0;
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
        DrawLead(context, column, x, height);
        DrawValues(context, column, x + LeadWidth(context, column) + Scaled(IconGap), height);
    }

    private void DrawLead(nint context, StripColumn column, int x, int height)
    {
        if (column.UnderIcon.Count == 0)
        {
            DrawIcon(context, column.Icon, new NativeRect { Left = x, Top = (height - Scaled(IconSize)) / 2, Right = x + Scaled(IconSize) });
            return;
        }
        var lead = LeadWidth(context, column);
        var size = RowHeight(context);
        var top = (height - (size * 2) - Scaled(RowGap)) / 2;
        var left = x + ((lead - size) / 2);
        DrawIcon(context, column.Icon, new NativeRect { Left = left, Top = top, Right = left + size });
        DrawRow(context, column.UnderIcon, x + ((lead - RowWidth(context, column.UnderIcon)) / 2), top + size + Scaled(RowGap));
    }

    private void DrawIcon(nint context, IReadOnlyList<IconShape> icon, NativeRect area) =>
        IconPainter.Draw(context, icon, new IconPlacement(area.Left, area.Top, (double)(area.Right - area.Left) / MeterIcon.GridSize), palette.ColorOf(StripTone.Label));

    private int RowHeight(nint context) => Measure(context, font, FontName).Height;

    private void DrawValues(nint context, StripColumn column, int x, int height)
    {
        var rowHeight = RowHeight(context);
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
