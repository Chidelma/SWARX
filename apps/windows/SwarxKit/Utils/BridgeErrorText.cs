using Swarx.Bridge;

namespace Swarx.Kit.Utils;

public static class BridgeErrorText
{
    public static string MessageOf(UniffiException error) => Describe(error);

    private static string Describe(UniffiException error) =>
        error switch
        {
            BridgeException.Probe probe => probe.message,
            BridgeException.Update update => update.message,
            _ => error.Message,
        };
}
