namespace Swarx.Taskbar;

public readonly record struct IconCanvas(nint Graphics, nint Pen, nint Brush, IconPlacement Placement)
{
    public float X(double gridValue) => (float)(Placement.Left + (gridValue * Placement.Scale));

    public float Y(double gridValue) => (float)(Placement.Top + (gridValue * Placement.Scale));

    public float Length(double gridValue) => (float)(gridValue * Placement.Scale);
}
