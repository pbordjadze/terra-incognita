// The switch between the museum's wings as Earths of their own (toy-kit's chrome.rs `Halls`; Terra's halls.rs):
// Place, Animation, Sound, Science, as iOS's own segmented control at the foot of the bare Earth. On iOS 26 it
// stands in a clear toolbar, as a bar's picker does, which sets it on the system's Liquid Glass (a segmented
// control left on its own gets only a flat grey track), the bar's own shared glass behind the item hidden, so there
// is one capsule and not two; before, it stands alone. A pick tells the kit
// (`In::Hall`), which dissolves the Earth into that wing's and moves every light to where its film, its
// instrument or its study came from.
import UIKit

extension ToyView {
    /// The control, made once: its segments come with the first chrome that offers it.
    func makeHalls() {
        hallsSwitch.overrideUserInterfaceStyle = .dark
        if #unavailable(iOS 26.0) { hallsSwitch.selectedSegmentTintColor = UIColor(white: 1, alpha: 0.22) }
        hallsSwitch.setTitleTextAttributes([.foregroundColor: UIColor.white, .font: UIFont.preferredFont(forTextStyle: .subheadline)], for: .normal)
        hallsSwitch.accessibilityLabel = "Museum"
        if #available(iOS 26.0, *) {
            let bar = UIToolbar()
            let clear = UIToolbarAppearance()
            clear.configureWithTransparentBackground()
            bar.standardAppearance = clear
            bar.compactAppearance = clear
            bar.overrideUserInterfaceStyle = .dark
            // (the item without the bar's own glass behind it: the switch draws its own capsule of glass, and the
            // bar's shared one around it showed as a second bar, one inside the other)
            let item = UIBarButtonItem(customView: hallsSwitch)
            item.hidesSharedBackground = true
            bar.items = [.flexibleSpace(), item, .flexibleSpace()]
            hallsHost = bar
        }
        hallsHost.alpha = 0
        hallsHost.isHidden = true
        hallsSwitch.addAction(UIAction { [weak self] _ in
            guard let self, let wings = self.hallsNow?.wings, wings.indices.contains(self.hallsSwitch.selectedSegmentIndex) else { return }
            self.tell(["hall": ["kind": wings[self.hallsSwitch.selectedSegmentIndex].kind]])
            self.haptic.impactOccurred()
        }, for: .valueChanged)
        addSubview(hallsHost)
    }

    /// As the chrome says: shown while the Earth is bare, its segments the wings, the one showing selected.
    func showHalls(_ h: Chrome.Halls?) {
        let on = h != nil
        if on { hallsHost.isHidden = false }
        UIView.animate(withDuration: 0.25, delay: 0, options: [.beginFromCurrentState], animations: { self.hallsHost.alpha = on ? 1 : 0 }, completion: { _ in
            if self.hallsNow == nil { self.hallsHost.isHidden = true }
        })
        defer { hallsNow = h }
        guard let h else { return }
        if h.wings != hallsNow?.wings {
            hallsSwitch.removeAllSegments()
            for (i, w) in h.wings.enumerated() { hallsSwitch.insertSegment(withTitle: w.name, at: i, animated: false) }
            setNeedsLayout()
        }
        let i = h.wings.firstIndex { $0.kind == h.shown } ?? UISegmentedControl.noSegment
        if hallsSwitch.selectedSegmentIndex != i { hallsSwitch.selectedSegmentIndex = i }
    }

    /// At the foot of the safe area, in the middle, as wide as its words want and never past the screen's margins.
    func layoutHalls() {
        // the reader's text size: titles in the size they chose, and the control as tall as they need
        let font = UIFont.preferredFont(forTextStyle: .subheadline)
        if (hallsSwitch.titleTextAttributes(for: .normal)?[.font] as? UIFont)?.pointSize != font.pointSize {
            hallsSwitch.setTitleTextAttributes([.foregroundColor: UIColor.white, .font: font], for: .normal)
        }
        let size = hallsSwitch.sizeThatFits(CGSize(width: bounds.width - 32, height: 40))
        let h = max(36, size.height)
        let w = min(max(size.width, 280), bounds.width - safeAreaInsets.left - safeAreaInsets.right - 32)
        let bottom = bounds.height - max(safeAreaInsets.bottom, 12) - 12
        if hallsHost === hallsSwitch {
            hallsSwitch.frame = CGRect(x: (bounds.width - w) / 2, y: bottom - h, width: w, height: h)
        } else {
            // (the toolbar a little wider than its item, the switch's size, centred by the spaces; no wider, so
            // the Earth beside it still takes touches)
            hallsSwitch.frame.size = CGSize(width: w, height: h)
            hallsHost.frame = CGRect(x: (bounds.width - w) / 2 - 16, y: bottom - h - 6, width: w + 32, height: h + 12)
            hallsHost.setNeedsLayout()
        }
    }
}
