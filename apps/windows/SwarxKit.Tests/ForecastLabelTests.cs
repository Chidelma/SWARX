using System;
using System.Globalization;
using Microsoft.VisualStudio.TestTools.UnitTesting;
using Swarx.Bridge;

namespace Swarx.Kit.Tests;

[TestClass]
public sealed class ForecastLabelTests
{
    private static readonly DateTime Start = new(2026, 12, 16, 9, 0, 0);

    private static ChargeForecast Forecast(uint minutes, bool filling) =>
        new(minutes, filling, [new GraphCoordinate(0, 0.5), new GraphCoordinate(1, 1)]);

    private static string TimeAfter(int minutes) => Start.AddMinutes(minutes).ToString("t", CultureInfo.CurrentCulture);

    [TestMethod]
    public void NamesTheTimeTheBatteryRunsOut() =>
        Assert.AreEqual($"Empty at {TimeAfter(90)}", ForecastLabel.EndText(Forecast(90, false), Start));

    [TestMethod]
    public void NamesTheTimeTheBatteryIsFull() =>
        Assert.AreEqual($"Full at {TimeAfter(30)}", ForecastLabel.EndText(Forecast(30, true), Start));

    [TestMethod]
    public void SaysNothingWithoutAForecast() =>
        Assert.AreEqual(string.Empty, ForecastLabel.EndText(null, Start));

    [TestMethod]
    public void ABatteryWithAForecastShowsIt()
    {
        var presentation = MeterPresentation.FromBattery(new BatteryLoad("50%", "On battery", "1 h 30 min", 0.5, Forecast(90, false)));
        Assert.IsTrue(presentation.ShowsForecast);
        StringAssert.StartsWith(presentation.ForecastEnd, "Empty at ");
    }

    [TestMethod]
    public void ABatteryWithoutAForecastShowsNone() =>
        Assert.IsFalse(MeterPresentation.FromBattery(new BatteryLoad("100%", "Fully charged", "--", 1, null)).ShowsForecast);

    [TestMethod]
    public void TheGraphFollowsTheForecast()
    {
        var forecast = Forecast(90, false);
        var model = new ReadingModel(() => MeterPresentation.FromBattery(new BatteryLoad("50%", "On battery", "1 h 30 min", 0.5, forecast)));
        model.Refresh();
        Assert.AreSame(forecast.Points, model.GraphPoints);
    }
}
