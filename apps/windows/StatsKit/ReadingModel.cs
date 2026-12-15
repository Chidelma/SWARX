using System;
using System.ComponentModel;
using Stats.Bridge;
using Stats.Kit.Utils;

namespace Stats.Kit;

public sealed class ReadingModel(Func<MeterPresentation> read) : INotifyPropertyChanged
{
    public event PropertyChangedEventHandler? PropertyChanged;

    public MeterPresentation Presentation { get; private set; } = MeterPresentation.Waiting;

    public void Refresh()
    {
        Presentation = ReadPresentation();
        Notify(nameof(Presentation));
    }

    private MeterPresentation ReadPresentation()
    {
        try
        {
            return read();
        }
        catch (UniffiException error)
        {
            return MeterPresentation.FromFailure(BridgeErrorText.MessageOf(error));
        }
    }

    private void Notify(string propertyName) => PropertyChanged?.Invoke(this, new PropertyChangedEventArgs(propertyName));
}
