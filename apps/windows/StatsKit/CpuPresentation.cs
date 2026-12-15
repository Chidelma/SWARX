using Stats.Bridge;

namespace Stats.Kit;

public sealed record CpuPresentation(string TotalText, string UserText, string SystemText, double Fraction, string Message)
{
    private const string EmptyText = "--";
    private const char PercentSign = '%';

    public static CpuPresentation Waiting { get; } = new(EmptyText, EmptyText, EmptyText, 0, string.Empty);

    public bool ShowsDetails => Message.Length == 0;

    public bool ShowsMessage => Message.Length > 0;

    public string IconText => TotalText.TrimEnd(PercentSign);

    public string ToolTipText => $"Stats - CPU {TotalText}";

    public static CpuPresentation FromLoad(CpuLoad load) =>
        new(load.TotalText, load.UserText, load.SystemText, load.TotalFraction, string.Empty);

    public static CpuPresentation FromFailure(string message) =>
        new(EmptyText, EmptyText, EmptyText, 0, message);
}
