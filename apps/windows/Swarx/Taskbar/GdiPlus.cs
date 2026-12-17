using System.Runtime.InteropServices;

namespace Swarx.Taskbar;

public static partial class GdiPlus
{
    private const string Library = "gdiplus.dll";

    [LibraryImport(Library, EntryPoint = "GdiplusStartup")]
    public static partial int Startup(out nint token, in GdiPlusStartInput input, nint output);

    [LibraryImport(Library, EntryPoint = "GdipCreateFromHDC")]
    public static partial int CreateFromContext(nint context, out nint graphics);

    [LibraryImport(Library, EntryPoint = "GdipDeleteGraphics")]
    public static partial int DeleteGraphics(nint graphics);

    [LibraryImport(Library, EntryPoint = "GdipSetSmoothingMode")]
    public static partial int SetSmoothingMode(nint graphics, int mode);

    [LibraryImport(Library, EntryPoint = "GdipSetPixelOffsetMode")]
    public static partial int SetPixelOffsetMode(nint graphics, int mode);

    [LibraryImport(Library, EntryPoint = "GdipCreatePen1")]
    public static partial int CreatePen(uint color, float width, int unit, out nint pen);

    [LibraryImport(Library, EntryPoint = "GdipSetPenLineCap197819")]
    public static partial int SetPenLineCap(nint pen, int startCap, int endCap, int dashCap);

    [LibraryImport(Library, EntryPoint = "GdipSetPenLineJoin")]
    public static partial int SetPenLineJoin(nint pen, int lineJoin);

    [LibraryImport(Library, EntryPoint = "GdipDeletePen")]
    public static partial int DeletePen(nint pen);

    [LibraryImport(Library, EntryPoint = "GdipCreateSolidFill")]
    public static partial int CreateSolidFill(uint color, out nint brush);

    [LibraryImport(Library, EntryPoint = "GdipDeleteBrush")]
    public static partial int DeleteBrush(nint brush);

    [LibraryImport(Library, EntryPoint = "GdipDrawLine")]
    public static partial int DrawLine(nint graphics, nint pen, float startX, float startY, float endX, float endY);

    [LibraryImport(Library, EntryPoint = "GdipDrawEllipse")]
    public static partial int DrawEllipse(nint graphics, nint pen, float left, float top, float width, float height);

    [LibraryImport(Library, EntryPoint = "GdipFillEllipse")]
    public static partial int FillEllipse(nint graphics, nint brush, float left, float top, float width, float height);

    [LibraryImport(Library, EntryPoint = "GdipCreatePath")]
    public static partial int CreatePath(int fillMode, out nint path);

    [LibraryImport(Library, EntryPoint = "GdipAddPathArc")]
    public static partial int AddPathArc(nint path, float left, float top, float width, float height, float startAngle, float sweepAngle);

    [LibraryImport(Library, EntryPoint = "GdipClosePathFigure")]
    public static partial int ClosePathFigure(nint path);

    [LibraryImport(Library, EntryPoint = "GdipDrawPath")]
    public static partial int DrawPath(nint graphics, nint pen, nint path);

    [LibraryImport(Library, EntryPoint = "GdipDeletePath")]
    public static partial int DeletePath(nint path);
}
