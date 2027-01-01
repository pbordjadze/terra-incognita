// The toy's sheet as the iPhone's own (toy-kit's chrome.rs `Sheet`): a system sheet with a grabber, sized
// to what it holds and undimmed there, so the toy stays live above it while a rule is switched; pulled up to
// full height when the words need it. The rules page (the switches, "Show me" and the museum's wings, then the
// lines, the note and the style's credit) is its root; the origins page (the museum: a wing's labels, its other wings as
// tabs) is pushed onto it, and the navigation's own back returns. Every change is the kit's: the sheet sends what the reader did (`tell`) and shows what
// the chrome says next; a swipe down or Close is "close". Always dark, as Terra is night; on iOS 26 the page is
// clear, so the sheet is the system's Liquid Glass with the toy softly behind it.
import UIKit

final class ToySheet: UINavigationController, UIAdaptivePresentationControllerDelegate, UINavigationControllerDelegate {
    weak var toy: ToyView?
    static let fit = UISheetPresentationController.Detent.Identifier("fit")
    /// Each museum wing's sign on its door.
    static let sign = ["look": "film", "sound": "music.note", "real": "atom", "game": "checkerboard.rectangle", "place": "mappin.and.ellipse"]

    init(toy: ToyView) {
        self.toy = toy
        super.init(nibName: nil, bundle: nil)
        delegate = self
        overrideUserInterfaceStyle = .dark
        navigationBar.prefersLargeTitles = false
        presentationController?.delegate = self
        if let s = sheetPresentationController {
            let fit = UISheetPresentationController.Detent.custom(identifier: ToySheet.fit) { [weak self] ctx in
                min(self?.fittedHeight ?? 320, ctx.maximumDetentValue * 0.55)
            }
            s.detents = [fit, .large()]
            s.largestUndimmedDetentIdentifier = ToySheet.fit
            s.prefersGrabberVisible = true
            s.prefersScrollingExpandsWhenScrolledToEdge = false
            s.prefersEdgeAttachedInCompactHeight = true
            s.widthFollowsPreferredContentSizeWhenEdgeAttached = true
            // (iOS 26's glass sheet takes the screen's own corners)
            if #unavailable(iOS 26.0) { s.preferredCornerRadius = 24 }
        }
    }
    required init?(coder: NSCoder) { fatalError() }

    /// The height the top page needs: the bar and the page's words and controls.
    var fittedHeight: CGFloat {
        guard let page = topViewController as? SheetPage else { return 320 }
        // (before it is first shown the sheet has no size of its own: the toy's width, a bar's height)
        let width = view.bounds.width > 0 ? view.bounds.width : (toy?.bounds.width ?? 390)
        let bar = navigationBar.frame.height > 0 ? navigationBar.frame.height : 56
        return bar + page.fittedHeight(width: max(width, 320))
    }

    /// The sheet as the chrome says: its page updated in place, the origins pushed, the rules popped back to.
    func show(_ s: Chrome.Sheet, about: Chrome.About?) {
        let pages = viewControllers.compactMap { $0 as? SheetPage }
        if s.page == "origins" {
            if let top = pages.last, top.origins {
                top.show(s, about: about)
            } else {
                let page = SheetPage(toy: toy, origins: true)
                page.show(s, about: about)
                if viewControllers.isEmpty { setViewControllers([page], animated: false) } else { pushViewController(page, animated: true) }
            }
        } else if let rules = pages.first(where: { !$0.origins }) {
            rules.show(s, about: about)
            if topViewController !== rules { popToViewController(rules, animated: true) }
        } else {
            let page = SheetPage(toy: toy, origins: false)
            page.show(s, about: about)
            setViewControllers([page], animated: !viewControllers.isEmpty)
        }
        resize()
    }

    /// The fitted detent, measured again (the words or the page changed).
    func resize() {
        guard let s = sheetPresentationController else { return }
        s.animateChanges { s.invalidateDetents() }
    }

    /// The navigation's own back from the origins: the kit's rules again.
    func navigationController(_ navigationController: UINavigationController, didShow viewController: UIViewController, animated: Bool) {
        if let page = viewController as? SheetPage, !page.origins, toy?.chrome?.sheet?.page == "origins" { toy?.tell("rules") }
        resize()
    }

    /// Swiped down: the kit closes its sheet.
    func presentationControllerDidDismiss(_ presentationController: UIPresentationController) {
        closed()
    }

    func close() {
        dismiss(animated: true)
        closed()
    }

    func closed() {
        guard let toy, toy.sheet === self else { return }
        toy.sheet = nil
        toy.tell("close")
    }

