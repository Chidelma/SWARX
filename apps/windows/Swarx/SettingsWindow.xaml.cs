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
    private const double HeightInPixels = 720;
    private const string IconFile = @"Assets\swarx.ico";
    private readonly MeterList meters;
    private readonly TraySetting traySetting;
    private readonly UpdateModel updates;
    private readonly List<ToggleSwitch> taskbarSwitches = [];

    public SettingsWindow(MeterList meters, TraySetting traySetting, UpdateModel updates)
    {
        this.meters = meters;
        this.traySetting = traySetting;
        this.updates = updates;
        InitializeComponent();
        AppWindow.SetIcon(System.IO.Path.Combine(AppContext.BaseDirectory, IconFile));
        AppWindow.Closing += HideInsteadOfClosing;
        ConfigurePresenter();
        ConnectLaunchSwitch();
        AddTaskbarSwitches();
        ConnectTrayChoice();
        ConnectUpdates();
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

    private void ConnectUpdates()
    {
        UpdateSwitch.IsOn = traySetting.CheckUpdates;
        UpdateSwitch.Toggled += (_, _) => CheckDaily(UpdateSwitch.IsOn);
        CheckButton.Click += async (_, _) => await updates.CheckAsync();
        InstallButton.Click += async (_, _) => await updates.InstallAsync();
        updates.Changed += (_, _) => ShowUpdateState(updates.State);
        ShowUpdateState(updates.State);
    }

    private void CheckDaily(bool enabled)
    {
        traySetting.SetCheckUpdates(enabled);
        updates.SetDaily(enabled);
    }

    private void ShowUpdateState(UpdateState state)
    {
        UpdateStatus.Text = state.Text;
        UpdateStatus.Visibility = VisibleWhen(state.Text.Length > 0);
        CheckButton.IsEnabled = !state.IsBusy;
        InstallButton.Visibility = VisibleWhen(state.Offer is not null);
        InstallButton.Content = SwarxText.UpdateTo(state.Offer?.latestText ?? string.Empty);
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
