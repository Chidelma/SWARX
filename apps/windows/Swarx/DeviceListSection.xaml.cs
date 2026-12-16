using Microsoft.UI.Xaml.Controls;
using Swarx.Kit;

namespace Swarx;

public sealed partial class DeviceListSection : UserControl
{
    public DeviceListSection(DeviceListModel model)
    {
        Model = model;
        InitializeComponent();
    }

    public DeviceListModel Model { get; }
}
