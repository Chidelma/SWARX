namespace Swarx.Kit;

public sealed record MeterDefinition(string Title, string FirstDetailName, string SecondDetailName, ReadingModel Model)
{
    public string ThirdDetailName { get; init; } = string.Empty;

    public string Icon { get; init; } = string.Empty;

    public bool ShowsOnBar { get; init; } = true;
}
