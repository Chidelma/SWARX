using System;
using System.Diagnostics;
using Microsoft.UI.Windowing;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Swarx.Kit;
using Swarx.Utils;
using Windows.Graphics;
using WinRT.Interop;

namespace Swarx;

public sealed partial class OverviewWindow : Window
{
    private const double WidthInPixels = 680;
    private const double BaseHeightInPixels = 170;
    private const double RowHeightInPixels = 200;
    private const int ColumnCount = 2;
    private const double ScreenMarginInPixels = 48;
    private const double PopupMarginInPixels = 12;
    private static readonly TimeSpan ReopenGuard = TimeSpan.FromMilliseconds(400);
    private readonly Stopwatch sinceAutoHide = new();
    private OverlappedPresenter? presenter;
    private bool pinned;
    private readonly FocusWatch focusWatch;
    private readonly Action openSettings;
    private const string IconFile = @"Assets\swarx.ico";

    public OverviewWindow(OverviewPresentation presentation, MeterList meters, Action openSettings)
    {
        Presentation = presentation;
        this.openSettings = openSettings;
        InitializeComponent();
        AddSections(meters);
        AppWindow.Closing += HideInsteadOfClosing;
        focusWatch = new FocusWatch(WindowNative.GetWindowHandle(this), HideAfterLeaving);
        AppWindow.IsShownInSwitchers = false;
        AppWindow.SetIcon(System.IO.Path.Combine(AppContext.BaseDirectory, IconFile));
        ConfigurePresenter();
        ResizeForDisplay(meters.Meters.Count);
    }

    public OverviewPresentation Presentation { get; }

    public string ComputerName => Environment.MachineName;

    public void Toggle() => ToggleVisibility();

    public void ShowOverview()
    {
        PlaceAboveTaskbar();
        AppWindow.Show();
        Activate();
        ForegroundWindow.Bring(this);
        focusWatch.Start();
    }

    public void UseAsNormalWindow()
    {
        pinned = true;
        AppWindow.Closing -= HideInsteadOfClosing;
        AppWindow.IsShownInSwitchers = true;
        presenter?.SetBorderAndTitleBar(true, true);
    }

    private void ToggleVisibility()
    {
        if (AppWindow.IsVisible)
        {
            focusWatch.Stop();
            AppWindow.Hide();
            return;
        }
        ShowUnlessJustHidden();
    }

    private void ShowUnlessJustHidden()
    {
        if (sinceAutoHide.IsRunning && sinceAutoHide.Elapsed < ReopenGuard)
        {
            return;
        }
        ShowOverview();
    }

    private void HideAfterLeaving()
    {
        if (pinned)
        {
            return;
        }
        AppWindow.Hide();
        sinceAutoHide.Restart();
    }

    private void PlaceAboveTaskbar()
    {
        var workArea = DisplayArea.GetFromWindowId(AppWindow.Id, DisplayAreaFallback.Primary).WorkArea;
        var margin = (int)(PopupMarginInPixels * WindowDpi.ScaleOf(this));
        var size = AppWindow.Size;
        AppWindow.Move(new PointInt32(workArea.X + workArea.Width - size.Width - margin, workArea.Y + workArea.Height - size.Height - margin));
    }

    private void HideInsteadOfClosing(AppWindow sender, AppWindowClosingEventArgs args)
    {
        args.Cancel = true;
        sender.Hide();
    }

    private void OnQuitClicked(object sender, RoutedEventArgs args) => Application.Current.Exit();

    private void OnSettingsClicked(object sender, RoutedEventArgs args)
    {
        HideAfterLeaving();
        openSettings();
    }

    private void ConfigurePresenter()
    {
        presenter = OverlappedPresenter.Create();
        presenter.IsResizable = false;
        presenter.IsMaximizable = false;
        presenter.IsMinimizable = false;
        presenter.IsAlwaysOnTop = true;
        presenter.SetBorderAndTitleBar(true, false);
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
        AppWindow.Resize(new SizeInt32((int)(WidthInPixels * scale), height));
    }
}
