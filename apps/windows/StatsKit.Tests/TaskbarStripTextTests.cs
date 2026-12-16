using System.Collections.Generic;
using Microsoft.VisualStudio.TestTools.UnitTesting;
using Stats.Bridge;

namespace Stats.Kit.Tests;

[TestClass]
public sealed class TaskbarStripTextTests
{
    [TestMethod]
    public void AMeterShowsItsTitleThenItsValue()
    {
        var segments = TaskbarStripText.For(List(Cpu(0.12)), _ => true);
        CollectionAssert.AreEqual(
            new List<StripSegment> { new("CPU ", StripTone.Label), new("12%", StripTone.Normal) },
            (System.Collections.ICollection)segments);
    }

    [TestMethod]
    public void ABusyMeterIsColoredByItsLevel()
    {
        var segments = TaskbarStripText.For(List(Cpu(0.95)), _ => true);
        Assert.AreEqual(new StripSegment("95%", StripTone.Critical), segments[1]);
    }

    [TestMethod]
    public void NetworkShowsColoredArrowsWithoutATitle()
    {
        var segments = TaskbarStripText.For(List(Network()), _ => true);
        CollectionAssert.AreEqual(
            new List<StripSegment>
            {
                new("↓", StripTone.Download),
                new("0.25 ", StripTone.Normal),
                new("↑", StripTone.Upload),
                new("0.03 MB/s", StripTone.Normal),
            },
            (System.Collections.ICollection)segments);
    }

    [TestMethod]
    public void MetersAreSeparatedByAGap()
    {
        var segments = TaskbarStripText.For(List(Cpu(0.12), Cpu(0.2)), _ => true);
        Assert.AreEqual(5, segments.Count);
        Assert.AreEqual(StripTone.Label, segments[2].Tone);
        Assert.AreEqual(string.Empty, segments[2].Text.Trim());
    }

    [TestMethod]
    public void AHiddenMeterIsLeftOut()
    {
        var segments = TaskbarStripText.For(List(Cpu(0.12), Network()), index => index == 1);
        Assert.AreEqual(new StripSegment("↓", StripTone.Download), segments[0]);
    }

    private static MeterList List(params MeterDefinition[] meters)
    {
        var list = new MeterList(meters);
        list.Refresh();
        return list;
    }

    private static MeterDefinition Cpu(double fraction) =>
        new("CPU", "User", "System", new ReadingModel(() => MeterPresentation.FromCpu(new CpuLoad($"{fraction * 100:0}%", "", "", fraction, []))));

    private static MeterDefinition Network() =>
        new("Network", "Download", "Upload", new ReadingModel(() => MeterPresentation.FromNetwork(new NetworkLoad("↓0.25 ↑0.03 MB/s", "0.25 MB/s", "0.03 MB/s", "", "Ethernet", 0.1, 0.1, 0.01))));
}
