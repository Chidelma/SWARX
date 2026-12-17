using System;

namespace Swarx.Kit;

public sealed class DriveListModel(Func<DriveListPresentation> read)
    : ObservableReading<DriveListPresentation>(read, DriveListPresentation.FromFailure, DriveListPresentation.Waiting);
