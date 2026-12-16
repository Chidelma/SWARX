import SwarxBridge
import SwarxKit
import Testing

@MainActor
struct ReadingModelTests {
    private static let load = CpuLoad(
        percentText: "42%", userText: "30%", systemText: "12%", fraction: 0.42, coreFractions: [0.5, 0.25],
        coresText: "--")

    @Test func waitsForTheFirstReading() {
        let model = ReadingModel { Self.load }
        #expect(model.state == .waiting)
        #expect(model.menuBarText == "--")
    }

    @Test func showsTheLatestReading() {
        let model = ReadingModel { Self.load }
        model.refresh()
        #expect(model.state == .loaded(Self.load))
        #expect(model.menuBarText == "42%")
    }

    @Test func showsWhyAReadingFailed() {
        let model = ReadingModel<CpuLoad> { throw BridgeError.Probe(message: "no access") }
        model.refresh()
        #expect(model.state == .failed("no access"))
        #expect(model.menuBarText == "--")
    }

    @Test func readsTheCpuLoadOfThisComputer() {
        let monitor = CpuMonitor()
        let model = ReadingModel(read: monitor.readLoad)
        model.refresh()
        #expect(model.menuBarText.hasSuffix("%"))
    }

    @Test func readsTheMemoryLoadOfThisComputer() {
        let monitor = MemoryMonitor()
        let model = ReadingModel(read: monitor.readLoad)
        model.refresh()
        #expect(model.menuBarText.hasSuffix("%"))
    }

    @Test func readsTheNetworkLoadOfThisComputer() {
        let monitor = NetworkMonitor()
        let model = ReadingModel(read: monitor.readLoad)
        model.refresh()
        #expect(model.menuBarText.contains("B/s"))
    }

    @Test func readsTheDiskLoadOfThisComputer() {
        let monitor = DiskMonitor()
        let model = ReadingModel(read: monitor.readLoad)
        model.refresh()
        #expect(model.menuBarText.hasSuffix("%"))
    }

    @Test func readsTheGpuLoadOfThisComputer() {
        let monitor = GpuMonitor()
        let model = ReadingModel(read: monitor.readLoad)
        model.refresh()
        #expect(model.menuBarText.hasSuffix("%"))
    }

    @Test func listsGpuDetailsAsMemoryThenPeak() {
        let load = GpuLoad(percentText: "25%", memoryText: "--", inUseText: "--", peakText: "50%", fraction: 0.25)
        #expect(load.detailValues == ["--", "50%"])
    }

    @Test func showsOneBarPerCore() {
        #expect(Self.load.barFractions == [0.5, 0.25])
    }

    @Test func showsNoBarsForOtherMeters() {
        let list = DeviceBatteryList(headlineText: "None", items: [], messageText: "")
        #expect(list.barFractions.isEmpty)
    }

    @Test func reportsAJumpInTheReading() {
        let busy = CpuLoad(
            percentText: "90%", userText: "80%", systemText: "10%", fraction: 0.9, coreFractions: [], coresText: "--")
        var loads = [Self.load, busy]
        let model = ReadingModel(read: { loads.removeFirst() })
        model.refresh()
        #expect(!model.jumped)
        model.refresh()
        #expect(model.jumped)
    }

    @Test func recordsTheHistoryOfLoadedReadings() {
        let list = DeviceBatteryList(headlineText: "None", items: [], messageText: "")
        let model = ReadingModel(read: { list })
        model.refresh()
        #expect(model.graphPoints.count == 3)
    }

    @Test func keepsNoHistoryForFailedReadings() {
        let model = ReadingModel<DeviceBatteryList>(read: { throw BridgeError.Probe(message: "no access") })
        model.refresh()
        #expect(model.graphPoints.isEmpty)
    }

    @Test func listsTheDeviceBatteriesOfThisComputer() {
        let monitor = DeviceBatteryMonitor()
        let model = ReadingModel(read: monitor.readList)
        model.refresh()
        #expect(model.menuBarText != "--")
    }

    @Test func listsEachDeviceWithItsPercent() {
        let item = DeviceBatteryItem(name: "Keyboard", percentText: "81%", fraction: 0.81)
        let list = DeviceBatteryList(headlineText: "1 device", items: [item], messageText: "")
        #expect(list.detailValues == ["Keyboard 81%"])
        #expect(list.headlineText == "1 device")
    }

