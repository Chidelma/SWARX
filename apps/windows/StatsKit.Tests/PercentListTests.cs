using Microsoft.VisualStudio.TestTools.UnitTesting;
using Stats.Kit;

namespace Stats.Kit.Tests;

[TestClass]
public sealed class PercentListTests
{
    [TestMethod]
    public void ListsEachFractionAsAWholePercent() =>
        Assert.AreEqual("0%, 25%, 100%", PercentList.Describe([0.0, 0.254, 1.0]));

    [TestMethod]
    public void GivesEmptyTextForNoValues() => Assert.AreEqual(string.Empty, PercentList.Describe([]));
}
