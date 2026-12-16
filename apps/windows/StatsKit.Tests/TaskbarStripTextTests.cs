using System.Collections.Generic;
using Microsoft.VisualStudio.TestTools.UnitTesting;
using Stats.Bridge;

namespace Stats.Kit.Tests;

[TestClass]
public sealed class TaskbarStripTextTests
{
    [TestMethod]
    public void AMeterShowsItsIconAboveItsValue()
    {
        var column = TaskbarStripText.For(List(Cpu(0.12)), _ => true)[0];
        Assert.AreEqual(MeterGlyph.Cpu, column.Icon);
        CollectionAssert.AreEqual(new List<StripSegment> { new("12%", StripTone.Normal) }, (System.Collections.ICollection)column.Value);
    }

    [TestMethod]
    public void ABusyMeterIsColoredByItsLevel()
    {
        var column = TaskbarStripText.For(List(Cpu(0.95)), _ => true)[0];
        Assert.AreEqual(new StripSegment("95%", StripTone.Critical), column.Value[0]);
    }

    [TestMethod]
    public void NetworkShowsColoredArrows()
    {
        var column = TaskbarStripText.For(List(Network()), _ => true)[0];
        CollectionAssert.AreEqual(
            new List<StripSegment>
            {
                new("↓", StripTone.Download),
                new("0.25 ", StripTone.Normal),
                new("↑", StripTone.Upload),
                new("0.03 MB/s", StripTone.Normal),
            },
            (System.Collections.ICollection)column.Value);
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
        Assert.AreEqual(MeterGlyph.Network, columns[0].Icon);
    }

    private static MeterList List(params MeterDefinition[] meters)
    {
        var list = new MeterList(meters);
        list.Refresh();
        return list;
    }

    private static MeterDefinition Cpu(double fraction) =>
        new("CPU", "User", "System", new ReadingModel(() => MeterPresentation.FromCpu(new CpuLoad($"{fraction * 100:0}%", "", "", fraction, [])))) { Icon = MeterGlyph.Cpu };

    private static MeterDefinition Network() =>
        new("Network", "Download", "Upload", new ReadingModel(() => MeterPresentation.FromNetwork(new NetworkLoad("↓0.25 ↑0.03 MB/s", "0.25 MB/s", "0.03 MB/s", "", "Ethernet", 0.1, 0.1, 0.01)))) { Icon = MeterGlyph.Network };
}
