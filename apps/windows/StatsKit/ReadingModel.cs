using System;

namespace Stats.Kit;

public sealed class ReadingModel(Func<MeterPresentation> read)
    : ObservableReading<MeterPresentation>(read, MeterPresentation.FromFailure, MeterPresentation.Waiting);
