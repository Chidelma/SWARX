using Stats.Bridge;

namespace Stats.Kit;

public sealed record OverviewPresentation(string Title, string ProcessorCountText, string MemoryText, string FailureMessage)
{
    private const string FailureTitle = "Stats";

    private const string Separator = " \u00B7 ";

    public bool ShowsDetails => FailureMessage.Length == 0;

    public string Summary => string.Join(Separator, Title, StatsText.CoreCount(ProcessorCountText), MemoryText);

    public bool ShowsFailure => FailureMessage.Length > 0;

    public static OverviewPresentation FromOverview(HostOverview overview) =>
        new(overview.Model, overview.ProcessorCountText, overview.MemoryText, string.Empty);

    public static OverviewPresentation FromFailure(string message) =>
        new(FailureTitle, string.Empty, string.Empty, message);
}