    @Test func listsBatteryDetailsAsStateThenTime() {
        let load = BatteryLoad(percentText: "50%", stateText: "Charging", timeText: "45 min", fraction: 0.5)
        #expect(load.detailValues == ["Charging", "45 min"])
        #expect(load.headlineText == "50%")
    }

    @Test func listsDiskDetailsAsReadThenWriteThenFree() {
        let load = DiskLoad(
            percentText: "75%", freeText: "1 GB", ratesText: "\u{2193}0.00 \u{2191}0.00 MB/s",
            activityText: "0 B/s / 2.0 KB/s", readText: "0 B/s",
            writeText: "2.0 KB/s", fraction: 0.75, readFraction: 0, writeFraction: 1)
        #expect(load.detailValues == ["0 B/s", "2.0 KB/s", "1 GB"])
        #expect(load.historyFraction == 0)
        #expect(load.secondHistoryFraction == 1)
        #expect(load.headlineText == "75%")
    }

    @Test func listsNetworkDetailsAsDownloadThenUpload() {
        #expect(Self.network.detailValues == ["2.00 MB/s", "0.50 MB/s", "en0"])
        #expect(Self.network.headlineText == "in out")
    }

    @Test func graphsDownloadThenUpload() {
        let model = ReadingModel { Self.network }
        model.refresh()
        #expect(model.graphPoints.isEmpty == false)
        #expect(model.secondGraphPoints.isEmpty == false)
    }

    @Test func graphsOnlyOneSeriesForTheProcessor() {
        let model = ReadingModel { Self.load }
        model.refresh()
        #expect(model.secondGraphPoints.isEmpty)
    }

    private static let network = NetworkLoad(
        headlineText: "in out", downloadText: "2.00 MB/s", uploadText: "0.50 MB/s",
        activityText: "2.00 MB/s / 0.50 MB/s", interfaceText: "en0", fraction: 0.5,
        downloadFraction: 0.4, uploadFraction: 0.1)

    @Test func listsCpuDetailsAsUserThenSystem() {
        #expect(Self.load.detailValues == ["30%", "12%"])
    }

    @Test func listsMemoryDetailsAsUsedThenPressure() {
        let load = MemoryLoad(
            percentText: "75%", usedText: "12 GB", availableText: "4 GB", totalText: "16 GB",
            pressureText: "Normal", fraction: 0.75)
        #expect(load.detailValues == ["12 GB", "Normal"])
    }

    @Test func showsOnlyTheMemoryInUseInTheMenuBar() {
        let load = MemoryLoad(
            percentText: "65%", usedText: "10.4 GB", availableText: "5.6 GB", totalText: "16 GB",
            pressureText: "Normal", fraction: 0.65)
        let model = ReadingModel { load }
        model.refresh()
        #expect(model.statusBarText == "65% 10.4 GB")
        #expect(model.menuBarText == "65%")
    }

    @Test func showsTheProcessorCoresInUseInTheMenuBar() {
        let load = CpuLoad(
            percentText: "42%", userText: "30%", systemText: "12%", fraction: 0.42, coreFractions: [],
            coresText: "5 cores")
        let model = ReadingModel { load }
        model.refresh()
        #expect(model.statusBarText == "42% 5 cores")
    }

    @Test func aWaitingMeterHasANormalLevel() {
        let model = ReadingModel { Self.load }
        #expect(model.level == .normal)
    }

    @Test func aBusyProcessorIsHigh() {
        let model = ReadingModel { Self.cpu(fraction: 0.8) }
        model.refresh()
        #expect(model.level == .high)
    }

    @Test func aNearlyFullProcessorIsCritical() {
        let model = ReadingModel { Self.cpu(fraction: 0.95) }
        model.refresh()
        #expect(model.level == .critical)
    }

    @Test func aFullBatteryStaysNormal() {
        let battery = BatteryLoad(
            percentText: "95%", stateText: "Charging", timeText: "--", fraction: 0.95)
        #expect(battery.level == .normal)
    }

    private static func cpu(fraction: Double) -> CpuLoad {
        CpuLoad(percentText: "", userText: "", systemText: "", fraction: fraction, coreFractions: [], coresText: "--")
    }
}
