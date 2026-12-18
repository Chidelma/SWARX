using Swarx.Bridge;

namespace Swarx.Kit;

public sealed record UpdateState(UpdateStage Stage, string Text, AvailableUpdate? Offer)
{
    public static UpdateState Idle { get; } = new(UpdateStage.Idle, string.Empty, null);

    public bool IsBusy => Stage is UpdateStage.Checking or UpdateStage.Downloading;

    public static UpdateState Checking() => new(UpdateStage.Checking, SwarxText.UpdateChecking, null);

    public static UpdateState Downloading(AvailableUpdate offer) => new(UpdateStage.Downloading, SwarxText.UpdateDownloading, offer);

    public static UpdateState Started(AvailableUpdate offer) => new(UpdateStage.InstallerStarted, SwarxText.UpdateRestarting, offer);

    public static UpdateState Failed(string message) => new(UpdateStage.Failed, message, null);

    internal static UpdateState From(AvailableUpdate offer) =>
        offer.IsNewer
            ? new(UpdateStage.Available, SwarxText.UpdateAvailable(offer.LatestText), offer)
            : new(UpdateStage.Current, SwarxText.UpdateCurrent(offer.LatestText), null);
}
