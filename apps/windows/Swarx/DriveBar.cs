using Microsoft.UI.Xaml;

namespace Swarx;

public static class DriveBar
{
    public static GridLength Length(double share) => new(share, GridUnitType.Star);
}
