using System;
using System.IO;
using System.Net.Http;
using System.Threading;
using System.Threading.Tasks;
using Swarx.Bridge;
using Swarx.Kit.Utils;

namespace Swarx.Kit;

public sealed class UpdateModel(IUpdateNetwork network, string currentVersion, string folder, Action<string> install)
{
    private static readonly TimeSpan OneDay = TimeSpan.FromDays(1);
    private readonly UpdateService service = new();
    private CancellationTokenSource? daily;

    public event EventHandler? Changed;

    public UpdateState State { get; private set; } = UpdateState.Idle;

    public async Task CheckAsync()
    {
        Show(UpdateState.Checking());
        Show(await CheckedStateAsync());
    }

    public async Task InstallAsync() => Show(await InstalledStateAsync(State));

    public void SetDaily(bool enabled)
    {
        daily?.Cancel();
        daily = DailyLoop(enabled);
    }

    private CancellationTokenSource? DailyLoop(bool enabled)
    {
        if (!enabled)
        {
            return null;
        }
        var source = new CancellationTokenSource();
        _ = CheckEveryDayAsync(source.Token);
        return source;
    }

    private async Task CheckEveryDayAsync(CancellationToken token)
    {
        while (!token.IsCancellationRequested)
        {
            await CheckAsync();
            await Task.Delay(OneDay, token).ConfigureAwait(ConfigureAwaitOptions.SuppressThrowing | ConfigureAwaitOptions.ContinueOnCapturedContext);
        }
    }

    private void Show(UpdateState state)
    {
        State = state;
        Changed?.Invoke(this, EventArgs.Empty);
    }

    private async Task<UpdateState> CheckedStateAsync()
    {
        try
        {
            var answer = await network.TextAsync(new Uri(service.LatestReleaseUrl()));
            return UpdateState.From(service.Offer(answer, currentVersion));
        }
        catch (Exception error) when (IsUpdateFailure(error))
        {
            return UpdateState.Failed(MessageOf(error));
        }
    }

    private async Task<UpdateState> InstalledStateAsync(UpdateState current)
    {
        if (current.Offer is not { } offer)
        {
            return current;
        }
        Show(UpdateState.Downloading(offer));
        return await StartedStateAsync(offer);
    }

    private async Task<UpdateState> StartedStateAsync(AvailableUpdate offer)
    {
        try
        {
            install(await VerifiedPackageAsync(offer));
            return UpdateState.Started(offer);
        }
        catch (Exception error) when (IsUpdateFailure(error))
        {
            return UpdateState.Failed(MessageOf(error));
        }
    }

    private async Task<string> VerifiedPackageAsync(AvailableUpdate offer)
    {
        var checksums = await network.TextAsync(new Uri(offer.ChecksumsUrl));
        Directory.CreateDirectory(folder);
        var package = Path.Combine(folder, offer.PackageName);
        await network.DownloadAsync(new Uri(offer.PackageUrl), package);
        RequireMatch(service.PackageMatches(package, checksums, offer.PackageName), package);
        return package;
    }

    private static void RequireMatch(bool matches, string package)
    {
        if (matches)
        {
            return;
        }
        File.Delete(package);
        throw new InvalidDataException(SwarxText.UpdateChecksumMismatch);
    }

    private static bool IsUpdateFailure(Exception error) =>
        error is UniffiException or HttpRequestException or IOException or InvalidDataException or UriFormatException or UnauthorizedAccessException or TaskCanceledException;

    private static string MessageOf(Exception error) =>
        error switch
        {
            UniffiException bridge => BridgeErrorText.MessageOf(bridge),
            _ => error.Message,
        };
}
