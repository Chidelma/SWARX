import Foundation
import SwarxBridge
import Testing

@testable import SwarxKit

struct ForecastLabelTests {
    private static let start = Date(timeIntervalSince1970: 1_800_000_000)
    private static let points = [GraphCoordinate(x: 0, y: 0.5), GraphCoordinate(x: 1, y: 1)]

    @Test func namesTheTimeTheBatteryRunsOut() {
        let forecast = ChargeForecast(minutesLeft: 90, filling: false, points: Self.points)
        let time = Self.start.addingTimeInterval(5_400).formatted(date: .omitted, time: .shortened)
        #expect(ForecastLabel.endText(forecast, from: Self.start) == "Empty at \(time)")
    }

    @Test func namesTheTimeTheBatteryIsFull() {
        let forecast = ChargeForecast(minutesLeft: 30, filling: true, points: Self.points)
        let time = Self.start.addingTimeInterval(1_800).formatted(date: .omitted, time: .shortened)
        #expect(ForecastLabel.endText(forecast, from: Self.start) == "Full at \(time)")
    }

    @Test func aBatteryReadingCarriesItsForecast() {
        let forecast = ChargeForecast(minutesLeft: 30, filling: true, points: Self.points)
        let load = BatteryLoad(
            percentText: "50%", stateText: "Charging", timeText: "30 min", fraction: 0.5, forecast: forecast)
        #expect(load.forecast == forecast)
    }

    @Test func otherReadingsHaveNoForecast() {
        let load = CpuLoad(
            percentText: "", userText: "", systemText: "", fraction: 0.1, coreFractions: [], coresText: "--")
        #expect(load.forecast == nil)
    }
}
