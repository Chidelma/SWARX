using System.Collections.Generic;
using Swarx.Kit;

namespace Swarx.Taskbar;

public static class IconPainter
{
    private const uint GdiPlusVersion = 1;
    private const int AntiAlias = 4;
    private const int HalfPixelOffset = 4;
    private const int PixelUnit = 2;
    private const int RoundCap = 2;
    private const int FlatCap = 0;
    private const int RoundJoin = 2;
    private const int AlternateFill = 0;
    private const uint Opaque = 0xFF000000;
    private const int ByteBits = 8;
    private const uint ByteMask = 0xFF;
    private const float LeftAngle = 180;
    private const float TopAngle = 270;
    private const float RightAngle = 0;
    private const float BottomAngle = 90;
    private const float QuarterTurn = 90;

    static IconPainter()
    {
        GdiPlus.Startup(out _, new GdiPlusStartInput { Version = GdiPlusVersion }, 0);
    }

    public static void Draw(nint context, IReadOnlyList<IconShape> shapes, IconPlacement placement, uint color)
    {
        GdiPlus.CreateFromContext(context, out var graphics);
        GdiPlus.SetSmoothingMode(graphics, AntiAlias);
        GdiPlus.SetPixelOffsetMode(graphics, HalfPixelOffset);
        var pen = RoundPen(Argb(color), (float)(MeterIcon.StrokeWidth * placement.Scale));
        GdiPlus.CreateSolidFill(Argb(color), out var brush);
        DrawAll(new IconCanvas(graphics, pen, brush, placement), shapes);
        GdiPlus.DeleteBrush(brush);
        GdiPlus.DeletePen(pen);
        GdiPlus.DeleteGraphics(graphics);
    }

    private static nint RoundPen(uint color, float width)
    {
        GdiPlus.CreatePen(color, width, PixelUnit, out var pen);
        GdiPlus.SetPenLineCap(pen, RoundCap, RoundCap, FlatCap);
        GdiPlus.SetPenLineJoin(pen, RoundJoin);
        return pen;
    }

    private static void DrawAll(IconCanvas canvas, IReadOnlyList<IconShape> shapes)
    {
        foreach (var shape in shapes)
        {
            DrawShape(canvas, shape);
        }
    }

    private static void DrawShape(IconCanvas canvas, IconShape shape)
    {
        switch (shape.Kind)
        {
            case IconShapeKind.Box:
                DrawBox(canvas, shape);
                break;
            case IconShapeKind.Line:
                GdiPlus.DrawLine(canvas.Graphics, canvas.Pen, canvas.X(shape.Left), canvas.Y(shape.Top), canvas.X(shape.Right), canvas.Y(shape.Bottom));
                break;
            case IconShapeKind.Circle:
                GdiPlus.DrawEllipse(canvas.Graphics, canvas.Pen, canvas.X(shape.Left), canvas.Y(shape.Top), canvas.Length(shape.Right - shape.Left), canvas.Length(shape.Bottom - shape.Top));
                break;
            case IconShapeKind.Dot:
                GdiPlus.FillEllipse(canvas.Graphics, canvas.Brush, canvas.X(shape.Left), canvas.Y(shape.Top), canvas.Length(shape.Right - shape.Left), canvas.Length(shape.Bottom - shape.Top));
                break;
        }
    }

    private static void DrawBox(IconCanvas canvas, IconShape shape)
    {
        var left = canvas.X(shape.Left);
        var top = canvas.Y(shape.Top);
        var right = canvas.X(shape.Right);
        var bottom = canvas.Y(shape.Bottom);
        var corner = canvas.Length(shape.Radius * 2);
        GdiPlus.CreatePath(AlternateFill, out var path);
        GdiPlus.AddPathArc(path, left, top, corner, corner, LeftAngle, QuarterTurn);
        GdiPlus.AddPathArc(path, right - corner, top, corner, corner, TopAngle, QuarterTurn);
        GdiPlus.AddPathArc(path, right - corner, bottom - corner, corner, corner, RightAngle, QuarterTurn);
        GdiPlus.AddPathArc(path, left, bottom - corner, corner, corner, BottomAngle, QuarterTurn);
        GdiPlus.ClosePathFigure(path);
        GdiPlus.DrawPath(canvas.Graphics, canvas.Pen, path);
        GdiPlus.DeletePath(path);
    }

    private static uint Argb(uint colorReference)
    {
        var red = colorReference & ByteMask;
        var green = (colorReference >> ByteBits) & ByteMask;
        var blue = (colorReference >> (ByteBits * 2)) & ByteMask;
        return Opaque | (red << (ByteBits * 2)) | (green << ByteBits) | blue;
    }
}
