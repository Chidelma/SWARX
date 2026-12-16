using System;
using System.Collections.Generic;
using Swarx.Bridge;

namespace Swarx.Kit;

public sealed class ReadingModel(Func<MeterPresentation> read)
    : ObservableReading<MeterPresentation>(read, MeterPresentation.FromFailure, MeterPresentation.Waiting)
{
    private readonly HistoryRecorder history = new();
    private readonly HistoryRecorder secondHistory = new();
    private readonly JumpWatcher jumps = new();

    public IReadOnlyList<GraphCoordinate> GraphPoints { get; private set; } = [];

    public IReadOnlyList<GraphCoordinate> SecondGraphPoints { get; private set; } = [];

    public bool Jumped { get; private set; }

    protected override void Record(MeterPresentation presentation)
    {
        history.Push(presentation.HistoryFraction);
        GraphPoints = FirstPoints(presentation, history.AreaPoints(1, 1));
        Jumped = jumps.Observe(presentation.Fraction);
        RecordSecond(presentation.SecondFraction);
    }

    private static IReadOnlyList<GraphCoordinate> FirstPoints(MeterPresentation presentation, IReadOnlyList<GraphCoordinate> history) =>
        presentation.Forecast?.Points ?? history;

    private void RecordSecond(double? fraction)
    {
        if (fraction is not double value)
        {
            return;
        }
        secondHistory.Push(value);
        SecondGraphPoints = secondHistory.AreaPoints(1, 1);
    }
}