    override func accessibilityPerformEscape() -> Bool {
        close()
        return true
    }
}

/// One page of the sheet: its words, then (on the rules) the switches, the style's credit and the buttons.
final class SheetPage: UIViewController {
    weak var toy: ToyView?
    let origins: Bool
    let scroll = UIScrollView()
    let stack = UIStackView()
    var switches: [UISwitch] = []
    var shown: Chrome.Sheet?

    init(toy: ToyView?, origins: Bool) {
        self.toy = toy
        self.origins = origins
        super.init(nibName: nil, bundle: nil)
    }
    required init?(coder: NSCoder) { fatalError() }

    override func viewDidLoad() {
        super.viewDidLoad()
        if #available(iOS 26.0, *) {
            view.backgroundColor = .clear
        } else {
            view.backgroundColor = .systemBackground
        }
        stack.axis = .vertical
        stack.spacing = 10
        stack.translatesAutoresizingMaskIntoConstraints = false
        scroll.translatesAutoresizingMaskIntoConstraints = false
        scroll.alwaysBounceVertical = false
        scroll.addSubview(stack)
        view.addSubview(scroll)
        let content = scroll.contentLayoutGuide, frame = scroll.frameLayoutGuide
        NSLayoutConstraint.activate([
            scroll.topAnchor.constraint(equalTo: view.safeAreaLayoutGuide.topAnchor),
            scroll.bottomAnchor.constraint(equalTo: view.bottomAnchor),
            scroll.leadingAnchor.constraint(equalTo: view.leadingAnchor),
            scroll.trailingAnchor.constraint(equalTo: view.trailingAnchor),
            stack.topAnchor.constraint(equalTo: content.topAnchor, constant: 8),
            stack.bottomAnchor.constraint(equalTo: content.bottomAnchor, constant: -20),
            stack.leadingAnchor.constraint(equalTo: frame.leadingAnchor, constant: 20),
            stack.trailingAnchor.constraint(equalTo: frame.trailingAnchor, constant: -20)
        ])
        if !origins {
            let close = UIBarButtonItem(systemItem: .close, primaryAction: UIAction { [weak self] _ in
                (self?.navigationController as? ToySheet)?.close()
            })
            navigationItem.rightBarButtonItem = close
            let share = UIBarButtonItem(image: UIImage(systemName: "square.and.arrow.up"), primaryAction: UIAction { [weak self] _ in
                guard let self, let toy = self.toy else { return }
                toy.share(from: self, item: self.navigationItem.leftBarButtonItem)
            })
            share.accessibilityLabel = "Share"
            navigationItem.leftBarButtonItem = share
        }
        if let shown { build(shown) }
    }

    /// The page's height at `width`, below the bar.
    func fittedHeight(width: CGFloat) -> CGFloat {
        loadViewIfNeeded()
        let size = stack.systemLayoutSizeFitting(CGSize(width: width - 40, height: 0),
                                                 withHorizontalFittingPriority: .required, verticalFittingPriority: .fittingSizeLevel)
        return size.height + 28
    }

    /// The chrome's page: the switches moved in place when only they changed, else built again.
    func show(_ s: Chrome.Sheet, about: Chrome.About?) {
        navigationItem.title = !origins ? (about?.name ?? "") : (s.wings.isEmpty ? "Where this comes from" : "In the museum")
        let same = shown.map { a in
            a.lines == s.lines && a.note == s.note && a.style == s.style && a.demo == s.demo && a.origins == s.origins
                && a.exhibits == s.exhibits && a.wings == s.wings && a.wing == s.wing
                && a.switches.map(\.label) == s.switches.map(\.label)
        } ?? false
        shown = s
        guard isViewLoaded else { return }
        if same {
            for (toggle, sw) in zip(switches, s.switches) where toggle.isOn != sw.on { toggle.setOn(sw.on, animated: true) }
        } else {
            build(s)
        }
    }

    func build(_ s: Chrome.Sheet) {
        for v in stack.arrangedSubviews { v.removeFromSuperview() }
        switches = []
        // the rules page: what a finger can do first (the switches, "Show me"), then the words, then the credit
        if !s.switches.isEmpty {
            for (i, sw) in s.switches.enumerated() { stack.addArrangedSubview(row(sw, i)) }
        }
        if s.demo || (s.origins && s.wings.isEmpty) { stack.addArrangedSubview(buttons(s)) }
        if !origins && !s.wings.isEmpty { doors(s.wings) }
        if origins && s.wings.count > 1 { stack.addArrangedSubview(tabs(s)) }
        if let last = stack.arrangedSubviews.last { stack.setCustomSpacing(18, after: last) }
        for line in s.lines { stack.addArrangedSubview(text(line, .body, .label)) }
        if !s.note.isEmpty { stack.addArrangedSubview(text(s.note, .footnote, .secondaryLabel)) }
        if let style = s.style {
            if let before = stack.arrangedSubviews.last { stack.setCustomSpacing(16, after: before) }
            stack.addArrangedSubview(text(style.credit, .footnote, .secondaryLabel))
        }
        for e in s.exhibits {
            if let before = stack.arrangedSubviews.last { stack.setCustomSpacing(24, after: before) }
            stack.addArrangedSubview(label(e))
        }
    }

    /// The museum's wings as doors under "In the museum": one tinted tile each, its sign over its name, a tap
    /// opening that wing's labels.
    func doors(_ wings: [Chrome.Wing]) {
        if let last = stack.arrangedSubviews.last { stack.setCustomSpacing(20, after: last) }
        let head = text("In the museum", .footnote, .secondaryLabel)
        head.accessibilityTraits = .header
        stack.addArrangedSubview(head)
        stack.setCustomSpacing(8, after: head)
        let tiles: [UIButton] = wings.map { w in
            var c = UIButton.Configuration.tinted()
            c.title = w.name
            c.image = UIImage(systemName: ToySheet.sign[w.kind] ?? "building.columns")
            c.imagePlacement = .top
            c.imagePadding = 6
            c.titleLineBreakMode = .byTruncatingTail
            c.titleTextAttributesTransformer = UIConfigurationTextAttributesTransformer { a in
                var a = a
                a.font = UIFont.preferredFont(forTextStyle: .caption1)
                return a
            }
            c.contentInsets = NSDirectionalEdgeInsets(top: 12, leading: 4, bottom: 10, trailing: 4)
            c.cornerStyle = .large
            let b = UIButton(configuration: c, primaryAction: UIAction { [weak self] _ in
                self?.toy?.tell(["wing": ["kind": w.kind]])
            })
            b.accessibilityLabel = "\(w.name), in the museum"
            return b
        }
        let row = UIStackView(arrangedSubviews: tiles)
        row.distribution = .fillEqually
        row.spacing = 8
        stack.addArrangedSubview(row)
    }

    /// The origins page's wings as a segmented control, the shown one chosen.
    func tabs(_ s: Chrome.Sheet) -> UIView {
        let seg = UISegmentedControl(items: s.wings.map(\.name))
        seg.selectedSegmentIndex = s.wings.firstIndex { $0.kind == s.wing } ?? 0
        seg.addAction(UIAction { [weak self, weak seg] _ in
            guard let seg, let shown = self?.shown, seg.selectedSegmentIndex < shown.wings.count else { return }
            self?.toy?.tell(["wing": ["kind": shown.wings[seg.selectedSegmentIndex].kind]])
        }, for: .valueChanged)
        return seg
    }

    /// A museum label: the work in italic serif, who/where/when, how it was made, and a link out to the original
    /// (Safari, outside the app). Its wing is the tab above it.
    func label(_ e: Chrome.Exhibit) -> UIView {
        let title = text(e.title, .title3, .label)
        let base = UIFont.preferredFont(forTextStyle: .title3).fontDescriptor
        if let serif = base.withDesign(.serif)?.withSymbolicTraits(.traitItalic) {
            title.font = UIFontMetrics(forTextStyle: .title3).scaledFont(for: UIFont(descriptor: serif, size: 0))
        }
        var views: [UIView] = [title, text(e.by, .subheadline, .secondaryLabel), text(e.how, .body, .label)]
        if let see = e.see, let url = URL(string: see.url) {
            var c = UIButton.Configuration.plain()
            c.title = see.label
            c.image = UIImage(systemName: "arrow.up.right", withConfiguration: UIImage.SymbolConfiguration(scale: .small))
            c.imagePlacement = .trailing
            c.imagePadding = 4
            c.contentInsets = NSDirectionalEdgeInsets(top: 6, leading: 0, bottom: 6, trailing: 0)
            let b = UIButton(configuration: c, primaryAction: UIAction { _ in UIApplication.shared.open(url) })
            b.accessibilityHint = "Opens in Safari"
            b.contentHorizontalAlignment = .leading
            views.append(b)
        }
        let v = UIStackView(arrangedSubviews: views)
        v.axis = .vertical
        v.spacing = 3
        return v
    }

    func text(_ s: String, _ style: UIFont.TextStyle, _ color: UIColor) -> UILabel {
        let l = UILabel()
        l.text = s
        l.font = UIFont.preferredFont(forTextStyle: style)
        l.adjustsFontForContentSizeCategory = true
        l.numberOfLines = 0
        l.textColor = color
        return l
    }

    /// A rule as a switch: its words on the left, the switch on the right, a whole row tall enough to hit.
    func row(_ sw: Chrome.Switch, _ i: Int) -> UIView {
        let label = text(sw.label, .body, .label)
        label.isAccessibilityElement = false
        let toggle = UISwitch()
        toggle.isOn = sw.on
        toggle.tag = i
        toggle.accessibilityLabel = sw.label
        toggle.addAction(UIAction { [weak self, weak toggle] _ in
            guard let toggle else { return }
            self?.toy?.tell(["switch": ["i": toggle.tag, "on": toggle.isOn] as [String: Any]])
            // a toy that keeps the rule as it was sends no new chrome: the switch goes back to what the kit says
            DispatchQueue.main.asyncAfter(deadline: .now() + 0.3) { [weak self, weak toggle] in
                guard let toggle, let shown = self?.shown, toggle.tag < shown.switches.count else { return }
                let on = shown.switches[toggle.tag].on
                if toggle.isOn != on { toggle.setOn(on, animated: true) }
            }
        }, for: .valueChanged)
        switches.append(toggle)
        let row = UIStackView(arrangedSubviews: [label, toggle])
        row.alignment = .center
        row.spacing = 12
        row.heightAnchor.constraint(greaterThanOrEqualToConstant: 44).isActive = true
        return row
    }

    /// "Show me" and (a toy whose origins are words, not a museum) "Where this comes from", side by side.
    func buttons(_ s: Chrome.Sheet) -> UIView {
        var out: [UIButton] = []
        if s.demo {
            // (the sheet's one main action: prominent glass where the system has it)
            var c: UIButton.Configuration
            if #available(iOS 26.0, *) { c = .prominentGlass() } else { c = .tinted() }
            c.title = "Show me"
            c.image = UIImage(systemName: "play.fill")
            c.imagePadding = 6
            c.cornerStyle = .capsule
            out.append(UIButton(configuration: c, primaryAction: UIAction { [weak self] _ in
                self?.toy?.tell(["demo": ["t": CACurrentMediaTime()]])
            }))
        }
        if s.origins && s.wings.isEmpty {
            var c = UIButton.Configuration.plain()
            c.title = "Where this comes from"
            c.image = UIImage(systemName: "chevron.forward", withConfiguration: UIImage.SymbolConfiguration(scale: .small))
            c.imagePlacement = .trailing
            c.imagePadding = 4
            out.append(UIButton(configuration: c, primaryAction: UIAction { [weak self] _ in self?.toy?.tell("origins") }))
        }
        let row = UIStackView(arrangedSubviews: out)
        row.spacing = 12
        row.alignment = .center
        let wrap = UIStackView(arrangedSubviews: [row, UIView()])
        wrap.axis = .horizontal
        if let last = stack.arrangedSubviews.last { stack.setCustomSpacing(14, after: last) }
        return wrap
    }
}

