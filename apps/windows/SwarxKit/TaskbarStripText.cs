using System;
using System.Collections.Generic;
using System.Linq;
using System.Text.RegularExpressions;
using Swarx.Bridge;

namespace Swarx.Kit;

public static class TaskbarStripText
{
    private const string DownArrow = "↓";
    private const string UpArrow = "↑";
    private static readonly Regex ArrowPattern = new("([↓↑])");

    public static IReadOnlyList<StripColumn> For(MeterList meters, Func<int, bool> isShown) =>
        ShownMeters(meters, isShown).Select(Column).ToList();

    private static IEnumerable<MeterDefinition> ShownMeters(MeterList meters, Func<int, bool> isShown) =>
        meters.Meters.Where((meter, index) => meter.ShowsOnBar && isShown(index));

    private static StripColumn Column(MeterDefinition meter) =>
        new(meter.Icon, Segments(meter.Model.Presentation.BarTop, meter.Model.Presentation.Level), Segments(meter.Model.Presentation.BarDetail, MeterLevel.Normal));

    private static List<StripSegment> Segments(string text, MeterLevel level) =>
        ArrowPattern.Split(text)
            .Where(HasText)
            .Select(piece => new StripSegment(piece, ToneOf(piece, level)))
            .ToList();

    private static bool HasText(string piece) => piece.Length > 0;

    private static StripTone ToneOf(string piece, MeterLevel level) => piece switch
    {
        DownArrow => StripTone.Download,
        UpArrow => StripTone.Upload,
        _ => LevelTone(level),
    };

    private static StripTone LevelTone(MeterLevel level) => level switch
    {
        MeterLevel.High => StripTone.High,
        MeterLevel.Critical => StripTone.Critical,
        _ => StripTone.Normal,
    };
}
