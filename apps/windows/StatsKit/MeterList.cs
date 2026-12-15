using System.Collections.Generic;

namespace Stats.Kit;

public sealed class MeterList(IReadOnlyList<MeterDefinition> meters)
{
    public IReadOnlyList<MeterDefinition> Meters => meters;

    public string ToolTip => StatusText.ToolTip(meters);

    public int TrayIndex { get; set; }

    public string IconText => meters[TrayIndex].Model.Presentation.IconText;

    public void Refresh()
    {
        foreach (var meter in meters)
        {
            meter.Model.Refresh();
        }
    }
}
