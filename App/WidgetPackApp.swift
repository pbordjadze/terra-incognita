import HealthKit
import SwiftUI
import WidgetKit

@main
struct WidgetPackApp: App {
    @UIApplicationDelegateAdaptor(AppDelegate.self) private var delegate
    var body: some Scene { WindowGroup { TodayScreen() } }
}

/// Health wakes the app in the background when there are new steps, and the app reloads the
/// widget. The observers must be in place each time the app launches, so they start here.
final class AppDelegate: NSObject, UIApplicationDelegate {
    func application(_ application: UIApplication,
                     didFinishLaunchingWithOptions options: [UIApplication.LaunchOptionsKey: Any]?) -> Bool {
        guard HKHealthStore.isHealthDataAvailable() else { return true }
        Task { if await !HealthReader.needsToAsk() { Self.watchHealth() } }
        return true
    }

    @MainActor private static var watching = false

    @MainActor static func watchHealth() {
        guard !watching else { return }
        watching = true
        for type in HealthReader.types {
            HealthReader.store.execute(HKObserverQuery(sampleType: type, predicate: nil) { _, done, error in
                if error == nil { WidgetCenter.shared.reloadAllTimelines() }
                done()
            })
            // iOS delivers steps at most once an hour, whatever is asked for.
            HealthReader.store.enableBackgroundDelivery(for: type, frequency: .hourly) { _, _ in }
        }
    }
}

struct TodayScreen: View {
    @Environment(\.scenePhase) private var phase
    @State private var day: HealthDay?
    @State private var needsToAsk = false
    @State private var problem: String?

    var body: some View {
        NavigationStack {
            List {
                if needsToAsk {
                    Section {
                        Button("Allow Health") { Task { await ask() } }
                    } footer: {
                        Text("Widget Pack only reads, and nothing leaves this iPhone.")
                    }
                } else if let day {
                    Section {
                        LabeledContent("Steps", value: day.stepsText)
                        LabeledContent("Distance", value: "\(day.distanceText) \(day.distanceUnit)")
                        LabeledContent("Active energy", value: "\(day.energyText) cal")
                        LabeledContent("Flights climbed", value: day.flightsText)
                    } header: {
                        Text("Today")
                    } footer: {
                        Text("All zeros? In the Health app, open your profile, then Apps, then Widget Pack, and turn the categories on.")
                    }
                    Section("Add the widget") {
                        Text("Hold an empty spot on the Home Screen, then tap Edit, Add Widget, Widget Pack.")
                    }
                }
                if let problem { Text(problem).foregroundStyle(.secondary) }
            }
            .navigationTitle("Widget Pack")
        }
        .task(id: phase) { if phase == .active { await refresh() } }
    }

    private func ask() async {
        do {
            try await HealthReader.store.requestAuthorization(toShare: [], read: HealthReader.types)
        } catch {
            problem = error.localizedDescription
        }
        await refresh()
    }

    private func refresh() async {
        guard HKHealthStore.isHealthDataAvailable() else {
            problem = "Health isn't available on this device."
            return
        }
        needsToAsk = await HealthReader.needsToAsk()
        guard !needsToAsk else { return }
        AppDelegate.watchHealth()
        do {
            day = try await HealthReader.today()
            problem = nil
        } catch {
            problem = error.localizedDescription
        }
        WidgetCenter.shared.reloadAllTimelines()
    }
}
