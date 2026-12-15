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
    private bool iconFlashing;

    private TrayIconController(TaskbarIcon icon)
    {
        this.icon = icon;
    }

    public static TrayIconController Create(OverviewWindow window, MeterList meters)
    {
        var icon = new TaskbarIcon
        {
            ToolTipText = meters.ToolTip,
            IconSource = CreateIconSource(MeterPresentation.Waiting.IconText, false),
            ContextMenuMode = ContextMenuMode.PopupMenu,
            NoLeftClickDelay = true,
            LeftClickCommand = new ActionCommand(window.Toggle),
            ContextFlyout = CreateMenu(window),
        };
        icon.ForceCreate(false);
        return new TrayIconController(icon);
    }

    public void ShowStatus(MeterList meters, bool flashOnJump)
    {
        icon.ToolTipText = meters.ToolTip;
        ReplaceIcon(meters.IconText, flashOnJump && meters.TrayJumped);
    }

    public void Dispose() => icon.Dispose();

    private void ReplaceIcon(string text, bool flashing)
    {
        if (text == iconText && flashing == iconFlashing)
        {
            return;
        }
        iconText = text;
        iconFlashing = flashing;
        icon.IconSource = CreateIconSource(text, flashing);
    }

    private static GeneratedIconSource CreateIconSource(string text, bool flashing) =>
        new()
        {
            Text = text,
            Foreground = new SolidColorBrush(Colors.White),
            Background = new SolidColorBrush(flashing ? Colors.DarkOrange : Colors.SteelBlue),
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
