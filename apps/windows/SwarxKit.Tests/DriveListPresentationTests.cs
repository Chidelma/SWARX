using Microsoft.VisualStudio.TestTools.UnitTesting;
using Swarx.Bridge;

namespace Swarx.Kit.Tests;

[TestClass]
public sealed class DriveListPresentationTests
{
    [TestMethod]
    public void ListsEachDriveWithItsUseAndSpeeds()
    {
        var list = new DriveList([new DriveItem("Backup", "80%", "1.0 MB/s", "0 B/s", true, 0.8)], "R:", "W:");
        var row = DriveListPresentation.FromList(list).Rows[0];
        Assert.AreEqual(new DriveRow("Backup", "80%", "1.0 MB/s", "0 B/s", true, 0.8, MeterLevel.High) { ReadMark = "R:", WriteMark = "W:" }, row);
    }

    [TestMethod]
    public void TheBarSplitsIntoUsedAndFreeSpace()
    {
        var row = DriveListPresentation.FromList(new DriveList([new DriveItem("Backup", "80%", "0 B/s", "0 B/s", true, 0.8)], "R:", "W:")).Rows[0];
        Assert.AreEqual(0.8, row.UsedShare, 1e-9);
        Assert.AreEqual(0.2, row.FreeShare, 1e-9);
    }

    [TestMethod]
    public void TheBarNeverGoesPastFull()
    {
        var row = DriveListPresentation.FromList(new DriveList([new DriveItem("Backup", "100%", "0 B/s", "0 B/s", true, 1.2)], "R:", "W:")).Rows[0];
        Assert.AreEqual(1, row.UsedShare, 1e-9);
        Assert.AreEqual(0, row.FreeShare, 1e-9);
    }

    [TestMethod]
    public void ANetworkDriveShowsNoSpeed()
    {
        var list = new DriveList([new DriveItem("Share", "40%", "--", "--", false, 0.4)], "R:", "W:");
        Assert.IsFalse(DriveListPresentation.FromList(list).Rows[0].HasSpeed);
    }

    [TestMethod]
    public void AListWithDrivesIsShown()
    {
        var list = new DriveList([new DriveItem("Backup", "10%", "--", "--", true, 0.1)], "R:", "W:");
        Assert.IsTrue(DriveListPresentation.FromList(list).HasDrives);
    }

    [TestMethod]
    public void AnEmptyListIsHidden()
    {
        Assert.IsFalse(DriveListPresentation.FromList(new DriveList([], "R:", "W:")).HasDrives);
    }

    [TestMethod]
    public void TwoReadingsOfTheSameDrivesAreEqual()
    {
        var first = DriveListPresentation.FromList(new DriveList([new DriveItem("Backup", "10%", "--", "--", true, 0.1)], "R:", "W:"));
        var second = DriveListPresentation.FromList(new DriveList([new DriveItem("Backup", "10%", "--", "--", true, 0.1)], "R:", "W:"));
        Assert.AreEqual(first, second);
    }

    [TestMethod]
    public void ShowsWhyTheListFailed()
    {
        var model = new DriveListModel(() => throw new BridgeException.Probe("no access"));
        model.Refresh();
        Assert.AreEqual("no access", model.Presentation.Message);
        Assert.IsFalse(model.Presentation.HasDrives);
    }

    [TestMethod]
    public void ListsTheDrivesOfThisComputer()
    {
        using var monitor = new DriveMonitor();
        var model = new DriveListModel(() => DriveListPresentation.FromList(monitor.ReadList()));
        model.Refresh();
        Assert.IsFalse(model.Presentation.ShowsMessage, model.Presentation.Message);
    }
}
