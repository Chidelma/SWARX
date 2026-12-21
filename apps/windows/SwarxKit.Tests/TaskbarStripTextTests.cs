using System.Collections.Generic;
using Microsoft.VisualStudio.TestTools.UnitTesting;
using Swarx.Bridge;

namespace Swarx.Kit.Tests;

[TestClass]
public sealed class TaskbarStripTextTests
{
    [TestMethod]
    public void AMeterShowsItsIconAndPercentage()
    {
        var column = TaskbarStripText.For(List(Cpu(0.12)), _ => true)[0];
        Assert.AreSame(MeterIcon.Cpu, column.Icon);
        CollectionAssert.AreEqual(new List<StripSegment> { new("12%", StripTone.Normal) }, (System.Collections.ICollection)column.Top);
    }

    [TestMethod]
    public void ACpuShowsItsCoresInUseUnderThePercentage()
    {
        CollectionAssert.AreEqual(new List<StripSegment> { new("1.4 cores", StripTone.Normal) }, (System.Collections.ICollection)TaskbarStripText.For(List(Cpu(0.12)), _ => true)[0].Bottom);
    }

    [TestMethod]
    public void MemoryShowsWhatIsInUseUnderThePercentage()
    {
        var column = TaskbarStripText.For(List(Memory()), _ => true)[0];
        CollectionAssert.AreEqual(new List<StripSegment> { new("10.4 GB", StripTone.Normal) }, (System.Collections.ICollection)column.Bottom);
    }

    [TestMethod]
    public void ABusyMeterIsColoredByItsLevel()
    {
        var column = TaskbarStripText.For(List(Cpu(0.95)), _ => true)[0];
        Assert.AreEqual(new StripSegment("95%", StripTone.Critical), column.Top[0]);
    }

    [TestMethod]
    public void NetworkShowsDownloadAboveUpload()
    {
        var column = TaskbarStripText.For(List(Network()), _ => true)[0];
        CollectionAssert.AreEqual(
            new List<StripSegment> { new("↓", StripTone.Download), new("0.25 MB/s", StripTone.Normal) },
            (System.Collections.ICollection)column.Top);
        CollectionAssert.AreEqual(
            new List<StripSegment> { new("↑", StripTone.Upload), new("0.03 MB/s", StripTone.Normal) },
            (System.Collections.ICollection)column.Bottom);
    }

    [TestMethod]
    public void DiskShowsReadAboveWrite()
    {
        var column = TaskbarStripText.For(List(Disk(0.4)), _ => true)[0];
        CollectionAssert.AreEqual(
            new List<StripSegment> { new("R:", StripTone.Download), new("1.0 MB/s", StripTone.Normal) },
            (System.Collections.ICollection)column.Top);
        CollectionAssert.AreEqual(
            new List<StripSegment> { new("W:", StripTone.Upload), new("512 KB/s", StripTone.Normal) },
            (System.Collections.ICollection)column.Bottom);
    }

    [TestMethod]
    public void DiskShowsItsSpaceUsedUnderTheIcon()
    {
        var column = TaskbarStripText.For(List(Disk(0.4)), _ => true)[0];
        CollectionAssert.AreEqual(new List<StripSegment> { new("40%", StripTone.Normal) }, (System.Collections.ICollection)column.UnderIcon);
    }

    [TestMethod]
    public void AFullDiskColorsOnlyItsSpaceUsed()
    {
        var column = TaskbarStripText.For(List(Disk(0.95)), _ => true)[0];
        Assert.AreEqual(new StripSegment("95%", StripTone.Critical), column.UnderIcon[0]);
        Assert.AreEqual(new StripSegment("1.0 MB/s", StripTone.Normal), column.Top[1]);
    }

    [TestMethod]
    public void OtherMetersShowNothingUnderTheIcon()
    {
        Assert.AreEqual(0, TaskbarStripText.For(List(Cpu(0.12)), _ => true)[0].UnderIcon.Count);
    }

    [TestMethod]
    public void EachShownMeterGetsOneColumn()
    {
        Assert.AreEqual(2, TaskbarStripText.For(List(Cpu(0.12), Network()), _ => true).Count);
    }

    [TestMethod]
    public void AHiddenMeterIsLeftOut()
    {
        var columns = TaskbarStripText.For(List(Cpu(0.12), Network()), index => index == 1);
        Assert.AreSame(MeterIcon.Network, columns[0].Icon);
    }

    [TestMethod]
    public void TheBatteryIsLeftOut()
    {
        var columns = TaskbarStripText.For(List(Cpu(0.12), Battery()), _ => true);
        Assert.AreEqual(1, columns.Count);
    }

    private static MeterList List(params MeterDefinition[] meters)
    {
        var list = new MeterList(meters);
        list.Refresh();
        return list;
    }

    private static MeterDefinition Cpu(double fraction) =>
        new("CPU", "User", "System", new ReadingModel(() => MeterPresentation.FromCpu(new CpuLoad($"{fraction * 100:0}%", "", "", fraction, [], "1.4 cores")))) { Icon = MeterIcon.Cpu };

    private static MeterDefinition Memory() =>
        new("Memory", "Used", "Pressure", new ReadingModel(() => MeterPresentation.FromMemory(new MemoryLoad("65%", "10.4 GB", "5.6 GB", "16 GB", "Normal", 0.65)))) { Icon = MeterIcon.Memory };

    private static MeterDefinition Battery() =>
        new("Battery", "State", "Time", new ReadingModel(() => MeterPresentation.FromBattery(new BatteryLoad("80%", "Charging", "1:00", 0.8, null)))) { ShowsOnBar = false };

    private static MeterDefinition Disk(double fraction) =>
        new("Disk", "Read", "Write", new ReadingModel(() => MeterPresentation.FromDisk(new DiskLoad($"{fraction * 100:0}%", "1 GB", "R:1.00 W:0.50 MB/s", "R:", "W:", "", "1.0 MB/s", "512 KB/s", fraction, 1, 0.5)))) { Icon = MeterIcon.Disk };

    private static MeterDefinition Network() =>
        new("Network", "Download", "Upload", new ReadingModel(() => MeterPresentation.FromNetwork(new NetworkLoad("↓0.25 ↑0.03 MB/s", "0.25 MB/s", "0.03 MB/s", "", "Ethernet", 0.1, 0.1, 0.01)))) { Icon = MeterIcon.Network };
}
