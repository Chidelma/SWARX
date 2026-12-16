using Microsoft.VisualStudio.TestTools.UnitTesting;
using Swarx.Bridge;

namespace Swarx.Kit.Tests;

[TestClass]
public sealed class DeviceListPresentationTests
{
    [TestMethod]
    public void ListsEachDeviceWithItsPercent()
    {
        var list = new DeviceBatteryList("1 device", [new DeviceBatteryItem("Keyboard", "81%", 0.81)], string.Empty);
        var presentation = DeviceListPresentation.FromList(list);
        Assert.AreEqual("1 device", presentation.HeadlineText);
        Assert.AreEqual(new DeviceRow("Keyboard", "81%"), presentation.Rows[0]);
        Assert.IsFalse(presentation.ShowsMessage);
    }

    [TestMethod]
    public void AListWithDevicesIsShown()
    {
        var list = new DeviceBatteryList("1 device", [new DeviceBatteryItem("Keyboard", "81%", 0.81)], string.Empty);
        Assert.IsTrue(DeviceListPresentation.FromList(list).HasDevices);
    }

    [TestMethod]
    public void AnEmptyListIsHidden()
    {
        var list = new DeviceBatteryList("None", [], "No connected device reports a battery");
        Assert.IsFalse(DeviceListPresentation.FromList(list).HasDevices);
    }

    [TestMethod]
    public void ShowsWhyTheListFailed()
    {
        var model = new DeviceListModel(() => throw new BridgeException.Probe("no access"));
        model.Refresh();
        Assert.AreEqual("no access", model.Presentation.Message);
        Assert.AreEqual(0, model.Presentation.Rows.Count);
    }

    [TestMethod]
    public void ListsTheDevicesOfThisComputer()
    {
        using var monitor = new DeviceBatteryMonitor();
        var model = new DeviceListModel(() => DeviceListPresentation.FromList(monitor.ReadList()));
        model.Refresh();
        Assert.AreEqual(model.Presentation.Rows.Count == 0, model.Presentation.ShowsMessage, model.Presentation.Message);
    }
}
