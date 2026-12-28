// Played round one big screen (toy-kit's together_screen.rs; Dec 28 2026): while this device (an iPad, say) is the
// screen, it shows the room how to join: the link's QR code, the code and the link, in a sheet from the together
// button's menu ("Show the code") and in a small card in the bottom-left corner while it plays, so whoever walks
// in can join mid-game. The card takes no touches: the toy under it stays live.
import UIKit

@MainActor enum JoinCode {
    static let light = UIColor(red: 0xF4 / 255.0, green: 0xEF / 255.0, blue: 0xE4 / 255.0, alpha: 1)
    static let dark = UIColor(red: 0x16 / 255.0, green: 0x12 / 255.0, blue: 0x0C / 255.0, alpha: 1)
    static let gold = UIColor(red: 0xCE / 255.0, green: 0xA4 / 255.0, blue: 0x58 / 255.0, alpha: 1)

    /// A QR code's modules (rows of "1" and "0") a pixel each, with its quiet zone of four light modules all round:
    /// shown through a `.nearest` filter (`view`), so it is crisp at any size.
    static func image(_ qr: [String]) -> UIImage {
        let side = qr.count + 8
        let format = UIGraphicsImageRendererFormat()
        format.scale = 1
        format.opaque = true
        return UIGraphicsImageRenderer(size: CGSize(width: side, height: side), format: format).image { g in
            light.setFill()
            g.fill(CGRect(x: 0, y: 0, width: side, height: side))
            dark.setFill()
            for (y, row) in qr.enumerated() {
                for (x, m) in row.enumerated() where m == "1" {
                    g.fill(CGRect(x: x + 4, y: y + 4, width: 1, height: 1))
                }
            }
        }
    }

    /// The image's view, about `size` points wide, rounded down to a whole number of device pixels a module.
    static func view(_ qr: [String], about size: CGFloat, scale: CGFloat) -> UIImageView {
        let v = UIImageView(image: image(qr))
        v.layer.magnificationFilter = .nearest
        v.layer.cornerRadius = 8
        v.clipsToBounds = true
        v.translatesAutoresizingMaskIntoConstraints = false
        let side = CGFloat(qr.count + 8)
        let px = max(1, floor(size * scale / side))
        let w = px * side / scale
        NSLayoutConstraint.activate([v.widthAnchor.constraint(equalToConstant: w), v.heightAnchor.constraint(equalToConstant: w)])
        return v
    }

    /// The code, spaced as the web's.
    static func codeLabel(_ code: String, size: CGFloat) -> UILabel {
        let l = UILabel()
        l.attributedText = NSAttributedString(string: code, attributes: [
            .font: UIFont.systemFont(ofSize: size, weight: .semibold), .kern: size * 0.3, .foregroundColor: gold
        ])
        return l
    }

    /// What the screen says of the room: who has joined, or how to.
    static func says(_ t: Chrome.Together) -> String {
        let phones = max(0, t.here - 1)
        if t.state != "open" { return "Finding the room…" }
        if phones == 0 { return "Point a phone's camera at the code to join. Nothing to install." }
        return "\(phones) \(phones == 1 ? "phone has" : "phones have") joined. Up to \(t.most - 1) can."
    }
}

/// The corner's card: the QR code, the code and "Point a phone here", on glass. VoiceOver hears the code from the
/// together button's value instead.
final class JoinCorner: UIView {
    private(set) var url = ""

    init(_ join: Chrome.Together.Join, side: CGFloat, scale: CGFloat) {
        super.init(frame: .zero)
        url = join.url
        isUserInteractionEnabled = false
        accessibilityElementsHidden = true
        translatesAutoresizingMaskIntoConstraints = false
        let back: UIVisualEffectView
        if #available(iOS 26.0, *) {
            back = UIVisualEffectView(effect: UIGlassEffect())
        } else {
            back = UIVisualEffectView(effect: UIBlurEffect(style: .systemUltraThinMaterialDark))
        }
        back.layer.cornerRadius = 14
        back.clipsToBounds = true
        back.frame = bounds
        back.autoresizingMask = [.flexibleWidth, .flexibleHeight]
        addSubview(back)
        let point = UILabel()
        point.text = "Point a phone here"
        point.font = .systemFont(ofSize: 13)
        point.textColor = UIColor.white.withAlphaComponent(0.75)
        let stack = UIStackView(arrangedSubviews: [JoinCode.view(join.qr, about: side, scale: scale), JoinCode.codeLabel(join.code, size: 20), point])
        stack.axis = .vertical
        stack.alignment = .center
        stack.spacing = 6
        stack.translatesAutoresizingMaskIntoConstraints = false
        addSubview(stack)
        NSLayoutConstraint.activate([
            stack.leadingAnchor.constraint(equalTo: leadingAnchor, constant: 10),
            stack.trailingAnchor.constraint(equalTo: trailingAnchor, constant: -10),
            stack.topAnchor.constraint(equalTo: topAnchor, constant: 10),
            stack.bottomAnchor.constraint(equalTo: bottomAnchor, constant: -10)
        ])
    }

    required init?(coder: NSCoder) { nil }
}

