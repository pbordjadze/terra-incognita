// The iPhone's own controls around the toy, where the kit drew its own before (toy-kit's chrome.rs, `In::Frame`
// with native_chrome): a back button and the left edge's swipe for the chrome's way back (Terra: back to the
// Earth), and an info button for the toy's mark, with an amber dot while a rule is switched off. Liquid Glass
// where the system has it (iOS 26), a blurred disc before it, always in the dark appearance: Terra is night (the
// Earth on its night page, the toys mostly dark). The info and reaction buttons are one group, as a navigation
// bar's trailing pair is: on iOS 26 they sit in one glass container (`UIGlassContainerEffect`), so their glass
// is drawn together and flows between them as one comes or goes. The sheet they open is Sheet.swift's.
import UIKit

/// A round glass button with an SF Symbol, 44 points across, and a dot it can show at its shoulder.
final class GlassButton: UIButton {
    let dot = UIView()
    /// Where its glint's ring is drawn (the toy's view: the button may sit inside a glass container).
    weak var ringHost: UIView?

    init(symbol: String, label: String) {
        super.init(frame: CGRect(x: 0, y: 0, width: 44, height: 44))
        var c: UIButton.Configuration
        if #available(iOS 26.0, *) {
            c = .glass()
        } else {
            c = .filled()
            let blur = UIVisualEffectView(effect: UIBlurEffect(style: .systemUltraThinMaterialDark))
            c.background.customView = blur
            c.baseForegroundColor = .white
        }
        c.image = UIImage(systemName: symbol, withConfiguration: UIImage.SymbolConfiguration(pointSize: 17, weight: .semibold))
        c.cornerStyle = .capsule
        c.contentInsets = .zero
        configuration = c
        accessibilityLabel = label
        overrideUserInterfaceStyle = .dark
        dot.backgroundColor = UIColor(red: 1.0, green: 0.72, blue: 0.2, alpha: 1)
        dot.layer.cornerRadius = 4.5
        dot.frame = CGRect(x: 33, y: 2, width: 9, height: 9)
        dot.isUserInteractionEnabled = false
        dot.isHidden = true
        addSubview(dot)
        alpha = 0
        isHidden = true
    }
    required init?(coder: NSCoder) { fatalError() }

    /// Whether the chrome last asked for it (not `isHidden`, which lags a fade).
    private var wanted = false
    /// Whether the chrome last said it glints (a ring breathes out once as that turns true).
    private var glinting = false

    /// A ring breathing out of the button, once, as the chrome's glint turns on (none under Reduce Motion).
    func glint(_ on: Bool) {
        defer { glinting = on }
        guard on, !glinting, !UIAccessibility.isReduceMotionEnabled, let host = ringHost ?? superview else { return }
        let ring = CAShapeLayer()
        ring.path = UIBezierPath(ovalIn: bounds).cgPath
        ring.frame = convert(bounds, to: host)
        ring.fillColor = nil
        ring.strokeColor = UIColor.white.cgColor
        ring.lineWidth = 1.5
        ring.opacity = 0
        host.layer.addSublayer(ring)
        let grow = CABasicAnimation(keyPath: "transform.scale")
        grow.fromValue = 1.0
        grow.toValue = 1.9
        let fade = CABasicAnimation(keyPath: "opacity")
        fade.fromValue = 0.9
        fade.toValue = 0.0
        let both = CAAnimationGroup()
        both.animations = [grow, fade]
        both.duration = 1.6
        both.timingFunction = CAMediaTimingFunction(name: .easeOut)
        CATransaction.begin()
        CATransaction.setCompletionBlock { ring.removeFromSuperlayer() }
        ring.add(both, forKey: "glint")
        CATransaction.commit()
    }

    /// Shown or hidden, faded; asked again mid-fade, it turns back.
    func show(_ on: Bool) {
        guard on != wanted else { return }
        wanted = on
        if on { isHidden = false }
        UIView.animate(withDuration: 0.25, delay: 0, options: [.beginFromCurrentState], animations: { self.alpha = on ? 1 : 0 }, completion: { _ in
            if !self.wanted { self.isHidden = true }
        })
    }
}

