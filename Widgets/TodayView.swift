import SwiftUI
import WidgetKit

struct TodayView: View {
    @Environment(\.widgetFamily) private var family
    var entry: TodayEntry
    var body: some View { TodayLayout(family: family, entry: entry) }
}

/// The view for a size, apart from the environment so that the tests can draw each one.
struct TodayLayout: View {
    var family: WidgetFamily
    var entry: TodayEntry

    var body: some View {
        switch entry.content {
        case .day(let day):
            switch family {
            case .systemMedium: Medium(day: day)
            case .accessoryCircular: Circular(day: day)
            case .accessoryRectangular: Rectangular(day: day)
            case .accessoryInline: Label("\(day.stepsText) steps", systemImage: "figure.walk")
            default: Small(day: day)
            }
        case .needsAccess: Notice(symbol: "heart", text: "Open Widget Pack to allow Health")
        case .unreadable: Notice(symbol: "lock", text: "Unlock to update")
        }
    }
}

private let stepsColor = Color.green

/// The hero: the count, and what it counts.
private struct Steps: View {
    var day: HealthDay
    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            Label("Steps", systemImage: "figure.walk")
                .font(.subheadline.weight(.semibold))
                .foregroundStyle(stepsColor)
            Text(day.stepsText)
                .font(.system(size: 40, weight: .bold, design: .rounded))
                .monospacedDigit()
                .lineLimit(1)
                .minimumScaleFactor(0.6)
                .contentTransition(.numericText())
                .widgetAccentable()
                .privacySensitive()
        }
        .accessibilityElement(children: .combine)
    }
}

private struct Stat: View {
    var symbol: String
    var color: Color
    var value: String
    var unit: String
    var body: some View {
        HStack(spacing: 6) {
            Image(systemName: symbol).foregroundStyle(color).frame(width: 18).accessibilityHidden(true)
            Text(value).fontWeight(.semibold).monospacedDigit().privacySensitive()
            Text(unit).foregroundStyle(.secondary)
        }
        .font(.subheadline)
        .lineLimit(1)
        .minimumScaleFactor(0.8)
        .accessibilityElement(children: .combine)
    }
}

private struct Small: View {
    var day: HealthDay
    var body: some View {
        VStack(alignment: .leading, spacing: 4) {
            Steps(day: day)
            Spacer(minLength: 0)
            Stat(symbol: "location.fill", color: .blue, value: day.distanceText, unit: day.distanceUnit)
            Stat(symbol: "flame.fill", color: .orange, value: day.energyText, unit: "cal")
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .leading)
    }
}

private struct Medium: View {
    var day: HealthDay
    var body: some View {
        HStack(spacing: 20) {
            VStack(alignment: .leading, spacing: 8) {
                Steps(day: day)
                HourBars(hours: day.hourlySteps)
            }
            VStack(alignment: .leading, spacing: 12) {
                Stat(symbol: "location.fill", color: .blue, value: day.distanceText, unit: day.distanceUnit)
                Stat(symbol: "flame.fill", color: .orange, value: day.energyText, unit: "cal")
                Stat(symbol: "stairs", color: .purple, value: day.flightsText, unit: "flights")
            }
            .fixedSize(horizontal: true, vertical: false)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
    }
}

/// Steps by the hour, midnight to midnight; the hours still to come stay as faint stubs.
private struct HourBars: View {
    var hours: [Double]
    var body: some View {
        GeometryReader { space in
            let most = max(hours.max() ?? 0, 1)
            HStack(alignment: .bottom, spacing: 2) {
                ForEach(0..<24, id: \.self) { hour in
                    let count = hour < hours.count ? hours[hour] : 0
                    Capsule()
                        .fill(count > 0 ? AnyShapeStyle(stepsColor) : AnyShapeStyle(.quaternary))
                        .frame(height: max(3, space.size.height * count / most))
                }
            }
            .frame(maxHeight: .infinity, alignment: .bottom)
        }
        .privacySensitive()
        .accessibilityHidden(true)
    }
}

private struct Circular: View {
    var day: HealthDay
    var body: some View {
        ZStack {
            AccessoryWidgetBackground()
            VStack(spacing: 0) {
                Image(systemName: "figure.walk").font(.caption)
                Text(day.steps.formatted(.number.notation(.compactName)))
                    .font(.headline).minimumScaleFactor(0.6).lineLimit(1).privacySensitive()
            }
            .padding(4)
        }
        .accessibilityElement(children: .ignore)
        .accessibilityLabel("\(day.stepsText) steps")
    }
}

private struct Rectangular: View {
    var day: HealthDay
    var body: some View {
        VStack(alignment: .leading) {
            Label("\(day.stepsText) steps", systemImage: "figure.walk").font(.headline).widgetAccentable()
            Text("\(day.distanceText) \(day.distanceUnit) · \(day.energyText) cal")
            Text("\(day.flightsText) flights")
        }
        .privacySensitive()
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}

private struct Notice: View {
    var symbol: String
    var text: LocalizedStringKey
    var body: some View {
        VStack(spacing: 6) {
            Image(systemName: symbol).font(.title3)
            Text(text).font(.footnote).multilineTextAlignment(.center)
        }
        .foregroundStyle(.secondary)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
    }
}

#Preview(as: .systemMedium) { TodayWidget() } timeline: {
    TodayEntry(date: .now, content: .day(.sample))
    TodayEntry(date: .now, content: .day(.empty(at: .now)))
    TodayEntry(date: .now, content: .needsAccess)
}
