using Swarx.Bridge;

namespace Swarx.Kit.Tests;

public sealed class PanickingHostService(string message) : IHostService
{
    public HostOverview ReadOverview() => throw new PanicException(message);
}
