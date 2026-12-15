using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Automation.Peers;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media;
using Microsoft.UI.Xaml.Shapes;
using Stats.Kit;

namespace Stats;

public sealed class CoreBars : UserControl
{
    private const double BarHeight = 28;
    private const double Gap = 2;
    private const string BarBrushName = "AccentFillColorDefaultBrush";
    private const string TrackBrushName = "SubtleFillColorSecondaryBrush";
    private const string AccessibleName = "Use per core";
    private readonly ReadingModel model;
    private readonly Grid grid = new() { Height = BarHeight, ColumnSpacing = Gap };

    public CoreBars(ReadingModel model)
    {
        this.model = model;
        Content = grid;
        AutomationProperties.SetName(this, AccessibleName);
        model.PropertyChanged += (_, _) => Draw();
    }

    protected override AutomationPeer OnCreateAutomationPeer() => new FrameworkElementAutomationPeer(this);

    private static Brush BrushNamed(string name) => (Brush)Application.Current.Resources[name];

    private void Draw()
    {
        grid.Children.Clear();
        grid.ColumnDefinitions.Clear();
        var fractions = model.Presentation.CoreFractions;
        AutomationProperties.SetItemStatus(this, PercentList.Describe(fractions));
        for (var index = 0; index < fractions.Count; index++)
        {
            AddBar(index, fractions[index]);
        }
    }

    private void AddBar(int index, double fraction)
    {
        grid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        var track = new Rectangle { Fill = BrushNamed(TrackBrushName) };
        var bar = new Rectangle { Fill = BrushNamed(BarBrushName), VerticalAlignment = VerticalAlignment.Bottom, Height = BarHeight * fraction };
        Grid.SetColumn(track, index);
        Grid.SetColumn(bar, index);
        grid.Children.Add(track);
        grid.Children.Add(bar);
    }
}
