using System;
using System.ComponentModel;
using Swarx.Bridge;
using Swarx.Kit.Utils;

namespace Swarx.Kit;

public class ObservableReading<T>(Func<T> read, Func<string, T> failure, T waiting) : INotifyPropertyChanged
{
    public event PropertyChangedEventHandler? PropertyChanged;

    public T Presentation { get; private set; } = waiting;

    public void Refresh() => Show(ReadNext());

    public T ReadNext() => ReadPresentation();

    public void Show(T presentation)
    {
        Presentation = presentation;
        Record(presentation);
        Notify(nameof(Presentation));
    }

    protected virtual void Record(T presentation)
    {
    }

    private T ReadPresentation()
    {
        try
        {
            return read();
        }
        catch (UniffiException error)
        {
            return failure(BridgeErrorText.MessageOf(error));
        }
    }

    private void Notify(string propertyName) => PropertyChanged?.Invoke(this, new PropertyChangedEventArgs(propertyName));
}
