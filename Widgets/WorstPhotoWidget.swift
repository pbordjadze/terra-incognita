import AppIntents
import SwiftUI
import WidgetKit

struct WorstPhotoWidget: Widget {
    var body: some WidgetConfiguration {
        StaticConfiguration(kind: Gallery.widgetKind, provider: WorstPhotoProvider()) { entry in
            WorstPhotoView(entry: entry).containerBackground(for: .widget) { Wall() }
        }
        .configurationDisplayName("Worst Photo")
        .description("The worst photo you took this month, framed.")
        .supportedFamilies([.systemSmall, .systemMedium, .systemLarge])
        .contentMarginsDisabled()
    }
}

/// Takes the picture down and hangs the next worst. Runs in the widget, without opening the app.
struct NotThatOne: AppIntent {
    static let title: LocalizedStringResource = "Not That One"
    static let isDiscoverable = false

    @Parameter(title: "Photo") var photo: String

    init() {}
    init(photo: String) { self.photo = photo }

    func perform() async throws -> some IntentResult {
        Gallery.pardon(photo)
        return .result()
    }
}

struct WorstPhotoEntry: TimelineEntry {
    enum Content: Equatable {
        /// No photo data is the widget gallery's made-up picture.
        case hung(Contender, photo: Data?)
        /// The app hasn't judged anything yet.
        case notOpened
        case bareWall
    }
    var date: Date
    var content: Content
}

struct WorstPhotoProvider: TimelineProvider {
    func placeholder(in context: Context) -> WorstPhotoEntry { WorstPhotoEntry(date: .now, content: .hung(.sample, photo: nil)) }

    func getSnapshot(in context: Context, completion: @escaping (WorstPhotoEntry) -> Void) {
        let now = Self.current()
        completion(context.isPreview && now.content == .notOpened ? placeholder(in: context) : now)
    }

    func getTimeline(in context: Context, completion: @escaping (Timeline<WorstPhotoEntry>) -> Void) {
        // The app reloads this when it finds a worse one. Looking again now and then is for a photo
        // that was deleted or hidden meanwhile.
        completion(Timeline(entries: [Self.current()], policy: .after(.now.addingTimeInterval(60 * 60))))
    }

    static func current() -> WorstPhotoEntry {
        guard let contenders = Gallery.contenders else { return WorstPhotoEntry(date: .now, content: .notOpened) }
        let worst = Gallery.worst(of: contenders, pardoned: Gallery.pardoned, gone: Gallery.gone(contenders.map(\.id)))
        guard let worst, let photo = Gallery.image(worst.id) else { return WorstPhotoEntry(date: .now, content: .bareWall) }
        return WorstPhotoEntry(date: .now, content: .hung(worst, photo: photo))
    }
}

struct WorstPhotoView: View {
    @Environment(\.widgetFamily) private var family
    @Environment(\.widgetRenderingMode) private var mode
    var entry: WorstPhotoEntry
    var body: some View {
        WorstPhotoLayout(family: family, flat: mode != .fullColor, entry: entry)
            .widgetURL(URL(string: "widgetpack://worst-photo"))
    }
}

/// The view for a size, apart from the environment so that the tests can draw each one.
struct WorstPhotoLayout: View {
    var family: WidgetFamily
    var flat = false
    var entry: WorstPhotoEntry

    var body: some View {
        switch entry.content {
        case .hung(let contender, let photo):
            switch family {
            case .systemMedium:
                HStack(spacing: 16) {
                    Framed(photo: photo, rail: 11, flat: flat)
                    WallLabel(contender: contender, flat: flat)
                }
                .padding(14)
                .frame(maxWidth: .infinity, maxHeight: .infinity)
            case .systemLarge:
                VStack(spacing: 14) {
                    Framed(photo: photo, rail: 20, flat: flat)
                    HStack {
                        Plaque(contender: contender, size: 14, flat: flat)
                        Spacer(minLength: 8)
                        NotThatOneButton(id: contender.id, flat: flat)
                    }
                }
                .padding(18)
                .frame(maxWidth: .infinity, maxHeight: .infinity)
            default:
                VStack(spacing: 7) {
                    Framed(photo: photo, rail: 9, flat: flat)
                    Plaque(contender: contender, size: 10.5, flat: flat)
                }
                .padding(11)
                .frame(maxWidth: .infinity, maxHeight: .infinity)
            }
        case .notOpened: BareWall(text: "Open Widget Pack to hang your worst photo", flat: flat)
        case .bareWall: BareWall(text: "No bad photos yet. Give it time.", flat: flat)
        }
    }
}

/// The card beside the picture, as a museum would word it.
private struct WallLabel: View {
    var contender: Contender
    var flat: Bool

    var body: some View {
        VStack(alignment: .leading, spacing: 3) {
            Text(contender.title).font(.system(size: 16, weight: .semibold, design: .serif)).italic()
                .lineLimit(2).minimumScaleFactor(0.7)
            Text(contender.monthText).font(.system(size: 12, design: .serif))
            Text("Score: \(contender.scoreText)").font(.system(size: 12, design: .serif)).monospacedDigit()
            Spacer(minLength: 4)
            NotThatOneButton(id: contender.id, flat: flat, onCard: true)
        }
        .foregroundStyle(flat ? AnyShapeStyle(.primary) : AnyShapeStyle(Color(white: 0.13)))
        .padding(flat ? 0 : 12)
        .frame(maxWidth: 170, maxHeight: .infinity, alignment: .leading)
        .background {
            if !flat {
                Rectangle().fill(Color(red: 0.97, green: 0.95, blue: 0.90)).shadow(color: .black.opacity(0.4), radius: 3, y: 2)
            }
        }
        .padding(.vertical, 6)
    }
}

private struct NotThatOneButton: View {
    var id: String
    var flat: Bool
    var onCard = false

    var body: some View {
        Button(intent: NotThatOne(photo: id)) {
            Text("Not That One")
                .font(.system(size: 12, weight: .semibold))
                .lineLimit(1)
                .foregroundStyle(flat ? AnyShapeStyle(.primary) : AnyShapeStyle(onCard ? Color(white: 0.13) : .white))
                .padding(.horizontal, 10)
                .padding(.vertical, 7)
                .background(Capsule().fill(flat || !onCard ? Color.white.opacity(0.18) : Color.black.opacity(0.09)))
        }
        .buttonStyle(.plain)
    }
}

private struct BareWall: View {
    var text: LocalizedStringKey
    var flat: Bool
    var body: some View {
        VStack(spacing: 10) {
            Image(systemName: "photo.artframe").font(.title2)
            Text(text).font(.system(.footnote, design: .serif)).multilineTextAlignment(.center)
        }
        .foregroundStyle(flat ? AnyShapeStyle(.primary) : AnyShapeStyle(Color.white.opacity(0.85)))
        .padding(16)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
    }
}

#Preview(as: .systemMedium) { WorstPhotoWidget() } timeline: {
    WorstPhotoEntry(date: .now, content: .hung(.sample, photo: nil))
    WorstPhotoEntry(date: .now, content: .bareWall)
}
