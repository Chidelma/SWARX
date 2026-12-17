import Foundation
import SwarxBridge

public enum ForecastLabel {
    private static let secondsPerMinute = 60.0

    public static func endText(_ forecast: ChargeForecast, from now: Date) -> String {
        let time = endTime(forecast, from: now).formatted(date: .omitted, time: .shortened)
        return forecast.filling ? SwarxText.fullAt(time) : SwarxText.emptyAt(time)
    }

    private static func endTime(_ forecast: ChargeForecast, from now: Date) -> Date {
        now.addingTimeInterval(Double(forecast.minutesLeft) * secondsPerMinute)
    }
}
