using System;
using System.Collections.Generic;
using System.Linq;
using Microsoft.UI.Windowing;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Swarx.Kit;
using Swarx.Utils;
using Windows.Graphics;

namespace Swarx;

public sealed partial class SettingsWindow : Window
{
    private const double WidthInPixels = 420;
    private const double HeightInPixels = 560;
    private const string IconFile = @"Assets\swarx.ico";
    private readonly MeterList meters;
    private readonly TraySetting traySetting;
    private readonly List<ToggleSwitch> taskbarSwitches = [];

    public SettingsWindow(MeterList meters, TraySetting traySetting)
    {
        this.meters = meters;
        this.traySetting = traySetting;
        InitializeComponent();
        AppWindow.SetIcon(System.IO.Path.Combine(AppContext.BaseDirectory, IconFile));
        AppWindow.Closing += HideInsteadOfClosing;
        ConfigurePresenter();
        ConnectLaunchSwitch();
        AddTaskbarSwitches();
        ConnectTrayChoice();
    }

    public void ShowSettings()
    {
        ResizeToCenter();
        AppWindow.Show();
        Activate();
        ForegroundWindow.Bring(this);
    }

    public void UseTray(bool tray)
    {
        TraySection.Visibility = VisibleWhen(tray);
        TaskbarSection.Visibility = VisibleWhen(!tray);
    }

    private static Visibility VisibleWhen(bool shown) => shown ? Visibility.Visible : Visibility.Collapsed;

    private static void HideInsteadOfClosing(AppWindow sender, AppWindowClosingEventArgs args)
    {
        args.Cancel = true;
        sender.Hide();
    }

    private void ConfigurePresenter()
    {
        var presenter = OverlappedPresenter.Create();
        presenter.IsResizable = false;
        presenter.IsMaximizable = false;
        presenter.IsMinimizable = false;
        AppWindow.SetPresenter(presenter);
    }

    private void ConnectLaunchSwitch()
    {
        LaunchSwitch.IsOn = RunKeyLoginItem.IsEnabled();
        LaunchSwitch.Toggled += (_, _) => RunKeyLoginItem.SetEnabled(LaunchSwitch.IsOn);
    }

    private void AddTaskbarSwitches()
    {
        for (var index = 0; index < meters.BarMeters.Count; index++)
        {
            taskbarSwitches.Add(TaskbarSwitch(index));
        }
        taskbarSwitches.ForEach(TaskbarMeters.Children.Add);
        KeepOneShown();
    }

    private ToggleSwitch TaskbarSwitch(int index)
    {
        var meterSwitch = new ToggleSwitch { Header = meters.BarMeters[index].Title, IsOn = traySetting.IsShown(index) };
        meterSwitch.Toggled += (_, _) => ShowOnTaskbar(index, meterSwitch.IsOn);
        return meterSwitch;
    }

    private void ShowOnTaskbar(int index, bool shown)
    {
        traySetting.SetShown(index, shown);
        KeepOneShown();
    }

    private void KeepOneShown()
    {
        var lastOne = ShownCount() == 1;
        foreach (var meterSwitch in taskbarSwitches)
        {
            meterSwitch.IsEnabled = CanTurnOff(meterSwitch, lastOne);
        }
    }

    private static bool CanTurnOff(ToggleSwitch meterSwitch, bool lastOne) => !(lastOne && meterSwitch.IsOn);

    private int ShownCount() => taskbarSwitches.Count(meterSwitch => meterSwitch.IsOn);

    private void ConnectTrayChoice()
    {
        TrayChoice.ItemsSource = meters.BarMeters.Select(meter => meter.Title).ToList();
        TrayChoice.SelectedIndex = traySetting.SelectedIndex;
        TrayChoice.SelectionChanged += (_, _) => traySetting.Choose(TrayChoice.SelectedIndex);
        FlashSwitch.IsOn = traySetting.FlashOnJump;
        FlashSwitch.Toggled += (_, _) => traySetting.SetFlashOnJump(FlashSwitch.IsOn);
    }

    private void ResizeToCenter()
    {
        var scale = WindowDpi.ScaleOf(this);
        var workArea = DisplayArea.GetFromWindowId(AppWindow.Id, DisplayAreaFallback.Primary).WorkArea;
        var width = (int)(WidthInPixels * scale);
        var height = Math.Min((int)(HeightInPixels * scale), workArea.Height);
        AppWindow.MoveAndResize(new RectInt32(workArea.X + ((workArea.Width - width) / 2), workArea.Y + ((workArea.Height - height) / 2), width, height));
    }
}
