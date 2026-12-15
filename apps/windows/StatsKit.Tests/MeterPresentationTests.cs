using Microsoft.VisualStudio.TestTools.UnitTesting;
using Stats.Bridge;

namespace Stats.Kit.Tests;

[TestClass]
public sealed class MeterPresentationTests
{
    [TestMethod]
    public void CpuDetailsAreUserThenSystem()
    {
        var presentation = MeterPresentation.FromCpu(new CpuLoad("37%", "25%", "12%", 0.37));
        Assert.AreEqual(new MeterPresentation("37%", "25%", "12%", 0.37, string.Empty), presentation);
        Assert.AreEqual("37", presentation.IconText);
    }

    [TestMethod]
    public void MemoryDetailsAreUsedThenAvailable()
    {
        var presentation = MeterPresentation.FromMemory(new MemoryLoad("75%", "12 GB", "4 GB", "16 GB", 0.75));
        Assert.AreEqual(new MeterPresentation("75%", "12 GB", "4 GB", 0.75, string.Empty), presentation);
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
        var cpu = MeterPresentation.FromCpu(new CpuLoad("37%", "25%", "12%", 0.37));
        Assert.AreEqual(
            "Stats - CPU 37% - Memory -- - Network --",
            StatusText.ToolTip(cpu, MeterPresentation.Waiting, MeterPresentation.Waiting));
    }

    [TestMethod]
    public void NetworkDetailsAreDownloadThenUpload()
    {
        var presentation = MeterPresentation.FromNetwork(new NetworkLoad("in out", "2.0 KB/s", "512 B/s", 0.5));
        Assert.AreEqual(new MeterPresentation("in out", "2.0 KB/s", "512 B/s", 0.5, string.Empty), presentation);
    }
}
