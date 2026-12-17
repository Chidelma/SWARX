namespace Swarx.Kit;

public sealed record IconShape(IconShapeKind Kind, double Left, double Top, double Right, double Bottom, double Radius = 0)
{
    public static IconShape Box(double left, double top, double right, double bottom, double radius) => new(IconShapeKind.Box, left, top, right, bottom, radius);

    public static IconShape Line(double startX, double startY, double endX, double endY) => new(IconShapeKind.Line, startX, startY, endX, endY);

    public static IconShape Circle(double left, double top, double right, double bottom) => new(IconShapeKind.Circle, left, top, right, bottom);

    public static IconShape Dot(double left, double top, double right, double bottom) => new(IconShapeKind.Dot, left, top, right, bottom);
}
