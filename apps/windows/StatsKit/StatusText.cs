namespace Stats.Kit;

public static class StatusText
{
    public static string ToolTip(MeterPresentation cpu, MeterPresentation memory) =>
        $"Stats - CPU {cpu.PercentText} - Memory {memory.PercentText}";
}