extension ToyView {
    /// The buttons and the edge's swipe, made once.
    func makeControls() {
        backButton.addAction(UIAction { [weak self] _ in self?.goBack() }, for: .touchUpInside)
        infoButton.addAction(UIAction { [weak self] _ in self?.tell(["mark": ["t": CACurrentMediaTime()]]) }, for: .touchUpInside)
        addSubview(backButton)
        reactButton.showsMenuAsPrimaryAction = true
        infoButton.ringHost = self
        if #available(iOS 26.0, *) {
            let group = UIGlassContainerEffect()
            group.spacing = 12
            cornerGlass.effect = group
            cornerGlass.contentView.addSubview(reactButton)
            cornerGlass.contentView.addSubview(infoButton)
            addSubview(cornerGlass)
        } else {
            addSubview(infoButton)
            addSubview(reactButton)
        }
        edgePan.edges = .left
        edgePan.addTarget(self, action: #selector(edgeSwiped(_:)))
        edgePan.isEnabled = false
        addGestureRecognizer(edgePan)
    }

    /// The controls as the chrome says: the back button while there is a way back, the info button while the
    /// toy has a mark (its dot while a rule is off).
    func showControls(_ c: Chrome) {
        backButton.show(c.back != nil && c.backShown)
        if let back = c.back { backButton.accessibilityLabel = back }
        edgePan.isEnabled = c.back != nil || c.caption != nil
        infoButton.show(c.mark.what != "none")
        infoButton.dot.isHidden = !c.mark.off
        infoButton.glint(c.mark.glint)
        infoButton.accessibilityLabel = c.mark.what == "demo" ? "Show me" : "About this toy"
        infoButton.accessibilityValue = c.mark.off ? "A rule is off" : nil
    }

    /// In the safe area's top corners, 16 points in.
    func layoutControls() {
        let top = max(safeAreaInsets.top, 12) + 4
        backButton.frame = CGRect(x: safeAreaInsets.left + 16, y: top, width: 44, height: 44)
        let info = CGRect(x: bounds.width - safeAreaInsets.right - 60, y: top, width: 44, height: 44)
        // (the reaction's beside it, the pair as a navigation bar's trailing buttons)
        let react = info.offsetBy(dx: -52, dy: 0)
        if cornerGlass.superview == self {
            cornerGlass.frame = react.union(info)
            infoButton.frame = info.offsetBy(dx: -react.minX, dy: -react.minY)
            reactButton.frame = react.offsetBy(dx: -react.minX, dy: -react.minY)
        } else {
            infoButton.frame = info
            reactButton.frame = react
        }
    }

    /// The chrome's way back (with the sheet or the demo showing, the kit closes that first).
    func goBack() {
        tell(["back": ["t": CACurrentMediaTime()]])
    }

    @objc func edgeSwiped(_ g: UIScreenEdgePanGestureRecognizer) {
        guard g.state == .ended else { return }
        if g.translation(in: self).x > 60 || g.velocity(in: self).x > 400 { goBack() }
    }
}

extension ToyView {
    /// The toy as it looks now, as an image: drawn again offscreen by the kit (toy_snapshot), so the sheet over
    /// it is not in the picture.
    func snapshot() -> UIImage? {
        guard let shell else { return nil }
        var w: UInt32 = 0, h: UInt32 = 0
        guard let p = toy_snapshot(shell, &w, &h), w > 0, h > 0 else { return nil }
        let data = Data(bytes: p, count: Int(w) * Int(h) * 4)
        guard let provider = CGDataProvider(data: data as CFData),
              let image = CGImage(width: Int(w), height: Int(h), bitsPerComponent: 8, bitsPerPixel: 32, bytesPerRow: Int(w) * 4,
                                  space: CGColorSpace(name: CGColorSpace.sRGB)!,
                                  bitmapInfo: CGBitmapInfo(rawValue: CGImageAlphaInfo.noneSkipLast.rawValue),
                                  provider: provider, decode: nil, shouldInterpolate: false, intent: .defaultIntent) else { return nil }
        return UIImage(cgImage: image, scale: (layer as? CAMetalLayer)?.contentsScale ?? 3, orientation: .up)
    }

    /// The system's share sheet with the toy as it looks now and its name and place in words.
    func share(from presenter: UIViewController, item: UIBarButtonItem?) {
        var items: [Any] = []
        if let image = snapshot() { items.append(image) }
        if let about = chrome?.about { items.append(about.place.isEmpty ? about.name : "\(about.name), \(about.place)") }
        guard !items.isEmpty else { return }
        let share = UIActivityViewController(activityItems: items, applicationActivities: nil)
        share.popoverPresentationController?.barButtonItem = item
        presenter.present(share, animated: true)
    }
}
