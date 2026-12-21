using System;
using System.Collections.Generic;
using System.Linq;
using Swarx.Bridge;

namespace Swarx.Kit;

public sealed record MeterPresentation(string HeadlineText, string FirstDetail, string SecondDetail, double Fraction, string Message)
{
    private const string EmptyText = "--";
    private const char PercentSign = '%';
    private const string DownArrow = "\u2193";
    private const string UpArrow = "\u2191";

    public static MeterPresentation Waiting { get; } = new(EmptyText, EmptyText, EmptyText, 0, string.Empty);

    public IReadOnlyList<double> CoreFractions { get; init; } = [];

    public MeterLevel Level { get; init; } = MeterLevel.Normal;

    public string ThirdDetail { get; init; } = string.Empty;

    public string BarValue { get; init; } = string.Empty;

    public string BarDetail { get; init; } = string.Empty;

    public string BarIconValue { get; init; } = string.Empty;

    public string FirstMark { get; init; } = DownArrow;

    public string SecondMark { get; init; } = UpArrow;

    public string BarTop => BarValue.Length > 0 ? BarValue : HeadlineText;

    public double? FirstFraction { get; init; }

    public double? SecondFraction { get; init; }

    public ChargeForecast? Forecast { get; init; }

    public string ForecastEnd { get; init; } = string.Empty;

    public bool ShowsForecast => Forecast is not null;

    public double HistoryFraction => FirstFraction ?? Fraction;

    public bool ShowsSeries => SecondFraction is not null;

    public bool ShowsCores => CoreFractions.Count > 0;

    public bool ShowsDetails => Message.Length == 0;

    public bool ShowsMessage => Message.Length > 0;

    public string IconText => HeadlineText.TrimEnd(PercentSign);

    public static MeterPresentation FromCpu(CpuLoad load) =>
        new(load.PercentText, load.UserText, load.SystemText, load.Fraction, string.Empty) { CoreFractions = load.CoreFractions, Level = LevelScale.Of(load.Fraction), BarDetail = load.CoresText };

    public static MeterPresentation FromMemory(MemoryLoad load) =>
        new(load.PercentText, load.UsedText, load.PressureText, load.Fraction, string.Empty) { Level = LevelScale.Of(load.Fraction), BarDetail = load.UsedText };

    public static MeterPresentation FromNetwork(NetworkLoad load) =>
        new(load.HeadlineText, load.DownloadText, load.UploadText, load.Fraction, string.Empty) { ThirdDetail = load.InterfaceText, FirstFraction = load.DownloadFraction, SecondFraction = load.UploadFraction, BarValue = DownArrow + load.DownloadText, BarDetail = UpArrow + load.UploadText };

    public static MeterPresentation FromDisk(DiskLoad load) =>
        new(load.PercentText, load.ReadText, load.WriteText, load.Fraction, string.Empty) { ThirdDetail = load.FreeText, Level = LevelScale.Of(load.Fraction), FirstFraction = load.ReadFraction, SecondFraction = load.WriteFraction, BarValue = load.ReadMark + load.ReadText, BarDetail = load.WriteMark + load.WriteText, BarIconValue = load.PercentText, FirstMark = load.ReadMark, SecondMark = load.WriteMark };

    public static MeterPresentation FromBattery(BatteryLoad load) =>
        new(load.PercentText, load.StateText, load.TimeText, load.Fraction, string.Empty) { Forecast = load.Forecast, ForecastEnd = ForecastLabel.EndText(load.Forecast, DateTime.Now) };

    public static MeterPresentation FromGpu(GpuLoad load) =>
        new(load.PercentText, load.MemoryText, load.PeakText, load.Fraction, string.Empty) { Level = LevelScale.Of(load.Fraction), BarDetail = load.InUseText };

    public static MeterPresentation FromFailure(string message) =>
        new(EmptyText, EmptyText, EmptyText, 0, message);

    public bool Equals(MeterPresentation? other) => other is not null && SameValues(other);

    public override int GetHashCode() => HashCode.Combine(HeadlineText, FirstDetail, SecondDetail, Fraction, Message);

    private bool SameValues(MeterPresentation other) =>
        (HeadlineText, FirstDetail, SecondDetail, Fraction, Message) == (other.HeadlineText, other.FirstDetail, other.SecondDetail, other.Fraction, other.Message)
        && Level == other.Level
        && ThirdDetail == other.ThirdDetail
        && BarValue == other.BarValue
        && BarDetail == other.BarDetail
        && BarIconValue == other.BarIconValue
        && FirstMark == other.FirstMark
        && SecondMark == other.SecondMark
        && FirstFraction == other.FirstFraction
        && SecondFraction == other.SecondFraction
        && ShowsForecast == other.ShowsForecast
        && ForecastEnd == other.ForecastEnd
        && CoreFractions.SequenceEqual(other.CoreFractions);
}
