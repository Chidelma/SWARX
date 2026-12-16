using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Threading;
using System.Threading.Tasks;
using Microsoft.UI.Dispatching;
using Swarx.Kit;

namespace Swarx;

public sealed class BackgroundRefresh(MeterList meters, DeviceListModel devices, Action shown)
{
    private static readonly TimeSpan DeviceInterval = TimeSpan.FromSeconds(10);
    private readonly DispatcherQueue queue = DispatcherQueue.GetForCurrentThread();
    private readonly Stopwatch sinceDevices = new();
    private int reading;

    public void Tick() => StartUnlessBusy();

    private void StartUnlessBusy()
    {
        if (Interlocked.Exchange(ref reading, 1) == 1)
        {
            return;
        }
        Task.Run(Read);
    }

    private void Read()
    {
        try
        {
            var readings = meters.ReadAll();
            var deviceList = ReadDevicesWhenDue();
            queue.TryEnqueue(() => Show(readings, deviceList));
        }
        finally
        {
            Volatile.Write(ref reading, 0);
        }
    }

    private DeviceListPresentation? ReadDevicesWhenDue()
    {
        if (sinceDevices.IsRunning && sinceDevices.Elapsed < DeviceInterval)
        {
            return null;
        }
        sinceDevices.Restart();
        return devices.ReadNext();
    }

    private void Show(IReadOnlyList<MeterPresentation> readings, DeviceListPresentation? deviceList)
    {
        meters.ShowAll(readings);
        ShowDevices(deviceList);
        shown();
    }

    private void ShowDevices(DeviceListPresentation? deviceList)
    {
        if (deviceList is null)
        {
            return;
        }
        devices.Show(deviceList);
    }
}
