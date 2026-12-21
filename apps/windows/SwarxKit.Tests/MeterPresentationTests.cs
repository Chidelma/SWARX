using Microsoft.VisualStudio.TestTools.UnitTesting;
using Swarx.Bridge;

namespace Swarx.Kit.Tests;

[TestClass]
public sealed class MeterPresentationTests
{
    [TestMethod]
    public void CpuDetailsAreUserThenSystem()
    {
        var presentation = MeterPresentation.FromCpu(new CpuLoad("37%", "25%", "12%", 0.37, [0.5, 0.25], "--"));
        Assert.AreEqual(new MeterPresentation("37%", "25%", "12%", 0.37, string.Empty) { CoreFractions = [0.5, 0.25], BarDetail = "--" }, presentation);
        Assert.IsTrue(presentation.ShowsCores);
        Assert.AreEqual("37", presentation.IconText);
    }

    [TestMethod]
    public void MemoryDetailsAreUsedThenPressure()
    {
        var presentation = MeterPresentation.FromMemory(new MemoryLoad("75%", "12 GB", "4 GB", "16 GB", "Normal", 0.75));
        Assert.AreEqual(new MeterPresentation("75%", "12 GB", "Normal", 0.75, string.Empty) { Level = MeterLevel.High, BarDetail = "12 GB" }, presentation);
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
        var cpu = new ReadingModel(() => MeterPresentation.FromCpu(new CpuLoad("37%", "25%", "12%", 0.37, [], "--")));
        var memory = new ReadingModel(() => MeterPresentation.Waiting);
        var meters = new MeterList([new("CPU", "User", "System", cpu), new("Memory", "Used", "Available", memory)]);
        meters.Refresh();
        Assert.AreEqual("Swarx - CPU 37% - Memory --", meters.ToolTip);
        Assert.AreEqual("37", meters.IconText);
    }

    [TestMethod]
    public void TheToolTipWaitsBeforeTheFirstReading()
    {
        var meters = new MeterList([new("Disk", "Read", "Write", new ReadingModel(() => MeterPresentation.Waiting))]);
        Assert.AreEqual("Swarx - Disk --", meters.ToolTip);
    }

    [TestMethod]
    public void GpuDetailsAreMemoryThenPeak()
    {
        var presentation = MeterPresentation.FromGpu(new GpuLoad("25%", "--", "--", "50%", 0.25));
        Assert.AreEqual(new MeterPresentation("25%", "--", "50%", 0.25, string.Empty) { BarDetail = "--" }, presentation);
    }

    [TestMethod]
    public void BatteryDetailsAreStateThenTime()
    {
        var presentation = MeterPresentation.FromBattery(new BatteryLoad("50%", "Charging", "45 min", 0.5, null));
        Assert.AreEqual(new MeterPresentation("50%", "Charging", "45 min", 0.5, string.Empty), presentation);
    }

    [TestMethod]
    public void DiskDetailsAreReadThenWriteThenFree()
    {
        var presentation = MeterPresentation.FromDisk(new DiskLoad("75%", "1 GB", "R:0.00 W:0.00 MB/s", "R:", "W:", "0 B/s / 2.0 KB/s", "0 B/s", "2.0 KB/s", 0.75, 0, 1));
        Assert.AreEqual(new MeterPresentation("75%", "0 B/s", "2.0 KB/s", 0.75, string.Empty) { ThirdDetail = "1 GB", Level = MeterLevel.High, FirstFraction = 0, SecondFraction = 1, BarValue = "R:0 B/s", BarDetail = "W:2.0 KB/s", BarIconValue = "75%", FirstMark = "R:", SecondMark = "W:" }, presentation);
    }

    [TestMethod]
    public void NetworkDetailsAreDownloadThenUpload()
    {
        var presentation = MeterPresentation.FromNetwork(new NetworkLoad("in out", "2.00 MB/s", "0.50 MB/s", "2.00 MB/s / 0.50 MB/s", "Ethernet", 0.5, 0.4, 0.1));
        Assert.AreEqual(new MeterPresentation("in out", "2.00 MB/s", "0.50 MB/s", 0.5, string.Empty) { ThirdDetail = "Ethernet", FirstFraction = 0.4, SecondFraction = 0.1, BarValue = "\u21932.00 MB/s", BarDetail = "\u21910.50 MB/s" }, presentation);
        Assert.IsTrue(presentation.ShowsSeries);
        Assert.AreEqual(0.4, presentation.HistoryFraction);
    }

    [TestMethod]
    public void AProcessorGraphsOneSeries()
    {
        var presentation = MeterPresentation.FromCpu(new CpuLoad("20%", "10%", "10%", 0.2, [], "--"));
        Assert.IsFalse(presentation.ShowsSeries);
        Assert.AreEqual(0.2, presentation.HistoryFraction);
    }

    [TestMethod]
    public void ALightProcessorLoadIsNormal() =>
        Assert.AreEqual(MeterLevel.Normal, MeterPresentation.FromCpu(new CpuLoad("20%", "10%", "10%", 0.2, [], "--")).Level);

    [TestMethod]
    public void ABusyMemoryIsHigh() =>
        Assert.AreEqual(MeterLevel.High, MeterPresentation.FromMemory(new MemoryLoad("80%", "19 GB", "5 GB", "24 GB", "Normal", 0.8)).Level);

    [TestMethod]
    public void ANearlyFullDiskIsCritical() =>
        Assert.AreEqual(MeterLevel.Critical, MeterPresentation.FromDisk(new DiskLoad("95%", "5 GB", "95 GB", "R:", "W:", "0 B/s", "0 B/s", "0 B/s", 0.95, 0, 0)).Level);

    [TestMethod]
    public void AFullBatteryStaysNormal() =>
        Assert.AreEqual(MeterLevel.Normal, MeterPresentation.FromBattery(new BatteryLoad("95%", "Charging", "--", 0.95, null)).Level);
}
