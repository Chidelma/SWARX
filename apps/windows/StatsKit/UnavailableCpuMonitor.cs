using Stats.Bridge;

namespace Stats.Kit;

public sealed class UnavailableCpuMonitor(string message) : ICpuMonitor
{
    public CpuLoad ReadLoad() => throw new BridgeException.Probe(message);
}
