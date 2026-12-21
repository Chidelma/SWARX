using System.Linq;
using Microsoft.VisualStudio.TestTools.UnitTesting;
using Swarx.Bridge;

namespace Swarx.Kit.Tests;

[TestClass]
public sealed class DriveListPresentationTests
{
    [TestMethod]
    public void ListsEachDriveWithItsUseAndSpeeds()
    {
        var list = List([new DriveItem("Backup", "80%", "1.0 MB/s", "0 B/s", true, 0.8)]);
        var row = DriveListPresentation.FromList(list).Sections[0].Rows[0];
        Assert.AreEqual(new DriveRow("Backup", "80%", "1.0 MB/s", "0 B/s", true, 0.8, MeterLevel.High) { ReadMark = "R:", WriteMark = "W:" }, row);
    }

    [TestMethod]
    public void TheBarSplitsIntoUsedAndFreeSpace()
    {
        var row = DriveListPresentation.FromList(List([new DriveItem("Backup", "80%", "0 B/s", "0 B/s", true, 0.8)])).Sections[0].Rows[0];
        Assert.AreEqual(0.8, row.UsedShare, 1e-9);
        Assert.AreEqual(0.2, row.FreeShare, 1e-9);
    }

    [TestMethod]
    public void TheBarNeverGoesPastFull()
    {
        var row = DriveListPresentation.FromList(List([new DriveItem("Backup", "100%", "0 B/s", "0 B/s", true, 1.2)])).Sections[0].Rows[0];
        Assert.AreEqual(1, row.UsedShare, 1e-9);
        Assert.AreEqual(0, row.FreeShare, 1e-9);
    }

    [TestMethod]
    public void ANetworkDriveShowsNoSpeed()
    {
        var list = List([new DriveItem("Share", "40%", "--", "--", false, 0.4)]);
        Assert.IsFalse(DriveListPresentation.FromList(list).Sections[0].Rows[0].HasSpeed);
    }

    [TestMethod]
    public void AListWithDrivesIsShown()
    {
        var list = List([new DriveItem("Backup", "10%", "--", "--", true, 0.1)]);
        Assert.IsTrue(DriveListPresentation.FromList(list).HasDrives);
    }

    [TestMethod]
    public void AnEmptyListIsHidden()
    {
        Assert.IsFalse(DriveListPresentation.FromList(new DriveList([], [], "R:", "W:")).HasDrives);
    }

    [TestMethod]
    public void TwoReadingsOfTheSameDrivesAreEqual()
    {
        var first = DriveListPresentation.FromList(List([new DriveItem("Backup", "10%", "--", "--", true, 0.1)]));
        var second = DriveListPresentation.FromList(List([new DriveItem("Backup", "10%", "--", "--", true, 0.1)]));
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

    [TestMethod]
    public void PutsEachKindOfDriveUnderItsTitle()
    {
        var system = new DriveItem("System", "50%", "0 B/s", "0 B/s", true, 0.5);
        var share = new DriveItem("Share", "40%", "--", "--", false, 0.4);
        var list = new DriveList([system, share], [new DriveGroup(DriveKind.Internal, [system]), new DriveGroup(DriveKind.Network, [share])], "R:", "W:");
        var sections = DriveListPresentation.FromList(list).Sections;
        CollectionAssert.AreEqual(new[] { SwarxText.InternalDrives, SwarxText.Network }, sections.Select(section => section.Title).ToArray());
        Assert.AreEqual("Share", sections[1].Rows[0].Name);
    }

    [TestMethod]
    public void NamesExternalDrives() =>
        Assert.AreEqual(SwarxText.ExternalDrives, DriveSection.TitleOf(DriveKind.External));

    private static DriveList List(DriveItem[] items) =>
        new(items, [new DriveGroup(DriveKind.External, items)], "R:", "W:");
}
