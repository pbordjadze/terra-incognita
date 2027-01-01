// The reader's reaction to the open toy (toy-kit's chrome.rs `Reaction`; painting-company, Nov 30 2026: little
// reaction buttons in the app, the signal for deciding which toys stay): a small glass button beside the info
// button whose menu is iOS's own (a pull-down, as a tapback is a pick from a few), "Love it" or "Meh", and
// apart from them "Feels laggy". Each time in a toy that ends is a visit, and Terra notes a few things more
// (a card raised, a time in front, a toy that couldn't open: toy-kit's play.rs), each sent to Terra's visits
// endpoint (tools/visits/worker.js) as the kit wrote it, with the platform, the build and the system's major
// version. No id of anyone or of the device; the privacy manifest says so.
import UIKit

/// Sends visits, a few at once; a send that fails is kept (in memory, at most 16) and tried with the next.
@MainActor enum Visits {
    static let endpoint = URL(string: "https://terra-visits.paul-bordjadze.workers.dev/v1/visit")!
    private static var waiting: [[String: Any]] = []
    private static var sending = false
    /// Visits trimmed off the front while a send was out (that send's batch is that many shorter now).
    private static var trimmed = 0
    /// The time asked for to finish a send while the app is put away.
    private static var background = UIBackgroundTaskIdentifier.invalid
    /// One ephemeral session: no cookies, no cache.
    private static let session = URLSession(configuration: .ephemeral)

    /// The phone's generation in four groups by its chip, never the model (Dec 29 2026, to tell which phones a
    /// toy runs slowly on): from the model identifier's first number ("iPhone11,8" is the XR), 11 and 12 the
    /// A12 and A13, 13 and 14 the A14 and A15, 15 and 16 the A16 and A17, 17 on the A18 and later. None on an
    /// iPad, a Mac or the Simulator.
    static let tier: String? = {
        var u = utsname()
        uname(&u)
        let id = withUnsafeBytes(of: &u.machine) { String(decoding: $0.prefix { $0 != 0 }, as: UTF8.self) }
        guard id.hasPrefix("iPhone"), let major = Int(id.dropFirst(6).prefix { $0.isNumber }) else { return nil }
        switch major {
        case ..<11: return nil
        case 11...12: return "a12-a13"
        case 13...14: return "a14-a15"
        case 15...16: return "a16-a17"
        default: return "a18+"
        }
    }()

    /// A visit or a note as the kit wrote it (`toy_events`), sent on with what only the frame knows.
    static func send(_ v: [String: Any]) {
        var v = v
        v["platform"] = "ios"
        v["build"] = Bundle.main.object(forInfoDictionaryKey: "CFBundleVersion") as? String ?? ""
        v["os"] = UIDevice.current.systemVersion.split(separator: ".").first.map(String.init) ?? ""
        if let tier { v["tier"] = tier }
        waiting.append(v)
        if waiting.count > 16 {
            if sending { trimmed += waiting.count - 16 }
            waiting.removeFirst(waiting.count - 16)
        }
        flush()
    }

    private static func endBackground() {
        if background != .invalid { UIApplication.shared.endBackgroundTask(background) }
        background = .invalid
    }

    private static func flush() {
        guard !sending, !waiting.isEmpty, let body = try? JSONSerialization.data(withJSONObject: waiting) else { return }
        let batch = waiting.count
        var req = URLRequest(url: endpoint, timeoutInterval: 15)
        req.httpMethod = "POST"
        req.setValue("application/json", forHTTPHeaderField: "Content-Type")
        req.httpBody = body
        sending = true
        trimmed = 0
        // (time to finish when the app is being put away, as it is when most visits end)
        background = UIApplication.shared.beginBackgroundTask(withName: "visits") { Task { @MainActor in endBackground() } }
        session.dataTask(with: req) { _, resp, _ in
            let code = (resp as? HTTPURLResponse)?.statusCode ?? 0
            Task { @MainActor in
                sending = false
                // sent, or refused as it is (a 4xx: sending it again won't help)
                let done = (200..<500).contains(code) && code != 429
                if done { waiting.removeFirst(min(max(batch - trimmed, 0), waiting.count)) }
                endBackground()
                // (visits that ended while this one was out go now; after a failure, with the next visit)
                if done && !waiting.isEmpty { flush() }
            }
        }.resume()
    }
}

extension ToyView {
    /// The reaction button's picture: what was chosen, or an empty heart.
    static func reactionSymbol(_ r: Chrome.Reaction) -> String {
        switch r.feel {
        case "love": return "heart.fill"
        case "meh": return "hand.thumbsdown.fill"
        default: return r.laggy ? "tortoise.fill" : "heart"
        }
    }

    /// The button and its menu as the chrome says: shown while the toy takes a reaction.
    func showReaction(_ r: Chrome.Reaction?) {
        reactButton.show(r != nil)
        guard let r, r != reactionNow else { return }
        reactionNow = r
        var c = reactButton.configuration
        c?.image = UIImage(systemName: Self.reactionSymbol(r), withConfiguration: UIImage.SymbolConfiguration(pointSize: 15, weight: .semibold))
        reactButton.configuration = c
        reactButton.accessibilityValue = [r.feel == "love" ? "Loved" : r.feel == "meh" ? "Meh" : nil, r.laggy ? "Laggy" : nil]
            .compactMap { $0 }.joined(separator: ", ")
        let pick = { [weak self] (feel: String?, laggy: Bool) in
            self?.tell(["react": ["feel": feel ?? NSNull(), "laggy": laggy] as [String: Any]])
            self?.haptic.impactOccurred()
        }
        let love = UIAction(title: "Love it", image: UIImage(systemName: "heart"), state: r.feel == "love" ? .on : .off) { _ in
            pick(r.feel == "love" ? nil : "love", r.laggy)
        }
        let meh = UIAction(title: "Meh", image: UIImage(systemName: "hand.thumbsdown"), state: r.feel == "meh" ? .on : .off) { _ in
            pick(r.feel == "meh" ? nil : "meh", r.laggy)
        }
        let laggy = UIAction(title: "Feels laggy", image: UIImage(systemName: "tortoise"), state: r.laggy ? .on : .off) { _ in
            pick(r.feel, !r.laggy)
        }
        reactButton.menu = UIMenu(title: "What do you think of it?", children: [
            UIMenu(options: .displayInline, children: [love, meh]),
            UIMenu(options: .displayInline, children: [laggy])
        ])
    }
}
