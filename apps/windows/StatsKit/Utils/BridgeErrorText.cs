using Stats.Bridge;

namespace Stats.Kit.Utils;

public static class BridgeErrorText
{
    public static string MessageOf(UniffiException error) => Describe(error);

    private static string Describe(UniffiException error) =>
        error switch
        {
            BridgeException.Probe probe => probe.message,
            _ => error.Message,
        };
}
