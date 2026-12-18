using System.Collections.Generic;
using System.Diagnostics;
using System.Linq;
using Swarx.Bridge;

namespace Swarx.Kit;

public sealed class TraySetting(SettingsStore store, MeterList meters)
{
    private AppSettings settings = store.Load();

    public int SelectedIndex => BarIndex((int)settings.TrayMeter);

    public bool FlashOnJump => settings.FlashOnJump;

    public bool CheckUpdates => settings.CheckUpdates;

    public void Apply() => meters.TrayIndex = SelectedIndex;

    public bool IsShown(int index) => !settings.HiddenMeters.Contains((MeterChoice)index);

    public void SetShown(int index, bool shown)
    {
        settings = settings with { HiddenMeters = HiddenAfter((MeterChoice)index, shown) };
        Save();
    }

    private MeterChoice[] HiddenAfter(MeterChoice meter, bool shown)
    {
        var others = HiddenOtherThan(meter);
        if (!shown)
        {
            others.Add(meter);
        }
        return [.. others];
    }

    private List<MeterChoice> HiddenOtherThan(MeterChoice meter) =>
        settings.HiddenMeters.Where(hidden => hidden != meter).ToList();

    public void SetFlashOnJump(bool flashOnJump)
    {
        settings = settings with { FlashOnJump = flashOnJump };
        Save();
    }

    public void SetCheckUpdates(bool checkUpdates)
    {
        settings = settings with { CheckUpdates = checkUpdates };
        Save();
    }

    private int BarIndex(int index)
    {
        if (index < meters.BarMeters.Count)
        {
            return index;
        }
        return 0;
    }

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
            Trace.TraceWarning("Swarx could not save its settings: {0}", error.Message);
        }
    }
}
