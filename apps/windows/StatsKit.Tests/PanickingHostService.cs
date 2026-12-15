using Stats.Bridge;

namespace Stats.Kit.Tests;

public sealed class PanickingHostService(string message) : IHostService
{
    public HostOverview ReadOverview() => throw new PanicException(message);
}
