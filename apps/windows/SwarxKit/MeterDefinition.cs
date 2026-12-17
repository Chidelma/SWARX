using System.Collections.Generic;

namespace Swarx.Kit;

public sealed record MeterDefinition(string Title, string FirstDetailName, string SecondDetailName, ReadingModel Model)
{
    public string ThirdDetailName { get; init; } = string.Empty;

    public IReadOnlyList<IconShape> Icon { get; init; } = MeterIcon.None;

    public bool ShowsOnBar { get; init; } = true;
}
