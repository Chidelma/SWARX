namespace Stats.Kit;

public static class StatusText
{
    public static string ToolTip(MeterPresentation cpu, MeterPresentation memory, MeterPresentation network) =>
        $"Stats - CPU {cpu.HeadlineText} - Memory {memory.HeadlineText} - Network {network.HeadlineText}";
}
