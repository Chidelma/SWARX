using Stats.Bridge;

namespace Stats.Kit.Tests;

public sealed class FixedCpuMonitor(CpuLoad load) : ICpuMonitor
{
    public CpuLoad ReadLoad() => load;
}
