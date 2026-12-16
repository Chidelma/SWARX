using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media;
using Swarx.Bridge;
using Swarx.Kit;

namespace Swarx;

public sealed partial class MeterSection : UserControl
{
    public MeterSection(string title, string[] detailNames, ReadingModel model)
    {
        Title = title;
        FirstName = detailNames[0];
        SecondName = detailNames[1];
        ThirdName = detailNames[2];
        Model = model;
        InitializeComponent();
        GraphHost.Child = new HistoryGraph(model);
        CoresHost.Child = new CoreBars(model);
    }

    public string Title { get; }

    public string BarName => SwarxText.MeterUse(Title);

    public string NowText => SwarxText.Now;

    public string FirstName { get; }

    public string SecondName { get; }

    public string ThirdName { get; }

    public bool ShowsThirdRow => ThirdName.Length > 0;

    public ReadingModel Model { get; }

    public Brush ValueBrush(MeterLevel level) => LevelBrushes.Text(level);

    public Brush FirstSeriesBrush => SeriesBrushes.First;

    public Brush SecondSeriesBrush => SeriesBrushes.Second;
}
