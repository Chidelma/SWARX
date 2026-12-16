using System;
using System.Globalization;
using Swarx.Bridge;

namespace Swarx.Kit;

public static class ForecastLabel
{
    private const string ShortTime = "t";

    public static string EndText(ChargeForecast? forecast, DateTime now)
    {
        if (forecast is null)
        {
            return string.Empty;
        }
        return TextFor(forecast.Filling, now.AddMinutes(forecast.MinutesLeft).ToString(ShortTime, CultureInfo.CurrentCulture));
    }

    private static string TextFor(bool filling, string time) => filling ? SwarxText.FullAt(time) : SwarxText.EmptyAt(time);
}
