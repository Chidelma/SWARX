using Microsoft.VisualStudio.TestTools.UnitTesting;
using Stats.Bridge;

namespace Stats.Kit.Tests;

[TestClass]
public sealed class CpuPresentationTests
{
    [TestMethod]
    public void TheIconShowsTheNumberWithoutThePercentSign()
    {
        var presentation = CpuPresentation.FromLoad(new CpuLoad("37%", "25%", "12%", 0.37));
        Assert.AreEqual("37", presentation.IconText);
        Assert.AreEqual("Stats - CPU 37%", presentation.ToolTipText);
    }

    [TestMethod]
    public void WaitingShowsDashes()
    {
        Assert.AreEqual("--", CpuPresentation.Waiting.IconText);
        Assert.IsTrue(CpuPresentation.Waiting.ShowsDetails);
    }

    [TestMethod]
    public void AFailureShowsItsMessage()
    {
        var presentation = CpuPresentation.FromFailure("no access");
        Assert.IsTrue(presentation.ShowsMessage);
        Assert.IsFalse(presentation.ShowsDetails);
        Assert.AreEqual("Stats - CPU --", presentation.ToolTipText);
    }
}
