using Swarx.Bridge;

namespace Swarx.Kit.Tests;

public sealed class FailingHostService(string message) : IHostService
{
    public HostOverview ReadOverview() => throw new BridgeException.Probe(message);
}