/// The sheet "Show the code" opens: the QR code large, the code, how many have joined, the link, and Leave.
final class JoinSheet: UIViewController {
    private let says = UILabel()
    private let join: Chrome.Together.Join
    private let leave: () -> Void

    init(_ t: Chrome.Together, join: Chrome.Together.Join, leave: @escaping () -> Void) {
        self.join = join
        self.leave = leave
        super.init(nibName: nil, bundle: nil)
        says.text = JoinCode.says(t)
        modalPresentationStyle = .formSheet
        preferredContentSize = CGSize(width: 380, height: 560)
    }

    required init?(coder: NSCoder) { nil }

    override func viewDidLoad() {
        super.viewDidLoad()
        view.backgroundColor = .systemBackground
        let qr = JoinCode.view(join.qr, about: 300, scale: traitCollection.displayScale)
        qr.isAccessibilityElement = true
        qr.accessibilityLabel = "The code to join, as a QR code"
        let code = JoinCode.codeLabel(join.code, size: 34)
        code.accessibilityLabel = join.code.map { String($0) }.joined(separator: " ")
        says.font = .preferredFont(forTextStyle: .body)
        says.adjustsFontForContentSizeCategory = true
        says.numberOfLines = 0
        says.textAlignment = .center
        let link = UILabel()
        link.text = join.url.replacingOccurrences(of: "https://", with: "")
        link.font = .preferredFont(forTextStyle: .footnote)
        link.adjustsFontForContentSizeCategory = true
        link.textColor = .secondaryLabel
        link.numberOfLines = 0
        link.textAlignment = .center
        var c = UIButton.Configuration.plain()
        c.title = "Leave"
        c.baseForegroundColor = .systemRed
        let leaving = UIButton(configuration: c, primaryAction: UIAction { [weak self] _ in
            self?.dismiss(animated: true)
            self?.leave()
        })
        var d = UIButton.Configuration.borderedProminent()
        d.title = "Done"
        let done = UIButton(configuration: d, primaryAction: UIAction { [weak self] _ in self?.dismiss(animated: true) })
        let stack = UIStackView(arrangedSubviews: [qr, code, says, link, done, leaving])
        stack.axis = .vertical
        stack.alignment = .center
        stack.spacing = 12
        stack.setCustomSpacing(20, after: link)
        stack.translatesAutoresizingMaskIntoConstraints = false
        view.addSubview(stack)
        NSLayoutConstraint.activate([
            stack.centerXAnchor.constraint(equalTo: view.safeAreaLayoutGuide.centerXAnchor),
            stack.centerYAnchor.constraint(equalTo: view.safeAreaLayoutGuide.centerYAnchor),
            stack.leadingAnchor.constraint(greaterThanOrEqualTo: view.safeAreaLayoutGuide.leadingAnchor, constant: 20),
            stack.trailingAnchor.constraint(lessThanOrEqualTo: view.safeAreaLayoutGuide.trailingAnchor, constant: -20)
        ])
    }

    /// The room changed: how many have joined, as it is now.
    func update(_ t: Chrome.Together) { says.text = JoinCode.says(t) }
}

extension ToyView {
    /// The corner's card while this is the big screen and its room is open; gone otherwise. The open sheet follows the
    /// room, and goes when this is no longer the screen.
    func showJoin(_ t: Chrome.Together?) {
        let isScreen = t.map { $0.screen && $0.role == "screen" && $0.state != "alone" && $0.state != "full" } ?? false
        if let t, isScreen {
            joinSheet?.update(t)
        } else if let sheet = joinSheet, !sheet.isBeingDismissed {
            sheet.dismiss(animated: true)
        }
        let join = isScreen && t?.state == "open" ? t?.join : nil
        guard join?.url != joinCorner?.url else { return }
        joinCorner?.removeFromSuperview()
        joinCorner = nil
        guard let join else { return }
        let side = min(max(min(bounds.width, bounds.height) * 0.14, 96), 180)
        let card = JoinCorner(join, side: side, scale: traitCollection.displayScale)
        addSubview(card)
        NSLayoutConstraint.activate([
            card.leadingAnchor.constraint(equalTo: safeAreaLayoutGuide.leadingAnchor, constant: 16),
            card.bottomAnchor.constraint(equalTo: safeAreaLayoutGuide.bottomAnchor, constant: -16)
        ])
        joinCorner = card
    }

    /// The sheet with the code to join, large.
    func showJoinSheet(_ t: Chrome.Together) {
        guard let root = window?.rootViewController, let join = t.join, joinSheet == nil else { return }
        let sheet = JoinSheet(t, join: join) { [weak self] in self?.tell(["together": "leave"]) }
        joinSheet = sheet
        root.present(sheet, animated: true)
    }
}
