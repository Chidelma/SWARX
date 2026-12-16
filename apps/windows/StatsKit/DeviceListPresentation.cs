using System.Collections.Generic;
using System.Linq;
using Stats.Bridge;

namespace Stats.Kit;

public sealed record DeviceListPresentation(string HeadlineText, IReadOnlyList<DeviceRow> Rows, string Message)
{
    private const string EmptyText = "--";

    public static DeviceListPresentation Waiting { get; } = new(EmptyText, [], string.Empty);

    public bool ShowsMessage => Message.Length > 0;

    public bool HasDevices => Rows.Count > 0;

    public static DeviceListPresentation FromList(DeviceBatteryList list) =>
        new(list.HeadlineText, list.Items.Select(DeviceRow.FromItem).ToList(), list.MessageText);

    public static DeviceListPresentation FromFailure(string message) => new(EmptyText, [], message);
}
