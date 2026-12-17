using Microsoft.VisualStudio.TestTools.UnitTesting;
using Swarx.Bridge;

namespace Swarx.Kit.Tests;

[TestClass]
public sealed class OverviewPresentationTests
{
    [TestMethod]
    public void AnOverviewShowsItsDetails()
    {
        var presentation = OverviewPresentation.FromOverview(new HostOverview("Surface Pro", "12", "16 GB"));
        Assert.AreEqual(new OverviewPresentation("Surface Pro", "12", "16 GB", string.Empty), presentation);
        Assert.IsTrue(presentation.ShowsDetails);
        Assert.IsFalse(presentation.ShowsFailure);
    }

    [TestMethod]
    public void TheSummaryJoinsModelCoresAndMemory()
    {
        var presentation = OverviewPresentation.FromOverview(new HostOverview("Surface Pro", "12", "16 GB"));
        Assert.AreEqual("Surface Pro \u00B7 12 cores \u00B7 16 GB", presentation.Summary);
    }

    [TestMethod]
    public void AFailureShowsOnlyItsMessage()
    {
        var presentation = OverviewPresentation.FromFailure("sensor offline");
        Assert.AreEqual("Swarx", presentation.Title);
        Assert.IsTrue(presentation.ShowsFailure);
        Assert.IsFalse(presentation.ShowsDetails);
    }
}
