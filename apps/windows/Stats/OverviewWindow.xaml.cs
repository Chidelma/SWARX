using Microsoft.UI.Windowing;
using Microsoft.UI.Xaml;
using Stats.Kit;
using Stats.Utils;
using Windows.Graphics;

namespace Stats;

public sealed partial class OverviewWindow : Window
{
    private const double WidthInPixels = 360;
    private const double BaseHeightInPixels = 130;
    private const double SectionHeightInPixels = 140;

    public OverviewWindow(OverviewPresentation presentation, MeterList meters)
    {
        Presentation = presentation;
        InitializeComponent();
        AddSections(meters);
        AppWindow.Closing += HideInsteadOfClosing;
        ConfigurePresenter();
        ResizeForDisplay(meters.Meters.Count);
    }

    public OverviewPresentation Presentation { get; }


    public void Toggle() => ToggleVisibility();

    public void ShowOverview()
    {
        AppWindow.Show();
        Activate();
    }

    public void ExitOnClose() => AppWindow.Closing -= HideInsteadOfClosing;

    private void ToggleVisibility()
    {
        if (AppWindow.IsVisible)
        {
            AppWindow.Hide();
            return;
        }
        ShowOverview();
    }

    private void HideInsteadOfClosing(AppWindow sender, AppWindowClosingEventArgs args)
    {
        args.Cancel = true;
        sender.Hide();
    }

    private void OnQuitClicked(object sender, RoutedEventArgs args) => Application.Current.Exit();

    private void ConfigurePresenter()
    {
        var presenter = OverlappedPresenter.Create();
        presenter.IsResizable = false;
        presenter.IsMaximizable = false;
        presenter.IsMinimizable = false;
        AppWindow.SetPresenter(presenter);
    }

    private void AddSections(MeterList meters)
    {
        foreach (var meter in meters.Meters)
        {
            MetersHost.Children.Add(new MeterSection(meter.Title, meter.FirstDetailName, meter.SecondDetailName, meter.Model));
        }
    }

    private void ResizeForDisplay(int sectionCount)
    {
        var scale = WindowDpi.ScaleOf(this);
        var height = BaseHeightInPixels + (SectionHeightInPixels * sectionCount);
        AppWindow.Resize(new SizeInt32((int)(WidthInPixels * scale), (int)(height * scale)));
    }
}
