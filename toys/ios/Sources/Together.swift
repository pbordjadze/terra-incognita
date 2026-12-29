// Playing together (toy-kit's together.rs; Dec 28 2026): a toy friends can play at once, each on their own phone or
// in a browser. Its button by the reaction opens a menu: "Start a game" (a new room, its code made by the kit) or
// "Join with a code"; in a room, the code, "Send the link" (the web's address with the code, which a friend without
// the app opens in a browser) and "Leave". The one socket to the relay (tools/together/) is this file's: it passes
// what it hears to the kit as it is. The relay keeps nothing and nothing names anyone.
//
// A world toy (toy-kit's world mode) has no menu: the kit opens and closes the same socket by itself, and the frame
// shows only its quiet count of the others there ("3 others here"), fading in and out, nothing while no one is.
import UIKit

extension ToyView {
    static let relay = "wss://terra-together.paul-bordjadze.workers.dev"
    static let webLink = "https://paulbordjadze.com/terraforma/"

    /// What the kit asks of the socket.
    func together(_ op: TogetherOp) {
        switch op.op {
        case "open":
            closeSocket()
            guard let path = op.path, let url = URL(string: Self.relay + path) else {
                tell(["together": "closed"])
                return
            }
            let task = URLSession.shared.webSocketTask(with: url)
            socket = task
            task.resume()
            hear(task)
        case "send":
            if let text = op.text { socket?.send(.string(text)) { _ in } }
        default:
            closeSocket()
        }
    }

    func closeSocket() {
        socket?.cancel(with: .normalClosure, reason: nil)
        socket = nil
    }

    /// The socket's texts, one at a time, each handed to the kit; a failure (the line gone) closes it.
    func hear(_ task: URLSessionWebSocketTask) {
        task.receive { [weak self] result in
            Task { @MainActor in
                guard let self, self.socket === task else { return }
                switch result {
                case .success(.string(let text)):
                    self.tell(["together": ["got": text]])
                    self.hear(task)
                case .success:
                    self.hear(task)
                case .failure:
                    self.socket = nil
                    self.tell(["together": "closed"])
                }
            }
        }
    }

    /// The button and its menu as the chrome says: shown while the open toy can be played together.
    func showTogether(_ t: Chrome.Together?) {
        togetherButton.show(t != nil)
        guard let t, t != togetherNow else { return }
        togetherNow = t
        let inRoom = ["open", "opening", "lost"].contains(t.state)
        var c = togetherButton.configuration
        c?.image = UIImage(systemName: inRoom ? "person.2.fill" : "person.2",
                           withConfiguration: UIImage.SymbolConfiguration(pointSize: 15, weight: .semibold))
        togetherButton.configuration = c
        let friends = max(0, t.here - 1)
        togetherButton.accessibilityValue = inRoom ? "Code \(t.code ?? ""), \(t.here) here" : nil
        if inRoom, let code = t.code {
            let says = t.state != "open" ? "Finding the room…"
                : friends == 0 ? "Waiting for a friend" : friends == 1 ? "Playing with a friend" : "Playing with \(friends) friends"
            let link = UIAction(title: "Send the link", image: UIImage(systemName: "square.and.arrow.up")) { [weak self] _ in
                self?.sendLink(t.game, code)
            }
            let copy = UIAction(title: "Copy the code", image: UIImage(systemName: "doc.on.doc")) { _ in
                UIPasteboard.general.string = code
            }
            let leave = UIAction(title: "Leave", image: UIImage(systemName: "xmark"), attributes: .destructive) { [weak self] _ in
                self?.tell(["together": "leave"])
            }
            togetherButton.menu = UIMenu(title: "Code \(code). \(says). Up to \(t.most) can play.", children: [
                UIMenu(options: .displayInline, children: [link, copy]),
                UIMenu(options: .displayInline, children: [leave])
            ])
        } else {
            let start = UIAction(title: "Start a game", image: UIImage(systemName: "plus")) { [weak self] _ in
                self?.tell(["together": "start"])
                self?.haptic.impactOccurred()
            }
            let join = UIAction(title: "Join with a code", image: UIImage(systemName: "keyboard")) { [weak self] _ in
                self?.askCode()
            }
            let title = t.state == "full" ? "That game is full, or its code is wrong." : "Play with friends, each on their own phone."
            togetherButton.menu = UIMenu(title: title, children: [start, join])
        }
    }

    /// The system's alert with a field for a friend's four letters.
    func askCode() {
        guard let root = window?.rootViewController else { return }
        let alert = UIAlertController(title: "Join a game", message: "Type your friend's code.", preferredStyle: .alert)
        alert.addTextField { f in
            f.placeholder = "Code"
            f.autocapitalizationType = .allCharacters
            f.autocorrectionType = .no
            f.spellCheckingType = .no
            f.textAlignment = .center
        }
        alert.addAction(UIAlertAction(title: "Cancel", style: .cancel))
        alert.addAction(UIAlertAction(title: "Join", style: .default) { [weak self, weak alert] _ in
            guard let code = alert?.textFields?.first?.text, !code.isEmpty else { return }
            self?.tell(["together": ["join": code]])
        })
        root.present(alert, animated: true)
    }

    /// The system's share sheet with the game's link: a friend opens it in a browser, or types its code.
    func sendLink(_ game: String, _ code: String) {
        guard let root = window?.rootViewController, let url = URL(string: "\(Self.webLink)#\(game)/\(code)") else { return }
        let share = UIActivityViewController(activityItems: [url], applicationActivities: nil)
        share.popoverPresentationController?.sourceView = togetherButton
        root.present(share, animated: true)
    }
}

extension ToyView {
    /// The world's count, made once: the system's footnote text, light and quiet, read but not announced.
    func makeWorldLabel() {
        worldLabel.font = UIFont.preferredFont(forTextStyle: .footnote)
        worldLabel.adjustsFontForContentSizeCategory = true
        worldLabel.maximumContentSizeCategory = .accessibilityMedium
        worldLabel.textColor = UIColor(white: 1, alpha: 0.62)
        worldLabel.textAlignment = .right
        worldLabel.shadowColor = UIColor(white: 0, alpha: 0.4)
        worldLabel.shadowOffset = CGSize(width: 0, height: 1)
        worldLabel.alpha = 0
        worldLabel.isAccessibilityElement = true
        addSubview(worldLabel)
    }

    /// The count as the chrome says, faded in or out (its last words kept while it fades).
    func showWorld(_ words: String?) {
        if let words, words != worldLabel.text { worldLabel.text = words }
        let shown = words != nil
        guard shown != worldShown else { return }
        worldShown = shown
        UIView.animate(withDuration: 1.2) { self.worldLabel.alpha = shown ? 1 : 0 }
    }
}
