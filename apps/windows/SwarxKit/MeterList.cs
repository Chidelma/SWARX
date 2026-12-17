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

    public void Refresh() => ShowAll(ReadAll());

    public IReadOnlyList<MeterPresentation> ReadAll() => meters.Select(meter => meter.Model.ReadNext()).ToList();

    public void ShowAll(IReadOnlyList<MeterPresentation> readings)
    {
        for (var index = 0; index < meters.Count; index++)
        {
            meters[index].Model.Show(readings[index]);
        }
    }
}
