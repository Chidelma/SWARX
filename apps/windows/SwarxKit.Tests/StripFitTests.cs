using Microsoft.VisualStudio.TestTools.UnitTesting;
using Swarx.Kit;

namespace Swarx.Kit.Tests;

[TestClass]
public sealed class StripFitTests
{
    private static readonly StripGaps Gaps = new(20, 8);

    [TestMethod]
    public void EveryMeterFitsWithTheWantedGapWhenThereIsRoom()
    {
        Assert.AreEqual(new StripFit(3, 20, 340), StripFit.For([100, 100, 100], Gaps, 1000));
    }

    [TestMethod]
    public void TheGapShrinksBeforeAnyMeterIsLeftOut()
    {
        Assert.AreEqual(new StripFit(3, 10, 320), StripFit.For([100, 100, 100], Gaps, 320));
    }

    [TestMethod]
    public void MetersOnTheRightAreLeftOutWhenEvenTheSmallestGapIsTooWide()
    {
        Assert.AreEqual(new StripFit(2, 20, 220), StripFit.For([100, 100, 100], Gaps, 250));
    }

    [TestMethod]
    public void OneMeterAlwaysShows()
    {
        Assert.AreEqual(new StripFit(1, 20, 100), StripFit.For([100, 100], Gaps, 50));
    }
}
