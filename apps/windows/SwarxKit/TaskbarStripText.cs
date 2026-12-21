using System;
using System.Collections.Generic;
using System.Linq;
using System.Text.RegularExpressions;
using Swarx.Bridge;

namespace Swarx.Kit;

public static class TaskbarStripText
{
    public static IReadOnlyList<StripColumn> For(MeterList meters, Func<int, bool> isShown) =>
        ShownMeters(meters, isShown).Select(Column).ToList();

    private static IEnumerable<MeterDefinition> ShownMeters(MeterList meters, Func<int, bool> isShown) =>
        meters.Meters.Where((meter, index) => meter.ShowsOnBar && isShown(index));

    private static StripColumn Column(MeterDefinition meter) => Column(meter.Icon, meter.Model.Presentation);

    private static StripColumn Column(IReadOnlyList<IconShape> icon, MeterPresentation presentation) =>
        new(icon, Segments(presentation.BarTop, TopLevel(presentation), presentation), Segments(presentation.BarDetail, MeterLevel.Normal, presentation))
        {
            UnderIcon = Segments(presentation.BarIconValue, presentation.Level, presentation),
        };

    private static MeterLevel TopLevel(MeterPresentation presentation) =>
        presentation.BarIconValue.Length > 0 ? MeterLevel.Normal : presentation.Level;

    private static List<StripSegment> Segments(string text, MeterLevel level, MeterPresentation presentation) =>
        MarkPattern(presentation).Split(text)
            .Where(HasText)
            .Select(piece => new StripSegment(piece, ToneOf(piece, level, presentation)))
            .ToList();

    private static Regex MarkPattern(MeterPresentation presentation) =>
        new($"({Regex.Escape(presentation.FirstMark)}|{Regex.Escape(presentation.SecondMark)})");

    private static bool HasText(string piece) => piece.Length > 0;

    private static StripTone ToneOf(string piece, MeterLevel level, MeterPresentation presentation)
    {
        if (piece == presentation.FirstMark)
        {
            return StripTone.Download;
        }
        return piece == presentation.SecondMark ? StripTone.Upload : LevelTone(level);
    }

    private static StripTone LevelTone(MeterLevel level) => level switch
    {
        MeterLevel.High => StripTone.High,
        MeterLevel.Critical => StripTone.Critical,
        _ => StripTone.Normal,
    };
}
