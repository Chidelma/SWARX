import StatsBridge
import StatsKit
import Testing

@MainActor
struct CpuLoadModelTests {
    private static let load = CpuLoad(totalText: "42%", userText: "30%", systemText: "12%", totalFraction: 0.42)

    @Test func waitsForTheFirstReading() {
        let model = CpuLoadModel { FixedCpuMonitor(load: Self.load) }
        #expect(model.state == .waiting)
        #expect(model.menuBarText == "--")
    }

    @Test func showsTheLatestReading() {
        let model = CpuLoadModel { FixedCpuMonitor(load: Self.load) }
        model.refresh()
        #expect(model.state == .loaded(Self.load))
        #expect(model.menuBarText == "42%")
    }

    @Test func readsTheLoadOfThisComputer() throws {
        let model = CpuLoadModel { try CpuMonitor() }
        model.refresh()
        guard case .loaded(let load) = model.state else {
            Issue.record("expected a CPU load, got \(model.state)")
            return
        }
        #expect((0...1).contains(load.totalFraction))
    }

    @Test func showsWhyTheMonitorCouldNotStart() {
        let model = CpuLoadModel { throw BridgeError.Probe(message: "no access") }
        model.refresh()
        #expect(model.state == .failed("no access"))
        #expect(model.menuBarText == "--")
    }
}
