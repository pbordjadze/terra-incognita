import Foundation
import HealthKit

/// One day's totals, as the widget draws them.
struct HealthDay: Codable, Equatable {
    /// Any moment of the day the totals belong to: when they were read.
    var readAt: Date
    var steps: Double
    var meters: Double
    var kilocalories: Double
    var flights: Double
    /// Steps in each hour of the day so far, midnight first.
    var hourlySteps: [Double]

    static func empty(at date: Date) -> HealthDay {
        HealthDay(readAt: date, steps: 0, meters: 0, kilocalories: 0, flights: 0, hourlySteps: [])
    }

    /// Made-up numbers, only for the widget gallery's picture and Xcode previews.
    static let sample = HealthDay(
        readAt: .now, steps: 6432, meters: 4700, kilocalories: 312, flights: 7,
        hourlySteps: [0, 0, 0, 0, 0, 0, 120, 640, 910, 210, 150, 380, 1240, 420, 180, 260, 340, 1100, 482])
}

enum HealthReader {
    static let store = HKHealthStore()

    static let steps = HKQuantityType(.stepCount)
    static let distance = HKQuantityType(.distanceWalkingRunning)
    static let energy = HKQuantityType(.activeEnergyBurned)
    static let flights = HKQuantityType(.flightsClimbed)
    static let types: Set<HKQuantityType> = [steps, distance, energy, flights]

    /// True until the person has answered the Health sheet. (Health never says what they
    /// answered: a refused type reads as if it held nothing.)
    static func needsToAsk() async -> Bool {
        let status = try? await store.statusForAuthorizationRequest(toShare: [], read: types)
        return status == .shouldRequest
    }

    /// Today's totals. Throws when Health can't be read, such as on a locked iPhone, so that a
    /// failed read is never shown as zero.
    static func today(now: Date = .now) async throws -> HealthDay {
        async let steps = total(steps, .count(), now)
        async let meters = total(distance, .meter(), now)
        async let kilocalories = total(energy, .kilocalorie(), now)
        async let flights = total(flights, .count(), now)
        async let hours = hourlySteps(now)
        return try await HealthDay(readAt: now, steps: steps, meters: meters, kilocalories: kilocalories,
                                   flights: flights, hourlySteps: hours)
    }

    private static func samples(_ type: HKQuantityType, _ now: Date) -> HKSamplePredicate<HKQuantitySample> {
        .quantitySample(type: type, predicate: HKQuery.predicateForSamples(
            withStart: Calendar.current.startOfDay(for: now), end: now, options: .strictStartDate))
    }

    /// Health's own sum, which counts steps that the iPhone and a Watch both saw only once.
    private static func total(_ type: HKQuantityType, _ unit: HKUnit, _ now: Date) async throws -> Double {
        let query = HKStatisticsQueryDescriptor(predicate: samples(type, now), options: .cumulativeSum)
        do {
            return try await query.result(for: store)?.sumQuantity()?.doubleValue(for: unit) ?? 0
        } catch let error as HKError where error.code == .errorNoData {
            return 0
        }
    }

    private static func hourlySteps(_ now: Date) async throws -> [Double] {
        let midnight = Calendar.current.startOfDay(for: now)
        let query = HKStatisticsCollectionQueryDescriptor(
            predicate: samples(steps, now), options: .cumulativeSum, anchorDate: midnight,
            intervalComponents: DateComponents(hour: 1))
        do {
            let result = try await query.result(for: store)
            var hours: [Double] = []
            result.enumerateStatistics(from: midnight, to: now) { hour, _ in
                hours.append(hour.sumQuantity()?.doubleValue(for: .count()) ?? 0)
            }
            return hours
        } catch let error as HKError where error.code == .errorNoData {
            return []
        }
    }
}
