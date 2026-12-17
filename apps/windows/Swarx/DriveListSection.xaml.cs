using Microsoft.UI.Xaml.Controls;
using Swarx.Kit;

namespace Swarx;

public sealed partial class DriveListSection : UserControl
{
    public DriveListSection(DriveListModel model)
    {
        Model = model;
        InitializeComponent();
    }

    public DriveListModel Model { get; }
}
