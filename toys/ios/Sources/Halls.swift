// The switch between the museum's wings as Earths of their own (toy-kit's chrome.rs `Halls`; Terra's halls.rs):
// Place, Animation, Sound, Science, as iOS's own segmented control, on Liquid Glass where the system has it,
// at the foot of the bare Earth. A pick tells the kit (`In::Hall`), which dissolves the Earth into that wing's
// and moves every light to where its film, its instrument or its study came from.
import UIKit

extension ToyView {
    /// The control, made once: its segments come with the first chrome that offers it.
    func makeHalls() {
        hallsSwitch.overrideUserInterfaceStyle = .dark
        hallsSwitch.selectedSegmentTintColor = UIColor(white: 1, alpha: 0.22)
        hallsSwitch.setTitleTextAttributes([.foregroundColor: UIColor.white, .font: UIFont.preferredFont(forTextStyle: .subheadline)], for: .normal)
        hallsSwitch.accessibilityLabel = "Museum"
        hallsSwitch.alpha = 0
        hallsSwitch.isHidden = true
        hallsSwitch.addAction(UIAction { [weak self] _ in
            guard let self, let wings = self.hallsNow?.wings, wings.indices.contains(self.hallsSwitch.selectedSegmentIndex) else { return }
            self.tell(["hall": ["kind": wings[self.hallsSwitch.selectedSegmentIndex].kind]])
            self.haptic.impactOccurred()
        }, for: .valueChanged)
        addSubview(hallsSwitch)
    }

    /// As the chrome says: shown while the Earth is bare, its segments the wings, the one showing selected.
    func showHalls(_ h: Chrome.Halls?) {
        let on = h != nil
        if on { hallsSwitch.isHidden = false }
        UIView.animate(withDuration: 0.25, delay: 0, options: [.beginFromCurrentState], animations: { self.hallsSwitch.alpha = on ? 1 : 0 }, completion: { _ in
            if self.hallsNow == nil { self.hallsSwitch.isHidden = true }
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
        hallsSwitch.frame = CGRect(x: (bounds.width - w) / 2, y: bottom - h, width: w, height: h)
    }
}
