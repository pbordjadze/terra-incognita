import Foundation
import Photos
import UIKit
import WidgetKit

/// Finds the worst photo of each month: scores every photo once, hangs this month's worst few for the
/// widget, and puts each finished month's worst in the Hall of Shame.
@MainActor @Observable
final class Judge {
    static let shared = Judge()

    struct Verdict: Codable {
        var score: Float
        var utility: Bool
        var takenAt: Date
        /// Whether a camera took it. Only looked up for a photo bad enough to matter.
        var camera: Bool?
        var title: String?
    }

    /// Kept between launches, in the app's own folder.
    private struct Ledger: Codable {
        var verdicts: [String: Verdict] = [:]
        /// Photos that couldn't be read, and how many times.
        var misses: [String: Int] = [:]
        /// The winner of each finished month, by "2026-12".
        var hall: [String: Contender] = [:]
        /// Finished months that need no more judging.
        var settled: Set<String> = []
    }

    struct Progress: Equatable { var month: String; var done: Int; var of: Int }

    private(set) var progress: Progress?
    private(set) var worst: Contender?
    private(set) var worstPhoto: Data?
    private(set) var pardons = 0
    private(set) var problem: String?
    /// Newest month first.
    var hall: [Contender] { ledger.hall.sorted { $0.key > $1.key }.map(\.value) }

    private var ledger = Ledger()
    private(set) var busy = false
    private var again = false

    private static let monthsBack = 12
    private static let folder = URL.applicationSupportDirectory.appending(path: "WorstPhoto")
    private static var ledgerFile: URL { folder.appending(path: "ledger.json") }
    private static func hallFile(_ month: String) -> URL { folder.appending(path: "hall-\(month).jpg") }

    private init() {
        if !UserDefaults.standard.bool(forKey: "installed") {
            SharedStore.deleteEverything()
            UserDefaults.standard.set(true, forKey: "installed")
        }
        try? FileManager.default.createDirectory(at: Self.folder, withIntermediateDirectories: true)
        if let data = try? Data(contentsOf: Self.ledgerFile), let saved = try? JSONDecoder().decode(Ledger.self, from: data) {
            ledger = saved
        }
        show()
    }

    // MARK: - What the person does

    func hallPhoto(_ contender: Contender) -> Data? { try? Data(contentsOf: Self.hallFile(Self.month(contender.takenAt))) }

    func pardon(_ contender: Contender) async {
        Gallery.pardon(contender.id)
        takeDownPardoned()
        show()
        WidgetCenter.shared.reloadTimelines(ofKind: Gallery.widgetKind)
        await run()
    }

    func letEveryoneBackIn() async {
        // A month that lost its winner is judged again with everyone in it.
        for id in Gallery.pardoned {
            guard let date = ledger.verdicts[id]?.takenAt else { continue }
            leaveHall(Self.month(date))
        }
        Gallery.pardoned = []
        save()
        await run()
    }

    // MARK: - Judging

    /// Judges whatever is new. Stops early when its task is cancelled, and carries on the next time.
    func run() async {
        guard !busy else { again = true; return }
        busy = true
        defer { busy = false; progress = nil }
        repeat {
            again = false
            await pass()
        } while again && !Task.isCancelled
    }

    private func pass() async {
        guard Gallery.libraryIsReadable else { return }
        problem = nil
        takeDownPardoned()
        takeDownHidden()

        let months = Self.months(Self.monthsBack, before: .now)
        // Early in a month there may be nothing yet, so last month's worst stays up.
        for month in months.prefix(2) {
            let photos = Self.photos(in: month)
            await score(photos, month: month)
            guard !Task.isCancelled else { return save() }
            let (contenders, _) = await rank(photos, places: Gallery.places)
            guard !Task.isCancelled else { return save() }
            if !contenders.isEmpty || month == months[1] {
                await hang(contenders, from: photos)
                break
            }
        }
        for month in months.dropFirst() where !ledger.settled.contains(Self.month(month.start)) {
            let photos = Self.photos(in: month)
            let complete = await score(photos, month: month)
            guard !Task.isCancelled else { return save() }
            let (contenders, undecided) = await rank(photos, places: 1)
            guard !Task.isCancelled else { return save() }
            guard complete && !undecided else { continue }
            if let winner = contenders.first {
                guard let photo = await jpeg(winner.id, from: photos) else { continue }
                let name = Self.month(month.start)
                guard (try? photo.write(to: Self.hallFile(name), options: .atomic)) != nil else { continue }
                ledger.hall[name] = winner
            }
            ledger.settled.insert(Self.month(month.start))
            save()
        }
        save()
    }

    /// Scores those not scored before. True when nothing was left out for want of a connection.
    @discardableResult
    private func score(_ photos: [PHAsset], month: DateInterval) async -> Bool {
        var complete = true
        var scored = 0
        var failed: [String] = []
        let new = photos.filter { ledger.verdicts[$0.localIdentifier] == nil && ledger.misses[$0.localIdentifier, default: 0] < 3 }
        let name = month.start.formatted(.dateTime.month(.wide))
        for (index, asset) in new.enumerated() {
            guard !Task.isCancelled else { return false }
            progress = Progress(month: name, done: index, of: new.count)
            // No picture is most likely no connection: try again another time.
            guard let image = await PhotoEye.image(asset, side: 512), let upright = PhotoEye.upright(image) else {
                complete = false
                continue
            }
            do {
                let (score, utility) = try await PhotoEye.score(upright)
                ledger.verdicts[asset.localIdentifier] = Verdict(score: score, utility: utility, takenAt: asset.creationDate ?? month.start)
                scored += 1
            } catch {
                guard !Task.isCancelled else { return false }
                failed.append(asset.localIdentifier)
                problem = error.localizedDescription
                complete = false
            }
            if index % 100 == 99 { save() }
        }
        // Given up on after three tries, unless Vision is failing at everything.
        if scored > 0 { for id in failed { ledger.misses[id, default: 0] += 1 } }
        progress = nil
        return complete
    }

