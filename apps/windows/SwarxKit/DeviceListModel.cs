using System;

namespace Swarx.Kit;

public sealed class DeviceListModel(Func<DeviceListPresentation> read)
    : ObservableReading<DeviceListPresentation>(read, DeviceListPresentation.FromFailure, DeviceListPresentation.Waiting);
