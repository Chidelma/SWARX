using Microsoft.VisualStudio.TestTools.UnitTesting;
using Stats.Bridge;

namespace Stats.Kit.Tests;

[TestClass]
public sealed class MeterPresentationTests
{
    [TestMethod]
    public void CpuDetailsAreUserThenSystem()
    {
        var presentation = MeterPresentation.FromCpu(new CpuLoad("37%", "25%", "12%", 0.37, [0.5, 0.25]));
        Assert.AreEqual(new MeterPresentation("37%", "25%", "12%", 0.37, string.Empty) { CoreFractions = [0.5, 0.25] }, presentation);
        Assert.IsTrue(presentation.ShowsCores);
        Assert.AreEqual("37", presentation.IconText);
    }

    [TestMethod]
    public void MemoryDetailsAreUsedThenPressure()
    {
        var presentation = MeterPresentation.FromMemory(new MemoryLoad("75%", "12 GB", "4 GB", "16 GB", "Normal", 0.75));
        Assert.AreEqual(new MeterPresentation("75%", "12 GB", "Normal", 0.75, string.Empty), presentation);
    }

    [TestMethod]
    public void WaitingShowsDashes()
    {
        Assert.AreEqual("--", MeterPresentation.Waiting.IconText);
        Assert.IsTrue(MeterPresentation.Waiting.ShowsDetails);
    }

    [TestMethod]
    public void AFailureShowsItsMessage()
    {
        var presentation = MeterPresentation.FromFailure("no access");
        Assert.IsTrue(presentation.ShowsMessage);
        Assert.IsFalse(presentation.ShowsDetails);
    }

    [TestMethod]
    public void TheToolTipNamesEachMeter()
    {
        var cpu = new ReadingModel(() => MeterPresentation.FromCpu(new CpuLoad("37%", "25%", "12%", 0.37, [])));
        var memory = new ReadingModel(() => MeterPresentation.Waiting);
        var meters = new MeterList([new("CPU", "User", "System", cpu), new("Memory", "Used", "Available", memory)]);
        meters.Refresh();
        Assert.AreEqual("Stats - CPU 37% - Memory --", meters.ToolTip);
        Assert.AreEqual("37", meters.IconText);
    }

    [TestMethod]
    public void TheToolTipWaitsBeforeTheFirstReading()
    {
        var meters = new MeterList([new("Disk", "Free", "Read / write", new ReadingModel(() => MeterPresentation.Waiting))]);
        Assert.AreEqual("Stats - Disk --", meters.ToolTip);
    }

    [TestMethod]
    public void GpuDetailsAreMemoryThenPeak()
    {
        var presentation = MeterPresentation.FromGpu(new GpuLoad("25%", "--", "50%", 0.25));
        Assert.AreEqual(new MeterPresentation("25%", "--", "50%", 0.25, string.Empty), presentation);
    }

    [TestMethod]
    public void BatteryDetailsAreStateThenTime()
    {
        var presentation = MeterPresentation.FromBattery(new BatteryLoad("50%", "Charging", "45 min", 0.5));
        Assert.AreEqual(new MeterPresentation("50%", "Charging", "45 min", 0.5, string.Empty), presentation);
    }

    [TestMethod]
    public void DiskDetailsAreFreeSpaceThenActivity()
    {
        var presentation = MeterPresentation.FromDisk(new DiskLoad("75%", "1 GB", "0 B/s / 2.0 KB/s", 0.75));
        Assert.AreEqual(new MeterPresentation("75%", "1 GB", "0 B/s / 2.0 KB/s", 0.75, string.Empty), presentation);
    }

    [TestMethod]
    public void NetworkDetailsAreInterfaceThenActivity()
    {
        var presentation = MeterPresentation.FromNetwork(new NetworkLoad("in out", "2.0 KB/s", "512 B/s", "2.0 KB/s / 512 B/s", "Ethernet", 0.5));
        Assert.AreEqual(new MeterPresentation("in out", "Ethernet", "2.0 KB/s / 512 B/s", 0.5, string.Empty), presentation);
    }
}
