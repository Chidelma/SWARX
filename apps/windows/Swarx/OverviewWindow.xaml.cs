using System;
using System.Linq;
using Microsoft.UI.Windowing;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Swarx.Kit;
using Swarx.Utils;
using Windows.Graphics;

namespace Swarx;

public sealed partial class OverviewWindow : Window
{
    private const double WidthInPixels = 680;
    private const double BaseHeightInPixels = 260;
    private const double RowHeightInPixels = 200;
    private const int ColumnCount = 2;
    private const double ScreenMarginInPixels = 48;
    private const string IconFile = @"Assets\swarx.ico";

    public OverviewWindow(OverviewPresentation presentation, MeterList meters, DeviceListModel devices, TraySetting traySetting)
    {
        Presentation = presentation;
        InitializeComponent();
        AddSections(meters);
        DevicesHost.Child = new DeviceListSection(devices);
        ConnectLaunchSwitch();
        ConnectTrayChoice(meters, traySetting);
        AppWindow.Closing += HideInsteadOfClosing;
        AppWindow.SetIcon(System.IO.Path.Combine(AppContext.BaseDirectory, IconFile));
        ConfigurePresenter();
        ResizeForDisplay(meters.Meters.Count);
    }

    public OverviewPresentation Presentation { get; }

    public string ComputerName => Environment.MachineName;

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
        TrayChoice.ItemsSource = meters.BarMeters.Select(meter => meter.Title).ToList();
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
        for (var index = 0; index < meters.Meters.Count; index++)
        {
            MetersHost.Children.Add(PlacedSection(meters.Meters[index], index));
        }
    }

    private MeterSection PlacedSection(MeterDefinition meter, int index)
    {
        var section = new MeterSection(meter.Title, [meter.FirstDetailName, meter.SecondDetailName, meter.ThirdDetailName], meter.Model);
        AddRowFor(index);
        Grid.SetRow(section, index / ColumnCount);
        Grid.SetColumn(section, index % ColumnCount);
        return section;
    }

    private void AddRowFor(int index)
    {
        if (index % ColumnCount == 0)
        {
            MetersHost.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        }
    }

    private void ResizeForDisplay(int sectionCount)
    {
        var scale = WindowDpi.ScaleOf(this);
        var rows = (sectionCount + ColumnCount - 1) / ColumnCount;
        var wanted = BaseHeightInPixels + (RowHeightInPixels * rows);
        var workArea = DisplayArea.GetFromWindowId(AppWindow.Id, DisplayAreaFallback.Primary).WorkArea;
        var height = Math.Min((int)(wanted * scale), workArea.Height - (int)(ScreenMarginInPixels * scale));
        var top = workArea.Y + ((workArea.Height - height) / 2);
        AppWindow.MoveAndResize(new RectInt32(AppWindow.Position.X, top, (int)(WidthInPixels * scale), height));
    }
}
