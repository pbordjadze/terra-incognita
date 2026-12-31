// The chrome as data (toy-kit's chrome.rs): what surrounds the toy, read once a frame when it changed
// (toy_chrome), what the toy asks of the frame (toy_events: haptics as intents, a file), and what the reader
// did in the frame's own controls, sent back (toy_send). The kit says what; this file and main.swift decide
// how it looks on an iPhone.
import UIKit

struct Chrome: Decodable, Equatable {
    struct About: Decodable, Equatable { let name: String; let place: String; let line: String }
    struct Mark: Decodable, Equatable {
        /// "none", "demo" or "sheet"
        let what: String
        let off: Bool
        /// Glinting, once, as a toy's first demo ends: a ring breathes out of the info button.
        let glint: Bool
        /// Where the kit draws the mark (points), unless the frame draws its own.
        let at: [Double]?
    }
    struct Switch: Decodable, Equatable { let label: String; let on: Bool }
    struct Credit: Decodable, Equatable {
        let name: String; let maker: String; let place: String; let year: Int; let credit: String
    }
    /// A museum label (toy-kit info.rs `Exhibit`): "look", "sound" or "real"; the work, who/where/when, how it
    /// was made, and where to see the original (opened in Safari, outside the app).
    struct Exhibit: Decodable, Equatable {
        struct Link: Decodable, Equatable { let label: String; let url: String }
        let kind: String; let title: String; let by: String; let how: String; let see: Link?
    }
    struct Sheet: Decodable, Equatable {
        /// "rules" or "origins"
        let page: String
        let lines: [String]
        let note: String
        let switches: [Switch]
        let style: Credit?
        let demo: Bool
        let origins: Bool
        /// The museum's wings this toy has labels in: the rules page's doors, the origins page's tabs.
        let wings: [Wing]
        /// The wing the origins page shows; its labels are `exhibits`.
        let wing: String?
        let exhibits: [Exhibit]
        let top: Bool
    }
    struct Wing: Decodable, Equatable { let kind: String; let name: String }
    struct Label: Decodable, Equatable {
        /// Its box in points: left, top, width, height.
        let at: [Double]
        let alpha: Double
        let dark: Bool
        let lines: [String]
    }
    struct Button: Decodable, Equatable { let label: String; let at: [Double] }
    struct Senses: Decodable, Equatable {
        let shake: Bool; let gravity: Bool; let field: Bool; let heading: Bool
        var any: Bool { shake || gravity || field || heading }
        /// The compass: the magnetometer, which costs more than the rest.
        var compass: Bool { field || heading }
    }
    let about: About?
    let mark: Mark
    let sheet: Sheet?
    let caption: String?
    let label: Label?
    let title: String?
    let buttons: [Button]
    let back: String?
    /// Whether the way back is a button too (else the edge's swipe alone).
    let backShown: Bool
    let music: Bool
    let senses: Senses
    /// Nothing on screen moves fast (the bare Earth left alone): at most 60 frames a second, for the battery.
    let calm: Bool
    /// The reader's reaction to the open toy ("love", "meh" or none, and laggy), while it takes one.
    struct Reaction: Decodable, Equatable { let feel: String?; let laggy: Bool }
    let reaction: Reaction?
    /// Friends can play the open toy together, each on their own phone (toy-kit's together.rs; Together.swift):
    /// the room's state ("alone", "opening", "open", "lost" or "full"), its code, and how many are in it. Played round
    /// one big screen (`screen`; together_screen.rs): this device's part ("alone", "screen" or "pad") and, while it is
    /// the screen, what it shows so a phone can join (the link, the code, and the link's QR code as rows of 1 and 0).
    struct Together: Decodable, Equatable {
        let game: String; let most: Int; let state: String; let code: String?; let here: Int
        let screen: Bool; let role: String; let join: Join?
        struct Join: Decodable, Equatable { let url: String; let code: String; let qr: [String] }
    }
    let together: Together?
    /// The museum's wings as Earths of their own (Halls.swift), while the switch between them shows.
    struct Halls: Decodable, Equatable {
        struct Wing: Decodable, Equatable { let kind: String; let name: String }
        let shown: String
        let wings: [Wing]
    }
    let halls: Halls?
}

/// What the socket to the relay should do ("open" a path, "send" a text, "close").
struct TogetherOp: Decodable { let op: String; let path: String?; let text: String? }

/// What the toy asks of the frame, once.
struct ToyEvent: Decodable {
    /// "haptic", "file", "visit", "note" or "together" (a visit's or a note's object is sent on as it is: `takeEvents`)
    let event: String
    /// "tick", "soft", "firm" or "thud", for a haptic
    let haptic: String?
    /// The socket to friends (Together.swift)
    let together: TogetherOp?
    /// "haptic", "file", "visit", "note" or "share" (a visit's or a note's object is sent on as it is: `takeEvents`)
    let event: String
    /// "tick", "soft", "firm" or "thud", for a haptic
    let haptic: String?
    /// A gift's link and its few words, to share (Gift.swift)
    let url: String?
    let words: String?
}

extension ToyView {
    /// The chrome, if it changed since the last frame.
    func readChrome() -> Chrome? {
        guard let shell, let p = toy_chrome(shell) else { return nil }
        do {
            let decoder = JSONDecoder()
            decoder.keyDecodingStrategy = .convertFromSnakeCase
            return try decoder.decode(Chrome.self, from: Data(String(cString: p).utf8))
        } catch {
            toyLog("chrome: \(error)")
            return nil
        }
    }

    /// What the toy asks now: each haptic played as iOS plays its kind, the Files picker for a file.
    func takeEvents() {
        guard let shell, let p = toy_events(shell) else { return }
        let data = Data(String(cString: p).utf8)
        guard let events = try? JSONDecoder().decode([ToyEvent].self, from: data) else { return }
        // (a visit or a note goes on whole, whatever the kit puts in it: Reactions.swift)
        let raw = (try? JSONSerialization.jsonObject(with: data)) as? [[String: Any]] ?? []
        for (i, e) in events.enumerated() {
            switch e.event {
            case "haptic": feel(e.haptic ?? "tick")
            case "file": pickFile()
            case "visit", "note":
                if i < raw.count, let v = raw[i][e.event] as? [String: Any] { Visits.send(v) }
            case "together": if let op = e.together { together(op) }
            case "share": if let u = e.url { share(u, words: e.words ?? "") }
            default: break
            }
        }
    }

    /// A haptic intent in UIKit's impacts: a tick the lightest, a thud the heaviest.
    func feel(_ kind: String) {
        switch kind {
        case "soft": softHaptic.impactOccurred()
        case "firm": firmHaptic.impactOccurred()
        case "thud": thudHaptic.impactOccurred()
        default: haptic.impactOccurred()
        }
    }

    /// Tells the toy what the reader did in the frame's controls (toy-kit's `chrome::In`, as JSON).
    func tell(_ message: [String: Any]) {
        guard let shell, let data = try? JSONSerialization.data(withJSONObject: message),
              let json = String(data: data, encoding: .utf8) else { return }
        json.withCString { toy_send(shell, $0) }
    }

    /// A message with no fields ("rules", "origins", "close").
    func tell(_ word: String) {
        guard let shell else { return }
        "\"\(word)\"".withCString { toy_send(shell, $0) }
    }
}
