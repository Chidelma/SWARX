using System;
using System.IO;
using System.Threading.Tasks;
using Microsoft.VisualStudio.TestTools.UnitTesting;
using Swarx.Kit;

namespace Swarx.Kit.Tests;

[TestClass]
public sealed class UpdateModelTests
{
    private static string Folder() => Path.Combine(Path.GetTempPath(), $"swarx-updates-{Guid.NewGuid()}");

    [TestMethod]
    public async Task OffersANewerVersion()
    {
        var model = new UpdateModel(new FakeUpdateNetwork(), "26.12.03.07+d539257", Folder(), _ => { });
        await model.CheckAsync();
        Assert.AreEqual(UpdateStage.Available, model.State.Stage);
        Assert.AreEqual("Version 26.12.04.01 is ready to install.", model.State.Text);
    }

    [TestMethod]
    public async Task SaysTheAppIsUpToDate()
    {
        var model = new UpdateModel(new FakeUpdateNetwork(), "26.12.04.01", Folder(), _ => { });
        await model.CheckAsync();
        Assert.AreEqual(UpdateStage.Current, model.State.Stage);
        Assert.IsNull(model.State.Offer);
    }

    [TestMethod]
    public async Task InstallsAPackageThatMatchesItsChecksum()
    {
        var folder = Folder();
        string? installed = null;
        var model = new UpdateModel(new FakeUpdateNetwork(), "26.12.03.07", folder, package => installed = package);
        await model.CheckAsync();
        await model.InstallAsync();
        Assert.AreEqual(UpdateStage.InstallerStarted, model.State.Stage);
        Assert.AreEqual(Path.Combine(folder, model.State.Offer!.PackageName), installed);
        Directory.Delete(folder, true);
    }

    [TestMethod]
    public async Task RefusesAPackageThatDiffers()
    {
        var folder = Folder();
        string? installed = null;
        var model = new UpdateModel(new FakeUpdateNetwork("abcd"), "26.12.03.07", folder, package => installed = package);
        await model.CheckAsync();
        await model.InstallAsync();
        Assert.AreEqual(UpdateStage.Failed, model.State.Stage);
        Assert.AreEqual("The download does not match its checksum. Swarx deleted it.", model.State.Text);
        Assert.IsNull(installed);
        Assert.AreEqual(0, Directory.GetFiles(folder).Length);
    }

    [TestMethod]
    public async Task ExplainsAFailedCheck()
    {
        var model = new UpdateModel(new FakeUpdateNetwork(fails: true), "26.12.03.07", Folder(), _ => { });
        await model.CheckAsync();
        Assert.AreEqual(UpdateStage.Failed, model.State.Stage);
        Assert.AreEqual("offline", model.State.Text);
        Assert.IsFalse(model.State.IsBusy);
    }

    [TestMethod]
    public async Task DoesNothingWithoutAnOffer()
    {
        var model = new UpdateModel(new FakeUpdateNetwork(), "26.12.03.07", Folder(), _ => { });
        await model.InstallAsync();
        Assert.AreEqual(UpdateStage.Idle, model.State.Stage);
    }

    [TestMethod]
    public async Task TellsTheWindowWhenTheStateChanges()
    {
        var model = new UpdateModel(new FakeUpdateNetwork(), "26.12.03.07", Folder(), _ => { });
        var changes = 0;
        model.Changed += (_, _) => changes++;
        await model.CheckAsync();
        Assert.AreEqual(2, changes);
    }
}
