import SwiftUI
import WidgetKit

struct TodayWidget: Widget {
    var body: some WidgetConfiguration {
        StaticConfiguration(kind: "today", provider: TodayProvider()) { entry in
            TodayView(entry: entry)
                .containerBackground(.background, for: .widget)
        }
        .configurationDisplayName("Today")
        .description("Today's steps, distance, active energy and flights climbed.")
        .supportedFamilies([.systemSmall, .systemMedium, .accessoryCircular, .accessoryRectangular, .accessoryInline])
    }
}

struct TodayEntry: TimelineEntry {
    enum Content: Equatable {
        case day(HealthDay)
        /// The person hasn't answered the Health sheet yet.
        case needsAccess
        /// Health couldn't be read and nothing from today is saved (a locked iPhone, mostly).
        case unreadable
    }
    var date: Date
    var content: Content
}

struct TodayProvider: TimelineProvider {
    func placeholder(in context: Context) -> TodayEntry { TodayEntry(date: .now, content: .day(.sample)) }

    func getSnapshot(in context: Context, completion: @escaping (TodayEntry) -> Void) {
        if context.isPreview { return completion(placeholder(in: context)) }
        Task { completion(await Self.current(.now)) }
    }

    func getTimeline(in context: Context, completion: @escaping (Timeline<TodayEntry>) -> Void) {
        Task {
            let now = Date.now
            let entry = await Self.current(now)
            var entries = [entry]
            // Yesterday's total never stands under "today": at midnight the count starts over.
            let calendar = Calendar.current
            if case .day = entry.content,
               let midnight = calendar.date(byAdding: .day, value: 1, to: calendar.startOfDay(for: now)) {
                entries.append(TodayEntry(date: midnight, content: .day(.empty(at: midnight))))
            }
            // A wish, not a promise: iOS gives a widget a few dozen reloads a day.
            completion(Timeline(entries: entries, policy: .after(now.addingTimeInterval(15 * 60))))
        }
    }

    private static let saved = "lastDay"

    static func current(_ now: Date) async -> TodayEntry {
        if await HealthReader.needsToAsk() { return TodayEntry(date: now, content: .needsAccess) }
        if let day = try? await HealthReader.today(now: now) {
            UserDefaults.standard.set(try? JSONEncoder().encode(day), forKey: saved)
            return TodayEntry(date: now, content: .day(day))
        }
        // Health is sealed while the iPhone is locked: keep today's last numbers.
        if let data = UserDefaults.standard.data(forKey: saved),
           let day = try? JSONDecoder().decode(HealthDay.self, from: data),
           Calendar.current.isDate(day.readAt, inSameDayAs: now) {
            return TodayEntry(date: now, content: .day(day))
        }
        return TodayEntry(date: now, content: .unreadable)
    }
}
