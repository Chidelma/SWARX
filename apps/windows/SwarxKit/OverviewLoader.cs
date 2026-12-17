using System.Diagnostics;
using Swarx.Bridge;
using Swarx.Kit.Utils;

namespace Swarx.Kit;

public sealed class OverviewLoader(IHostService service)
{
    public OverviewPresentation Load() => ReadPresentation();

    private OverviewPresentation ReadPresentation()
    {
        try
        {
            return OverviewPresentation.FromOverview(service.ReadOverview());
        }
        catch (UniffiException error)
        {
            return Failed(BridgeErrorText.MessageOf(error));
        }
    }

    private static OverviewPresentation Failed(string message)
    {
        Trace.TraceWarning("Swarx could not read the host overview: {0}", message);
        return OverviewPresentation.FromFailure(message);
    }
}
