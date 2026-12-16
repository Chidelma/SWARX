using System.Collections.Generic;
using Microsoft.VisualStudio.TestTools.UnitTesting;
using Swarx.Bridge;

namespace Swarx.Kit.Tests;

[TestClass]
public sealed class ReadingModelTests
{
    private static readonly MeterPresentation Reading = new("42%", "30%", "12%", 0.42, string.Empty);

    [TestMethod]
    public void WaitsForTheFirstReading()
    {
        var model = new ReadingModel(() => Reading);
        Assert.AreEqual(MeterPresentation.Waiting, model.Presentation);
    }

    [TestMethod]
    public void ReadingInTheBackgroundLeavesTheShownReadingAlone()
    {
        var model = new ReadingModel(() => Reading);
        Assert.AreEqual(Reading, model.ReadNext());
        Assert.AreEqual(MeterPresentation.Waiting, model.Presentation);
    }

    [TestMethod]
    public void ShowsAReadingTakenEarlier()
    {
        var model = new ReadingModel(() => Reading);
        model.Show(model.ReadNext());
        Assert.AreEqual(Reading, model.Presentation);
    }

    [TestMethod]
    public void AMeterListShowsEachReadingOnItsOwnMeter()
    {
        var other = new MeterPresentation("7%", "5%", "2%", 0.07, string.Empty);
        var meters = new MeterList([new("CPU", "User", "System", new ReadingModel(() => Reading)), new("GPU", "Memory", "Peak", new ReadingModel(() => other))]);
        meters.ShowAll(meters.ReadAll());
        Assert.AreEqual(other, meters.Meters[1].Model.Presentation);
    }

    [TestMethod]
    public void ShowsTheLatestReading()
    {
        var model = new ReadingModel(() => Reading);
        model.Refresh();
        Assert.AreEqual(Reading, model.Presentation);
    }

    [TestMethod]
    public void TellsTheWindowThatThePresentationChanged()
    {
        var model = new ReadingModel(() => Reading);
        var changed = new List<string?>();
        model.PropertyChanged += (_, args) => changed.Add(args.PropertyName);
        model.Refresh();
        CollectionAssert.AreEqual(new[] { nameof(ReadingModel.Presentation) }, changed);
    }

    [TestMethod]
    public void ShowsWhyAReadingFailed()
    {
        var model = new ReadingModel(() => throw new BridgeException.Probe("no access"));
        model.Refresh();
        Assert.AreEqual(MeterPresentation.FromFailure("no access"), model.Presentation);
    }

    [TestMethod]
    public void ReadsTheCpuLoadOfThisComputer()
    {
        using var monitor = new CpuMonitor();
        var model = new ReadingModel(() => MeterPresentation.FromCpu(monitor.ReadLoad()));
        model.Refresh();
        Assert.IsTrue(model.Presentation.ShowsDetails);
        Assert.IsTrue(model.Presentation.Fraction is >= 0 and <= 1);
    }

    [TestMethod]
    public void ShowsTheGpuOrSaysItReportsNone()
    {
        using var monitor = new GpuMonitor();
        var model = new ReadingModel(() => MeterPresentation.FromGpu(monitor.ReadLoad()));
        model.Refresh();
        var text = model.Presentation.ShowsDetails ? model.Presentation.HeadlineText : model.Presentation.Message;
        Assert.IsTrue(text.EndsWith('%') || text == "This computer does not report GPU use", text);
    }

    [TestMethod]
    public void ShowsTheBatteryOrSaysThereIsNone()
    {
        using var monitor = new BatteryMonitor();
        var model = new ReadingModel(() => MeterPresentation.FromBattery(monitor.ReadLoad()));
        model.Refresh();
        var text = model.Presentation.ShowsDetails ? model.Presentation.HeadlineText : model.Presentation.Message;
        Assert.IsTrue(text.EndsWith('%') || text == "This computer has no battery", text);
    }

    [TestMethod]
    public void ReadsTheDiskLoadOfThisComputer()
    {
        using var monitor = new DiskMonitor();
        var model = new ReadingModel(() => MeterPresentation.FromDisk(monitor.ReadLoad()));
        model.Refresh();
        Assert.IsTrue(model.Presentation.ShowsDetails, model.Presentation.Message);
        StringAssert.EndsWith(model.Presentation.ThirdDetail, "GB");
        StringAssert.EndsWith(model.Presentation.FirstDetail, "B/s");
    }

    [TestMethod]
    public void ReadsTheNetworkLoadOfThisComputer()
    {
        using var monitor = new NetworkMonitor();
        var model = new ReadingModel(() => MeterPresentation.FromNetwork(monitor.ReadLoad()));
        model.Refresh();
        Assert.IsTrue(model.Presentation.ShowsDetails);
        StringAssert.EndsWith(model.Presentation.SecondDetail, "B/s");
    }

    [TestMethod]
    public void ReadsTheMemoryLoadOfThisComputer()
    {
        using var monitor = new MemoryMonitor();
        var model = new ReadingModel(() => MeterPresentation.FromMemory(monitor.ReadLoad()));
        model.Refresh();
        Assert.IsTrue(model.Presentation.ShowsDetails);
        Assert.IsTrue(model.Presentation.Fraction is > 0 and <= 1);
    }

    [TestMethod]
    public void RecordsTheHistoryOfEachReading()
    {
        var model = new ReadingModel(() => Reading);
        model.Refresh();
        Assert.AreEqual(3, model.GraphPoints.Count);
        Assert.AreEqual(1.0, model.GraphPoints[1].X);
    }

    [TestMethod]
    public void ANetworkGraphsDownloadAndUpload()
    {
        var model = new ReadingModel(() => MeterPresentation.FromNetwork(new NetworkLoad("in out", "2.00 MB/s", "0.50 MB/s", "", "Ethernet", 0.5, 0.4, 0.1)));
        model.Refresh();
        Assert.AreNotEqual(0, model.GraphPoints.Count);
        Assert.AreNotEqual(0, model.SecondGraphPoints.Count);
    }
}
