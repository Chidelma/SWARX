using System;
using H.NotifyIcon;
using Microsoft.UI;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media;
using Stats.Kit;

namespace Stats;

public sealed class TrayIconController : IDisposable
{
    private const string ToggleLabel = "Show or Hide Details";
    private const string QuitLabel = "Quit Stats";

    private readonly TaskbarIcon icon;
    private string iconText = MeterPresentation.Waiting.IconText;

    private TrayIconController(TaskbarIcon icon)
    {
        this.icon = icon;
    }

    public static TrayIconController Create(OverviewWindow window)
    {
        var icon = new TaskbarIcon
        {
            ToolTipText = StatusText.ToolTip(MeterPresentation.Waiting, MeterPresentation.Waiting, MeterPresentation.Waiting),
            IconSource = CreateIconSource(MeterPresentation.Waiting.IconText),
            ContextMenuMode = ContextMenuMode.PopupMenu,
            NoLeftClickDelay = true,
            LeftClickCommand = new ActionCommand(window.Toggle),
            ContextFlyout = CreateMenu(window),
        };
        icon.ForceCreate(false);
        return new TrayIconController(icon);
    }

    public void ShowStatus(MeterPresentation cpu, MeterPresentation memory, MeterPresentation network)
    {
        icon.ToolTipText = StatusText.ToolTip(cpu, memory, network);
        ReplaceIconText(cpu.IconText);
    }

    public void Dispose() => icon.Dispose();

    private void ReplaceIconText(string text)
    {
        if (text == iconText)
        {
            return;
        }
        iconText = text;
        icon.IconSource = CreateIconSource(text);
    }

    private static GeneratedIconSource CreateIconSource(string text) =>
        new()
        {
            Text = text,
            Foreground = new SolidColorBrush(Colors.White),
            Background = new SolidColorBrush(Colors.SteelBlue),
            FontWeight = Microsoft.UI.Text.FontWeights.Bold,
        };

    private static MenuFlyout CreateMenu(OverviewWindow window)
    {
        var menu = new MenuFlyout();
        menu.Items.Add(new MenuFlyoutItem { Text = ToggleLabel, Command = new ActionCommand(window.Toggle) });
        menu.Items.Add(new MenuFlyoutSeparator());
        menu.Items.Add(new MenuFlyoutItem { Text = QuitLabel, Command = new ActionCommand(Application.Current.Exit) });
        return menu;
    }
}
