using System.Diagnostics;
using Stats.Bridge;

namespace Stats.Kit;

public sealed class TraySetting(SettingsStore store, MeterList meters)
{
    private AppSettings settings = store.Load();

    public int SelectedIndex => (int)settings.TrayMeter;

    public void Apply() => meters.TrayIndex = SelectedIndex;

    public void Choose(int index)
    {
        settings = settings with { TrayMeter = (MeterChoice)index };
        meters.TrayIndex = index;
        Save();
    }

    private void Save()
    {
        try
        {
            store.Save(settings);
        }
        catch (UniffiException error)
        {
            Trace.TraceWarning("Stats could not save its settings: {0}", error.Message);
        }
    }
}