    /// The worst few, worst first, and whether one that might belong there couldn't be looked at.
    private func rank(_ photos: [PHAsset], places: Int) async -> ([Contender], undecided: Bool) {
        let pardoned = Gallery.pardoned
        let suspects = photos.compactMap { asset in ledger.verdicts[asset.localIdentifier].map { (asset, $0) } }
            .filter { asset, verdict in !verdict.utility && verdict.camera != false && !pardoned.contains(asset.localIdentifier) }
            .sorted { $0.1.score < $1.1.score }
        var found: [Contender] = []
        var undecided = false
        var lookups = 0
        for (asset, verdict) in suspects where found.count < places {
            guard !Task.isCancelled else { return (found, true) }
            let id = asset.localIdentifier
            if verdict.camera == nil {
                // Each lookup reads a whole original, so a month of saved memes is spread over several visits.
                guard lookups < 40 else { return (found, true) }
                lookups += 1
                guard let camera = await PhotoEye.tookWithCamera(asset) else { undecided = true; continue }
                ledger.verdicts[id]?.camera = camera
                guard camera else { continue }
            }
            var title = verdict.title
            if title == nil, let image = await PhotoEye.image(asset, side: 512), let upright = PhotoEye.upright(image) {
                title = await PhotoEye.title(upright)
                ledger.verdicts[id]?.title = title
            }
            found.append(Contender(id: id, title: title ?? "Untitled", takenAt: verdict.takenAt, score: verdict.score))
        }
        return (found, undecided)
    }

    private func hang(_ contenders: [Contender], from photos: [PHAsset]) async {
        var images: [String: Data] = [:]
        var hung: [Contender] = []
        for contender in contenders {
            if Gallery.image(contender.id) == nil {
                guard let photo = await jpeg(contender.id, from: photos) else { continue }
                images[contender.id] = photo
            }
            hung.append(contender)
        }
        // Pictures were loading meanwhile: whoever was pardoned since stays down.
        let pardoned = Gallery.pardoned
        hung.removeAll { pardoned.contains($0.id) }
        images = images.filter { !pardoned.contains($0.key) }
        if hung != Gallery.contenders {
            Gallery.hang(hung, images: images)
            WidgetCenter.shared.reloadTimelines(ofKind: Gallery.widgetKind)
        }
        show()
    }

    private func jpeg(_ id: String, from photos: [PHAsset]) async -> Data? {
        guard let asset = photos.first(where: { $0.localIdentifier == id }),
              let image = await PhotoEye.image(asset, side: 900), let upright = PhotoEye.upright(image) else { return nil }
        return UIImage(cgImage: upright).jpegData(compressionQuality: 0.75)
    }

    // MARK: - Keeping the walls in order

    private func show() {
        let contenders = Gallery.contenders ?? []
        let pardoned = Gallery.pardoned
        pardons = pardoned.count
        worst = Gallery.worst(of: contenders, pardoned: pardoned, gone: Gallery.gone(contenders.map(\.id)))
        worstPhoto = worst.flatMap { Gallery.image($0.id) }
    }

    private func leaveHall(_ month: String) {
        ledger.hall[month] = nil
        ledger.settled.remove(month)
        try? FileManager.default.removeItem(at: Self.hallFile(month))
    }

    private func takeDownPardoned() {
        let pardoned = Gallery.pardoned
        for (month, winner) in ledger.hall where pardoned.contains(winner.id) { leaveHall(month) }
        save()
    }

    /// A winner deleted from Photos stays in the hall, which keeps its own copy; one moved to the
    /// Hidden album leaves.
    private func takeDownHidden() {
        let options = PHFetchOptions()
        options.includeHiddenAssets = true
        PHAsset.fetchAssets(withLocalIdentifiers: ledger.hall.values.map(\.id), options: options).enumerateObjects { asset, _, _ in
            guard asset.isHidden else { return }
            for (month, winner) in self.ledger.hall where winner.id == asset.localIdentifier { self.leaveHall(month) }
        }
    }

    private func save() {
        if let data = try? JSONEncoder().encode(ledger) { try? data.write(to: Self.ledgerFile, options: .atomic) }
    }

    // MARK: - Months

    private static func month(_ date: Date) -> String {
        let parts = Calendar(identifier: .gregorian).dateComponents([.year, .month], from: date)
        return String(format: "%04d-%02d", parts.year ?? 0, parts.month ?? 0)
    }

    /// This month and those before it, newest first.
    private static func months(_ count: Int, before now: Date) -> [DateInterval] {
        let calendar = Calendar(identifier: .gregorian)
        guard let this = calendar.dateInterval(of: .month, for: now)?.start else { return [] }
        return (0..<count).compactMap { back in
            calendar.date(byAdding: .month, value: -back, to: this).flatMap { calendar.dateInterval(of: .month, for: $0) }
        }
    }

    /// The month's photos from the person's own library: no screenshots, nothing hidden, no shared albums.
    private static func photos(in month: DateInterval) -> [PHAsset] {
        let options = PHFetchOptions()
        options.predicate = NSPredicate(
            format: "creationDate >= %@ AND creationDate < %@ AND NOT ((mediaSubtypes & %d) != 0)",
            month.start as NSDate, month.end as NSDate, PHAssetMediaSubtype.photoScreenshot.rawValue)
        options.includeAssetSourceTypes = .typeUserLibrary
        var photos: [PHAsset] = []
        PHAsset.fetchAssets(with: .image, options: options).enumerateObjects { asset, _, _ in photos.append(asset) }
        return photos
    }
}
