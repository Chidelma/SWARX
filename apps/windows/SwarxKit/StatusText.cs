using System.Collections.Generic;
using System.Linq;

namespace Swarx.Kit;

public static class StatusText
{
    private const string Prefix = "Swarx - ";
    private const string Separator = " - ";

    public static string ToolTip(IReadOnlyList<MeterDefinition> meters) =>
        Prefix + string.Join(Separator, meters.Select(PartOf));

    private static string PartOf(MeterDefinition meter) => $"{meter.Title} {meter.Model.Presentation.HeadlineText}";
}
