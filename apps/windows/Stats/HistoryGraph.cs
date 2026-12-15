using System.Linq;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Automation.Peers;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media;
using Microsoft.UI.Xaml.Shapes;
using Stats.Bridge;
using Stats.Kit;
using Windows.Foundation;

namespace Stats;

public sealed class HistoryGraph : UserControl
{
    private const string FillBrushName = "AccentFillColorDefaultBrush";
    private const double FillOpacity = 0.45;
    private readonly ReadingModel model;
    private readonly Polygon area = new() { Opacity = FillOpacity };

    public HistoryGraph(ReadingModel model)
    {
        this.model = model;
        area.Fill = (Brush)Application.Current.Resources[FillBrushName];
        Content = area;
        AutomationProperties.SetAccessibilityView(this, AccessibilityView.Raw);
        model.PropertyChanged += (_, _) => Draw();
        SizeChanged += (_, _) => Draw();
    }

    private void Draw()
    {
        var points = new PointCollection();
        foreach (var point in model.GraphPoints.Select(ToScreenPoint))
        {
            points.Add(point);
        }
        area.Points = points;
    }

    private Point ToScreenPoint(GraphCoordinate coordinate) => new(coordinate.X * ActualWidth, coordinate.Y * ActualHeight);
}
