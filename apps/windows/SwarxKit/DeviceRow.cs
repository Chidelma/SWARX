using Swarx.Bridge;

namespace Swarx.Kit;

public sealed record DeviceRow(string Name, string PercentText)
{
    public static DeviceRow FromItem(DeviceBatteryItem item) => new(item.Name, item.PercentText);
}