extension ToyView {
    /// The sheet as the chrome says: presented when it opens, its page shown as it changes, put away when it
    /// closes (the kit closed it: "Show me", a touch on the toy, the way back).
    func showSheet(_ s: Chrome.Sheet?, about: Chrome.About?) {
        if let s {
            if let sheet {
                sheet.show(s, about: about)
                return
            }
            guard let root = window?.rootViewController else { tell("close"); return }
            if let up = root.presentedViewController {
                // the last sheet still sliding away: opened once it has gone
                if up is ToySheet, up.isBeingDismissed {
                    DispatchQueue.main.asyncAfter(deadline: .now() + 0.35) { [weak self] in
                        guard let self, self.sheet == nil else { return }
                        self.showSheet(self.chrome?.sheet, about: self.chrome?.about)
                    }
                    return
                }
                // (the file picker is up: the sheet waits for another time, and the kit hears it closed)
                tell("close")
                return
            }
            let sheet = ToySheet(toy: self)
            sheet.show(s, about: about)
            self.sheet = sheet
            root.present(sheet, animated: true)
        } else if let sheet {
            self.sheet = nil
            // from what presented it, so a share sheet over it goes too, not only that
            if let below = sheet.presentingViewController, !sheet.isBeingDismissed { below.dismiss(animated: true) }
        }
    }
}
