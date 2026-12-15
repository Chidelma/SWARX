using System;
using System.Linq;
using Microsoft.UI.Windowing;
using Microsoft.UI.Xaml;
using Stats.Kit;
using Stats.Utils;
using Windows.Graphics;

namespace Stats;

public sealed partial class OverviewWindow : Window
{
    private const double WidthInPixels = 360;
    private const double BaseHeightInPixels = 360;
    private const double SectionHeightInPixels = 180;
    private const double DeviceSectionHeightInPixels = 100;
    private const double ScreenMarginInPixels = 48;

    public OverviewWindow(OverviewPresentation presentation, MeterList meters, DeviceListModel devices, TraySetting traySetting)
    {
        Presentation = presentation;
        InitializeComponent();
        AddSections(meters);
        DevicesHost.Child = new DeviceListSection(devices);
        ConnectLaunchSwitch();
        ConnectTrayChoice(meters, traySetting);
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

    private void ConnectLaunchSwitch()
    {
        LaunchSwitch.IsOn = RunKeyLoginItem.IsEnabled();
        LaunchSwitch.Toggled += (_, _) => RunKeyLoginItem.SetEnabled(LaunchSwitch.IsOn);
    }

    private void ConnectTrayChoice(MeterList meters, TraySetting traySetting)
    {
        TrayChoice.ItemsSource = meters.Meters.Select(meter => meter.Title).ToList();
        TrayChoice.SelectedIndex = traySetting.SelectedIndex;
        TrayChoice.SelectionChanged += (_, _) => traySetting.Choose(TrayChoice.SelectedIndex);
        FlashSwitch.IsOn = traySetting.FlashOnJump;
        FlashSwitch.Toggled += (_, _) => traySetting.SetFlashOnJump(FlashSwitch.IsOn);
    }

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
        var wanted = BaseHeightInPixels + (SectionHeightInPixels * sectionCount) + DeviceSectionHeightInPixels;
        var workArea = DisplayArea.GetFromWindowId(AppWindow.Id, DisplayAreaFallback.Primary).WorkArea;
        var height = Math.Min((int)(wanted * scale), workArea.Height - (int)(ScreenMarginInPixels * scale));
        var top = workArea.Y + ((workArea.Height - height) / 2);
        AppWindow.MoveAndResize(new RectInt32(AppWindow.Position.X, top, (int)(WidthInPixels * scale), height));
    }
}
