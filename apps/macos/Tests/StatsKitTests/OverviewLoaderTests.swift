import StatsBridge
import StatsKit
import Testing

struct OverviewLoaderTests {
    @Test func loadsTheOverviewOfThisComputer() throws {
        let service = HostService()
        let expected = try service.readOverview()
        #expect(OverviewLoader(service: service).load() == .loaded(expected))
    }

    @Test func showsTheProbeMessageWhenReadingFails() {
        let service = FailingHostService(message: "sensor offline")
        #expect(OverviewLoader(service: service).load() == .failed("sensor offline"))
    }

    @Test func describesAnyOtherError() {
        let service = CancelledHostService()
        #expect(OverviewLoader(service: service).load() == .failed("CancellationError()"))
    }
}
