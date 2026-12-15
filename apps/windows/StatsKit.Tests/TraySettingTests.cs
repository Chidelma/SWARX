using System;
using System.IO;
using Microsoft.VisualStudio.TestTools.UnitTesting;
using Stats.Bridge;

namespace Stats.Kit.Tests;

[TestClass]
public sealed class TraySettingTests
{
    private static MeterList Meters() => new(
    [
        new("CPU", "User", "System", new ReadingModel(() => new MeterPresentation("10%", "", "", 0.1, string.Empty))),
        new("GPU", "Memory", "Peak", new ReadingModel(() => new MeterPresentation("20%", "", "", 0.2, string.Empty))),
        new("Memory", "Used", "Pressure", new ReadingModel(() => new MeterPresentation("30%", "", "", 0.3, string.Empty))),
        new("Network", "Interface", "Activity", new ReadingModel(() => new MeterPresentation("40%", "", "", 0.4, string.Empty))),
    ]);

    private static string TemporaryPath() => Path.Combine(Path.GetTempPath(), $"stats-settings-{Guid.NewGuid()}", "settings.txt");

    [TestMethod]
    public void ShowsTheCpuInTheTrayAtFirst()
    {
        using var store = new SettingsStore(TemporaryPath());
        var setting = new TraySetting(store, Meters());
        Assert.AreEqual(0, setting.SelectedIndex);
    }

    [TestMethod]
    public void ShowsAndRemembersTheChosenMeter()
    {
        var path = TemporaryPath();
        var meters = Meters();
        meters.Refresh();
        using var store = new SettingsStore(path);
        new TraySetting(store, meters).Choose(3);
        Assert.AreEqual("40", meters.IconText);
        using var reloaded = new SettingsStore(path);
        Assert.AreEqual(MeterChoice.Network, reloaded.Load().TrayMeter);
    }

    [TestMethod]
    public void RemembersTheFlashChoice()
    {
        var path = TemporaryPath();
        using var store = new SettingsStore(path);
        var setting = new TraySetting(store, Meters());
        Assert.IsTrue(setting.FlashOnJump);
        setting.SetFlashOnJump(false);
        using var reloaded = new SettingsStore(path);
        Assert.IsFalse(new TraySetting(reloaded, Meters()).FlashOnJump);
    }

    [TestMethod]
    public void TellsWhenTheTrayMeterJumped()
    {
        var fractions = new System.Collections.Generic.Queue<double>([0.1, 0.8]);
        var meters = new MeterList([new("CPU", "User", "System", new ReadingModel(() => new MeterPresentation("x", "", "", fractions.Dequeue(), string.Empty)))]);
        meters.Refresh();
        Assert.IsFalse(meters.TrayJumped);
        meters.Refresh();
        Assert.IsTrue(meters.TrayJumped);
    }
}
