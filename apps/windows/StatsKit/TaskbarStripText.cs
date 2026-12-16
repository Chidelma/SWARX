using System;
using System.Collections.Generic;
using System.Linq;
using System.Text.RegularExpressions;
using Stats.Bridge;

namespace Stats.Kit;

public static class TaskbarStripText
{
    private const string DownArrow = "↓";
    private const string UpArrow = "↑";
    private static readonly Regex ArrowPattern = new("([↓↑])");

    public static IReadOnlyList<StripColumn> For(MeterList meters, Func<int, bool> isShown) =>
        ShownMeters(meters, isShown).Select(Column).ToList();

    private static IEnumerable<MeterDefinition> ShownMeters(MeterList meters, Func<int, bool> isShown) =>
        meters.Meters.Where((_, index) => isShown(index));

    private static StripColumn Column(MeterDefinition meter) =>
        new(meter.Icon, ValueSegments(meter.Model.Presentation).ToList());

    private static IEnumerable<StripSegment> ValueSegments(MeterPresentation presentation) =>
        ArrowPattern.Split(presentation.HeadlineText)
            .Where(HasText)
            .Select(piece => new StripSegment(piece, ToneOf(piece, presentation.Level)));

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
