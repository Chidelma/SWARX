using Microsoft.UI.Windowing;
using Microsoft.UI.Xaml;
using Stats.Kit;
using Stats.Utils;
using Windows.Graphics;

namespace Stats;

public sealed partial class OverviewWindow : Window
{
    private const double WidthInPixels = 360;
    private const double HeightInPixels = 610;

    public OverviewWindow(OverviewPresentation presentation, ReadingModel cpu, ReadingModel memory, ReadingModel network)
    {
        Presentation = presentation;
        InitializeComponent();
        CpuHost.Child = new MeterSection("CPU", "User", "System", cpu);
        MemoryHost.Child = new MeterSection("Memory", "Used", "Available", memory);
        NetworkHost.Child = new MeterSection("Network", "Download", "Upload", network);
        AppWindow.Closing += HideInsteadOfClosing;
        ConfigurePresenter();
        ResizeForDisplay();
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

    private void ResizeForDisplay()
    {
        var scale = WindowDpi.ScaleOf(this);
        AppWindow.Resize(new SizeInt32((int)(WidthInPixels * scale), (int)(HeightInPixels * scale)));
    }
}
