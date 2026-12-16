using System.Collections.Generic;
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
    private const double FillOpacity = 0.45;
    private readonly ReadingModel model;
    private readonly Polygon area = new() { Opacity = FillOpacity };
    private readonly Polygon secondArea = new() { Opacity = FillOpacity, Fill = SeriesBrushes.Upload };

    public HistoryGraph(ReadingModel model)
    {
        this.model = model;
        Content = new Grid { Children = { area, secondArea } };
        AutomationProperties.SetAccessibilityView(this, AccessibilityView.Raw);
        model.PropertyChanged += (_, _) => Draw();
        SizeChanged += (_, _) => Draw();
    }

    private void Draw()
    {
        area.Fill = FirstBrush();
        area.Points = ScreenPoints(model.GraphPoints);
        secondArea.Points = ScreenPoints(model.SecondGraphPoints);
    }

    private Brush FirstBrush() => model.Presentation.ShowsSeries ? SeriesBrushes.Download : LevelBrushes.Graph(model.Presentation.Level);

    private PointCollection ScreenPoints(IEnumerable<GraphCoordinate> coordinates)
    {
        var points = new PointCollection();
        foreach (var point in coordinates.Select(ToScreenPoint))
        {
            points.Add(point);
        }
        return points;
    }

    private Point ToScreenPoint(GraphCoordinate coordinate) => new(coordinate.X * ActualWidth, coordinate.Y * ActualHeight);
}
