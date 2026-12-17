using Microsoft.VisualStudio.TestTools.UnitTesting;
using Swarx.Bridge;

namespace Swarx.Kit.Tests;

[TestClass]
public sealed class OverviewLoaderTests
{
    [TestMethod]
    public void LoadsTheOverviewOfThisComputer()
    {
        using var service = new HostService();
        var expected = OverviewPresentation.FromOverview(service.ReadOverview());
        Assert.AreEqual(expected, new OverviewLoader(service).Load());
    }

    [TestMethod]
    public void ShowsTheProbeMessageWhenReadingFails()
    {
        var loader = new OverviewLoader(new FailingHostService("sensor offline"));
        Assert.AreEqual(OverviewPresentation.FromFailure("sensor offline"), loader.Load());
    }

    [TestMethod]
    public void ShowsTheMessageOfAnyOtherBridgeError()
    {
        var loader = new OverviewLoader(new PanickingHostService("rust panicked"));
        Assert.AreEqual(OverviewPresentation.FromFailure("rust panicked"), loader.Load());
    }
}
