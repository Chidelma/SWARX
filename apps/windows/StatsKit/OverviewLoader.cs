using System.Diagnostics;
using Stats.Bridge;

namespace Stats.Kit;

public sealed class OverviewLoader(IHostService service)
{
    public OverviewPresentation Load() => ReadPresentation();

    private OverviewPresentation ReadPresentation()
    {
        try
        {
            return OverviewPresentation.FromOverview(service.ReadOverview());
        }
        catch (BridgeException.Probe error)
        {
            return Failed(error.message);
        }
        catch (UniffiException error)
        {
            return Failed(error.Message);
        }
    }

    private static OverviewPresentation Failed(string message)
    {
        Trace.TraceWarning("Stats could not read the host overview: {0}", message);
        return OverviewPresentation.FromFailure(message);
    }
}
