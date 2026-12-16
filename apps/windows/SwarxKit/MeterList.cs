using System.Collections.Generic;
using System.Linq;

namespace Swarx.Kit;

public sealed class MeterList(IReadOnlyList<MeterDefinition> meters)
{
    public IReadOnlyList<MeterDefinition> Meters => meters;

    public IReadOnlyList<MeterDefinition> BarMeters => meters.Where(meter => meter.ShowsOnBar).ToList();

    public string ToolTip => StatusText.ToolTip(meters);

    public int TrayIndex { get; set; }

    public string IconText => meters[TrayIndex].Model.Presentation.IconText;

    public bool TrayJumped => meters[TrayIndex].Model.Jumped;

    public void Refresh()
    {
        foreach (var meter in meters)
        {
            meter.Model.Refresh();
        }
    }
}
