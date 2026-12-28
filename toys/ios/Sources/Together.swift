// Playing together (toy-kit's together.rs; Dec 28 2026): a toy friends can play at once, each on their own phone or
// in a browser. Its button by the reaction opens a menu: "Start a game" (a new room, its code made by the kit) or
// "Join with a code"; in a room, the code, "Send the link" (the web's address with the code, which a friend without
// the app opens in a browser) and "Leave". A toy played round one big screen offers "Show it on this screen"; while
// this is the screen, TogetherScreen.swift shows the code to join, and a pad's menu says to watch the screen. The one
// socket to the relay (tools/together/) is this file's: it passes what it hears to the kit as it is. The relay keeps nothing and nothing names anyone.
import UIKit

extension ToyView {
    static let relay = "wss://terra-together.paul-bordjadze.workers.dev"
    static let webLink = "https://paulbordjadze.com/here-be-dragons/"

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

    /// The button and its menu as the chrome says: shown while the open toy can be played together. A toy played round
    /// one big screen (`t.screen`) offers to show it on this screen instead of a friends' game; while this is the screen
    /// its menu opens the code to join (TogetherScreen.swift), and while this is a pad it says where to look.
    func showTogether(_ t: Chrome.Together?) {
        togetherButton.show(t != nil)
        showJoin(t)
        guard let t, t != togetherNow else { return }
        togetherNow = t
        let inRoom = ["open", "opening", "lost"].contains(t.state)
        var c = togetherButton.configuration
        c?.image = UIImage(systemName: inRoom ? "person.2.fill" : "person.2",
                           withConfiguration: UIImage.SymbolConfiguration(pointSize: 15, weight: .semibold))
        togetherButton.configuration = c
        let friends = max(0, t.here - 1)
        let spelled = (t.code ?? "").map { String($0) }.joined(separator: " ")
        togetherButton.accessibilityValue = !inRoom ? nil
            : t.role == "screen" ? "On the big screen, code \(spelled), \(friends) \(friends == 1 ? "phone" : "phones") joined"
            : t.role == "pad" ? "This phone plays the big screen's game, code \(spelled)"
            : "Code \(t.code ?? ""), \(t.here) here"
        if inRoom, let code = t.code {
            togetherButton.menu = t.screen && t.role == "screen" ? screenMenu(t, code)
                : t.screen && t.role == "pad" ? padMenu(t, code)
                : friendsMenu(t, code)
        } else {
            togetherButton.menu = aloneMenu(t)
        }
    }

    var leaveAction: UIAction {
        UIAction(title: "Leave", image: UIImage(systemName: "xmark"), attributes: .destructive) { [weak self] _ in
            self?.tell(["together": "leave"])
        }
    }

    /// The big screen's menu: the code to join, large, in a sheet; its link; Leave.
    func screenMenu(_ t: Chrome.Together, _ code: String) -> UIMenu {
        let show = UIAction(title: "Show the code", image: UIImage(systemName: "qrcode")) { [weak self] _ in
            self?.showJoinSheet(t)
        }
        var shown: [UIMenuElement] = [show]
        if let url = t.join.flatMap({ URL(string: $0.url) }) {
            shown.append(UIAction(title: "Send the link", image: UIImage(systemName: "square.and.arrow.up")) { [weak self] _ in
                self?.sendLink(url)
            })
        }
        return UIMenu(title: "Code \(code). \(JoinCode.says(t))", children: [
            UIMenu(options: .displayInline, children: shown),
            UIMenu(options: .displayInline, children: [leaveAction])
        ])
    }

    /// A pad's menu: where to look, and Leave.
    func padMenu(_ t: Chrome.Together, _ code: String) -> UIMenu {
        let says = t.state == "open" ? "This phone plays the big screen's game. Keep your eyes on the screen." : "Finding the room…"
        return UIMenu(title: "Code \(code). \(says)", children: [leaveAction])
    }

    /// Friends' game: the code, its link, and Leave.
    func friendsMenu(_ t: Chrome.Together, _ code: String) -> UIMenu {
        let friends = max(0, t.here - 1)
        let says = t.state != "open" ? "Finding the room…"
            : friends == 0 ? "Waiting for a friend" : friends == 1 ? "Playing with a friend" : "Playing with \(friends) friends"
        let link = UIAction(title: "Send the link", image: UIImage(systemName: "square.and.arrow.up")) { [weak self] _ in
            if let url = URL(string: "\(Self.webLink)#\(t.game)/\(code)") { self?.sendLink(url) }
        }
        let copy = UIAction(title: "Copy the code", image: UIImage(systemName: "doc.on.doc")) { _ in
            UIPasteboard.general.string = code
        }
        return UIMenu(title: "Code \(code). \(says). Up to \(t.most) can play.", children: [
            UIMenu(options: .displayInline, children: [link, copy]),
            UIMenu(options: .displayInline, children: [leaveAction])
        ])
    }

    /// Alone: start a game (or show it on this screen, round a big screen), or join one by its code.
    func aloneMenu(_ t: Chrome.Together) -> UIMenu {
        let symbol = UIImage(systemName: t.screen ? "tv" : "plus")
        let start = UIAction(title: t.screen ? "Show it on this screen" : "Start a game", image: symbol) { [weak self] _ in
            self?.tell(["together": "start"])
            self?.haptic.impactOccurred()
        }
        let join = UIAction(title: "Join with a code", image: UIImage(systemName: "keyboard")) { [weak self] _ in
            self?.askCode()
        }
        let title = t.state == "full" ? "That game is full, or its code is wrong."
            : t.screen ? "Put this on a TV or an iPad. Everyone plays from their own phone."
            : "Play with friends, each on their own phone."
        return UIMenu(title: title, children: [start, join])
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
    func sendLink(_ url: URL) {
        guard let root = window?.rootViewController else { return }
        let share = UIActivityViewController(activityItems: [url], applicationActivities: nil)
        share.popoverPresentationController?.sourceView = togetherButton
        root.present(share, animated: true)
    }
}
