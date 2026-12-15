using System;
using System.Collections.Generic;
using Stats.Bridge;

namespace Stats.Kit;

public sealed class ReadingModel(Func<MeterPresentation> read)
    : ObservableReading<MeterPresentation>(read, MeterPresentation.FromFailure, MeterPresentation.Waiting)
{
    private readonly HistoryRecorder history = new();

    public IReadOnlyList<GraphCoordinate> GraphPoints { get; private set; } = [];

    protected override void Record(MeterPresentation presentation)
    {
        history.Push(presentation.Fraction);
        GraphPoints = history.AreaPoints(1, 1);
    }
}
