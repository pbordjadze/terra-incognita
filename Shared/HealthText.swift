import Foundation

/// The day's numbers as words, in the iPhone's language, region and units.
extension HealthDay {
    var stepsText: String { steps.formatted(.number.precision(.fractionLength(0))) }
    var flightsText: String { flights.formatted(.number.precision(.fractionLength(0))) }
    var energyText: String { kilocalories.formatted(.number.precision(.fractionLength(0))) }

    private static var usesMiles: Bool { Locale.current.measurementSystem != .metric }
    var distanceText: String {
        let unit: UnitLength = Self.usesMiles ? .miles : .kilometers
        return Measurement(value: meters, unit: UnitLength.meters).converted(to: unit).value
            .formatted(.number.precision(.fractionLength(1)))
    }
    var distanceUnit: String { Self.usesMiles ? "mi" : "km" }
}
