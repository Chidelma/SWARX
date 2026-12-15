using System;
using H.NotifyIcon;
using Microsoft.UI;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media;

namespace Stats;

public sealed class TrayIconController : IDisposable
{
    private const string ToolTip = "Stats";
    private const string IconText = "S";
    private const string ToggleLabel = "Show or Hide Details";
    private const string QuitLabel = "Quit Stats";

    private readonly TaskbarIcon icon;

    private TrayIconController(TaskbarIcon icon)
    {
        this.icon = icon;
    }

    public static TrayIconController Create(OverviewWindow window)
    {
        var icon = new TaskbarIcon
        {
            ToolTipText = ToolTip,
            IconSource = CreateIconSource(),
            ContextMenuMode = ContextMenuMode.PopupMenu,
            NoLeftClickDelay = true,
            LeftClickCommand = new ActionCommand(window.Toggle),
            ContextFlyout = CreateMenu(window),
        };
        icon.ForceCreate(false);
        return new TrayIconController(icon);
    }

    public void Dispose() => icon.Dispose();

    private static GeneratedIconSource CreateIconSource() =>
        new()
        {
            Text = IconText,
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
