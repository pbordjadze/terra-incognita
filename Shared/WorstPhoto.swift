import Foundation
import Photos
import Security

/// A photo in the running for worst of its month.
struct Contender: Codable, Equatable, Identifiable {
    /// The photo's `PHAsset.localIdentifier`.
    var id: String
    var title: String
    var takenAt: Date
    /// Vision's score, from about 1 (lovely) down to -1.
    var score: Float

    var monthText: String { takenAt.formatted(.dateTime.month(.wide).year()) }
    var scoreText: String {
        // Not "-0.00", and a real minus sign.
        let rounded = (Double(score) * 100).rounded() / 100 + 0
        return rounded.formatted(.number.precision(.fractionLength(2))).replacingOccurrences(of: "-", with: "−")
    }

    static let sample = Contender(id: "sample", title: "Untitled (Thumb)", takenAt: .now, score: -0.71)
}

/// What the app hangs for the widget: the worst few photos, worst first, so that "Not That One"
/// has the next one ready without the app.
enum Gallery {
    static let widgetKind = "worst-photo"
    static let places = 5

    /// Nil until the app has judged once.
    static var contenders: [Contender]? {
        SharedStore.read("board").flatMap { try? JSONDecoder().decode([Contender].self, from: $0) }
    }

    static func image(_ id: String) -> Data? { SharedStore.read("image-" + id) }

    /// Hangs these, and takes down every picture that is no longer among them.
    static func hang(_ contenders: [Contender], images: [String: Data]) {
        let old = Set((self.contenders ?? []).map(\.id))
        for (id, data) in images { SharedStore.write("image-" + id, data) }
        if let data = try? JSONEncoder().encode(contenders) { SharedStore.write("board", data) }
        for id in old.subtracting(contenders.map(\.id)) { SharedStore.delete("image-" + id) }
    }

    /// Photos the person said no to. They never come back unless let back in.
    static var pardoned: Set<String> {
        get { SharedStore.read("pardoned").flatMap { try? JSONDecoder().decode(Set<String>.self, from: $0) } ?? [] }
        set { if let data = try? JSONEncoder().encode(newValue) { SharedStore.write("pardoned", data) } }
    }

    static func pardon(_ id: String) {
        pardoned.insert(id)
        SharedStore.delete("image-" + id)
    }

    static func worst(of contenders: [Contender], pardoned: Set<String>, gone: Set<String>) -> Contender? {
        contenders.first { !pardoned.contains($0.id) && !gone.contains($0.id) }
    }

    static var mayReadPhotos: Bool {
        let status = PHPhotoLibrary.authorizationStatus(for: .readWrite)
        return status == .authorized || status == .limited
    }

    /// False on a phone that hasn't been unlocked, where a library reads as if it were empty.
    static var libraryIsReadable: Bool {
        guard mayReadPhotos else { return false }
        let options = PHFetchOptions()
        options.fetchLimit = 1
        return PHAsset.fetchAssets(with: .image, options: options).count > 0
    }

    /// Those since deleted, or moved to the Hidden album.
    static func gone(_ ids: [String]) -> Set<String> {
        guard libraryIsReadable else { return [] }
        var here: Set<String> = []
        PHAsset.fetchAssets(withLocalIdentifiers: ids, options: nil).enumerateObjects { asset, _, _ in
            if !asset.isHidden { here.insert(asset.localIdentifier) }
        }
        return Set(ids).subtracting(here)
    }
}

/// A title in the museum's manner, from what Vision thinks it sees.
enum PhotoTitle {
    /// Labels too broad to be funny, or that describe a person.
    private static let dull: Set<String> = [
        "material", "structure", "outdoor", "indoor", "interior_room", "people", "adult", "child", "baby", "teen",
        "machine", "conveyance", "consumer_electronics", "container", "art", "document", "printed_page", "textile",
        "wood_processed", "land", "sky", "animal", "mammal", "plant", "food", "liquid", "raw_material", "decoration"]

    static func make(_ labels: [(name: String, confidence: Float)]) -> String {
        let best = labels.filter { $0.confidence >= 0.3 && !dull.contains($0.name) }.max { $0.confidence < $1.confidence }
        guard let best else { return "Untitled" }
        return "Untitled (\(best.name.replacingOccurrences(of: "_", with: " ").capitalized))"
    }
}

/// What the app and its widgets share. It is a keychain group, not an app group: an app group has to
/// be made by hand on Apple's developer site, and every team's profile already allows its keychain
/// groups. Both targets name the shared group first in their entitlements, which makes it the one
/// used when none is named here. Small things only: a few JPEGs of about 100 KB.
enum SharedStore {
    private static func query(_ key: String?) -> [CFString: Any] {
        var query: [CFString: Any] = [kSecClass: kSecClassGenericPassword, kSecAttrService: "worst-photo"]
        if let key { query[kSecAttrAccount] = key }
        return query
    }

    static func read(_ key: String) -> Data? {
        var query = query(key)
        query[kSecReturnData] = true
        var result: CFTypeRef?
        guard SecItemCopyMatching(query as CFDictionary, &result) == errSecSuccess else { return nil }
        return result as? Data
    }

    @discardableResult
    static func write(_ key: String, _ data: Data) -> OSStatus {
        let value: [CFString: Any] = [kSecValueData: data,
                                      kSecAttrAccessible: kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly]
        let status = SecItemUpdate(query(key) as CFDictionary, value as CFDictionary)
        guard status == errSecItemNotFound else { return status }
        return SecItemAdd(query(key).merging(value) { $1 } as CFDictionary, nil)
    }

    static func delete(_ key: String) { SecItemDelete(query(key) as CFDictionary) }

    /// The keychain outlives a deleted app, so a fresh install starts by emptying it.
    static func deleteEverything() { SecItemDelete(query(nil) as CFDictionary) }
}
