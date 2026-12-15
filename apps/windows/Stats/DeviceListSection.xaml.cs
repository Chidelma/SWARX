using Microsoft.UI.Xaml.Controls;
using Stats.Kit;

namespace Stats;

public sealed partial class DeviceListSection : UserControl
{
    public DeviceListSection(DeviceListModel model)
    {
        Model = model;
        InitializeComponent();
    }

    public DeviceListModel Model { get; }
}
