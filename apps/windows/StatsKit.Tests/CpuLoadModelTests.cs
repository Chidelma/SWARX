using System.Collections.Generic;
using Microsoft.VisualStudio.TestTools.UnitTesting;
using Stats.Bridge;

namespace Stats.Kit.Tests;

[TestClass]
public sealed class CpuLoadModelTests
{
    private static readonly CpuLoad Load = new("42%", "30%", "12%", 0.42);

    [TestMethod]
    public void WaitsForTheFirstReading()
    {
        var model = new CpuLoadModel(() => new FixedCpuMonitor(Load));
        Assert.AreEqual(CpuPresentation.Waiting, model.Presentation);
    }

    [TestMethod]
    public void ShowsTheLatestReading()
    {
        var model = new CpuLoadModel(() => new FixedCpuMonitor(Load));
        model.Refresh();
        Assert.AreEqual(new CpuPresentation("42%", "30%", "12%", 0.42, string.Empty), model.Presentation);
    }

    [TestMethod]
    public void TellsTheWindowThatThePresentationChanged()
    {
        var model = new CpuLoadModel(() => new FixedCpuMonitor(Load));
        var changed = new List<string?>();
        model.PropertyChanged += (_, args) => changed.Add(args.PropertyName);
        model.Refresh();
        CollectionAssert.AreEqual(new[] { nameof(CpuLoadModel.Presentation) }, changed);
    }

    [TestMethod]
    public void ReadsTheLoadOfThisComputer()
    {
        var model = new CpuLoadModel(() => new CpuMonitor());
        model.Refresh();
        Assert.IsTrue(model.Presentation.ShowsDetails);
        Assert.IsTrue(model.Presentation.Fraction is >= 0 and <= 1);
    }

    [TestMethod]
    public void ShowsWhyTheMonitorCouldNotStart()
    {
        var model = new CpuLoadModel(() => throw new BridgeException.Probe("no access"));
        model.Refresh();
        Assert.AreEqual(CpuPresentation.FromFailure("no access"), model.Presentation);
    }

    [TestMethod]
    public void ShowsWhyAReadingFailed()
    {
        var model = new CpuLoadModel(() => new UnavailableCpuMonitor("sensor offline"));
        model.Refresh();
        Assert.AreEqual(CpuPresentation.FromFailure("sensor offline"), model.Presentation);
    }
}
