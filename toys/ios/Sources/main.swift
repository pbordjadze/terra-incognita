// The iPhone's frame (toys/README.md): a UIKit app whose one view is a CAMetalLayer the toy's Rust library
// draws on (toy-kit's one frame core, frame.rs, through the C ABI in toy.h). Touches go in as pointer events in
// points; a display link asks for a frame at the screen's rate; the toy's sound, if it has one, is pulled by an
// AVAudioEngine source node on the audio thread. Around it, the chrome the kit describes as data (Chrome.swift),
// in UIKit's own controls; the senses the toy asks for, and no others.
import UIKit
import QuartzCore
import AVFoundation
import CoreMotion
import UniformTypeIdentifiers

final class ToyView: UIView, UIDocumentPickerDelegate {
    override static var layerClass: AnyClass { CAMetalLayer.self }
    var shell: OpaquePointer?
    var synth: OpaquePointer?
    var link: CADisplayLink?
    var engine: AVAudioEngine?
    /// The phone's own motion, for shakes (toy-kit's shake.rs): iOS's shake event comes only while Shake to
    /// Undo is on (Settings › Accessibility › Touch), so the motion is read here as well. No permission:
    /// Core Motion's accelerometer needs none.
    let motion = CMMotionManager()
    var touchIds: [ObjectIdentifier: UInt64] = [:]
    var nextTouchId: UInt64 = 1
    /// The haptic intents (toy-kit's `Haptic`), lightest to heaviest.
    let haptic = UIImpactFeedbackGenerator(style: .light)
    let softHaptic = UIImpactFeedbackGenerator(style: .soft)
    let firmHaptic = UIImpactFeedbackGenerator(style: .medium)
    let thudHaptic = UIImpactFeedbackGenerator(style: .heavy)
    /// The chrome as the toy last described it (toy-kit's chrome.rs).
    var chrome: Chrome?
    /// Whether the device's motion runs with the compass (the magnetometer) on.
    var motionCompass = false
    /// The info mark's one line, in the system's text (it follows the reader's text size; VoiceOver
    /// reads it), shown while the kit plays the mark's demo (toy-kit's info.rs), on Liquid Glass (iOS 26; a dark
    /// blur before it), in the dark appearance so it reads over a bright scene (frost, snow) as over night.
    let caption = UILabel()
    let captionGlass = UIVisualEffectView(effect: UIBlurEffect(style: .systemUltraThinMaterialDark))
    var captionText: String?
    /// The toy's own buttons (toy_buttons: Terra's lights), kept by label so VoiceOver's focus stays put.
    var buttonElements: [String: ButtonElement] = [:]
    /// The frame's own controls (Controls.swift) and the system sheet while it shows (Sheet.swift).
    let backButton = GlassButton(symbol: "chevron.backward", label: "Back")
    let infoButton = GlassButton(symbol: "info", label: "About this toy")
    /// The reader's reaction to the open toy (Reactions.swift), and the one its menu was made for.
    let reactButton = GlassButton(symbol: "heart", label: "Your reaction")
    var reactionNow: Chrome.Reaction?
    /// Playing together (Together.swift): its button, the state its menu was made for, the socket to the relay.
    let togetherButton = GlassButton(symbol: "person.2", label: "Play together")
    var togetherNow: Chrome.Together?
    /// Round a big screen (TogetherScreen.swift): the corner's card with the code to join, and the sheet with it large.
    var joinCorner: JoinCorner?
    weak var joinSheet: JoinSheet?
    var socket: URLSessionWebSocketTask?
    /// The switch between the museum's wings' Earths (Halls.swift), and the chrome's last word on it.
    let hallsSwitch = UISegmentedControl()
    /// What holds it on the screen: on iOS 26 a clear toolbar, which sets it on the system's glass; the switch
    /// itself before (Halls.swift).
    lazy var hallsHost: UIView = hallsSwitch
    var hallsNow: Chrome.Halls?
    let edgePan = UIScreenEdgePanGestureRecognizer()
    var sheet: ToySheet?

    let label = UILabel()
    var labelNow: Chrome.Label?
    /// (TOY_OPEN=rules, origins, switches, info or back (the chrome's way back: Terra's card put away), or several with commas, set by tools/toys/sim_launch.sh: opens
    /// each once, the first TOY_OPEN_AFTER seconds in, the next TOY_OPEN_EVERY seconds after)
    var openAt: [(String, Double)] = []
    /// The toy's quiet line at the top (toy_title: Screw's song), in the system's text.
    let title = UILabel()
    var titleText: String?
    /// The sound file the reader chose (the toy's "file" event), kept in the app's own storage
    /// (Application Support/opened/) and handed to the toy again at every launch.
    var picking = false

    override init(frame: CGRect) {
        super.init(frame: frame)
        isMultipleTouchEnabled = true
        backgroundColor = .black
        (layer as? CAMetalLayer)?.framebufferOnly = true
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (self: Self, _: UITraitCollection) in
            if let shell = self.shell { toy_set_night(shell, self.traitCollection.userInterfaceStyle == .dark) }
        }
        registerForTraitChanges([UITraitPreferredContentSizeCategory.self]) { (self: Self, _: UITraitCollection) in
            self.tellTextSize()
            // (the title and the demo's line take the new size's room, laid out once their fonts have it)
            self.setNeedsLayout()
        }
        label.maximumContentSizeCategory = ToyView.largestWords
        caption.font = UIFont.preferredFont(forTextStyle: .callout)
        caption.adjustsFontForContentSizeCategory = true
        caption.numberOfLines = 0
        caption.textAlignment = .center
        caption.textColor = UIColor(white: 1.0, alpha: 0.95)
        captionGlass.layer.cornerRadius = 18
        captionGlass.layer.cornerCurve = .continuous
        captionGlass.clipsToBounds = true
        captionGlass.overrideUserInterfaceStyle = .dark
        if #unavailable(iOS 26.0) {
            captionGlass.contentView.backgroundColor = UIColor(white: 0.06, alpha: 0.62)
        }
        captionGlass.contentView.addSubview(caption)
        captionGlass.alpha = 0
        if #available(iOS 26.0, *) {
            captionGlass.effect = nil
            captionGlass.alpha = 1
            caption.alpha = 0
        }
        captionGlass.isUserInteractionEnabled = false
        addSubview(captionGlass)
        title.font = UIFont.preferredFont(forTextStyle: .footnote)
        title.adjustsFontForContentSizeCategory = true
        title.numberOfLines = 1
        title.adjustsFontSizeToFitWidth = true // (a long title shrinks a little before it wraps: layoutTitle)
        title.minimumScaleFactor = 0.8
        title.lineBreakMode = .byTruncatingTail
        title.textAlignment = .center
        title.textColor = UIColor(white: 1.0, alpha: 0.55)
        title.isUserInteractionEnabled = false
        title.alpha = 0
        addSubview(title)
        label.numberOfLines = 0
        label.isUserInteractionEnabled = false
        label.alpha = 0
        addSubview(label)
        makeControls()
        makeHalls()
        let env = ProcessInfo.processInfo.environment
        if let what = env["TOY_OPEN"] {
            let first = CACurrentMediaTime() + (Double(env["TOY_OPEN_AFTER"] ?? "") ?? 8), every = Double(env["TOY_OPEN_EVERY"] ?? "") ?? 6
            openAt = what.split(separator: ",").enumerated().map { (String($0.element), first + Double($0.offset) * every) }
        }
    }
    required init?(coder: NSCoder) { fatalError() }

    override func didMoveToWindow() {
        super.didMoveToWindow()
        guard window != nil else { link?.invalidate(); link = nil; return }
        let scale = window?.screen.nativeScale ?? UIScreen.main.scale
        contentScaleFactor = scale
        (layer as? CAMetalLayer)?.contentsScale = scale
        // back in a window after leaving one: the toy is running, only its display link went with the window
        if shell == nil { start() } else { startLink() }
    }

    func start() {
        guard shell == nil, let metal = layer as? CAMetalLayer else { return }
        let w = UInt32(max(bounds.width * metal.contentsScale, 1)), h = UInt32(max(bounds.height * metal.contentsScale, 1))
        metal.drawableSize = CGSize(width: CGFloat(w), height: CGFloat(h))
        let assets = Bundle.main.resourcePath! + "/data"
        // the toy's log (a panic's message, a GPU error, a toy that could not start), in the app's
        // Documents, which the Files app shows: On My iPhone › <the toy> › toy-log.txt
        let log = FileManager.default.urls(for: .documentDirectory, in: .userDomainMask)[0].appendingPathComponent("toy-log.txt").path
        log.withCString { toy_set_log($0) }
        shell = assets.withCString { toy_new(Unmanaged.passUnretained(metal).toOpaque(), w, h, Double(metal.contentsScale), $0) }
        guard let shell else {
            NSLog("toy: the library did not start")
            showStartFailed()
            return
        }
        // the mark and the way back are this frame's own controls: the kit draws neither
        tell(["frame": ["native_chrome": true]])
        tellTextSize()
        toy_set_reduce_motion(shell, UIAccessibility.isReduceMotionEnabled)
        toy_set_night(shell, traitCollection.userInterfaceStyle == .dark)
        let store = FileManager.default.urls(for: .documentDirectory, in: .userDomainMask)[0].appendingPathComponent("toy.json").path
        store.withCString { toy_store(shell, $0) }
        if let kept = keptFile() { open(kept) }
        if let c = readChrome() { apply(c) }
        startSound()
        let center = NotificationCenter.default
        center.addObserver(forName: UIApplication.didEnterBackgroundNotification, object: nil, queue: .main) { [weak self] _ in
            if let shell = self?.shell { toy_pause(shell) }
            self?.takeEvents()
            self?.engine?.pause()
            self?.motion.stopDeviceMotionUpdates()
        }
        center.addObserver(forName: UIApplication.willEnterForegroundNotification, object: nil, queue: .main) { [weak self] _ in
            // a new engine, not the paused one: the route or the session may have changed while away (Sound.swift)
            self?.restartSound("back in front", coming: true)
            self?.startMotion()
        }
        center.addObserver(forName: UIApplication.didBecomeActiveNotification, object: nil, queue: .main) { [weak self] _ in
            self?.becomeFirstResponder()
            // the engine built on the way to the front may have failed to start then: once more, now in front
            if let self, self.engine == nil, self.synth != nil { self.restartSound("no sound after coming back") }
        }
        center.addObserver(forName: UIApplication.willTerminateNotification, object: nil, queue: .main) { [weak self] _ in
            if let shell = self?.shell { toy_pause(shell) }
        }
        center.addObserver(forName: UIAccessibility.reduceMotionStatusDidChangeNotification, object: nil, queue: .main) { [weak self] _ in
            if let shell = self?.shell { toy_set_reduce_motion(shell, UIAccessibility.isReduceMotionEnabled) }
        }
        // the toy's buttons (Terra's lights) come in the chrome only while VoiceOver runs: they move every frame
        tell(["reader": ["on": UIAccessibility.isVoiceOverRunning]])
        center.addObserver(forName: UIAccessibility.voiceOverStatusDidChangeNotification, object: nil, queue: .main) { [weak self] _ in
            self?.tell(["reader": ["on": UIAccessibility.isVoiceOverRunning]])
        }
        // the phone's heat (0 as usual to 3 critical, the kit's `In::Heat`): each visit keeps its hottest
        tell(["heat": ["level": ProcessInfo.processInfo.thermalState.rawValue]])
        center.addObserver(forName: ProcessInfo.thermalStateDidChangeNotification, object: nil, queue: .main) { [weak self] _ in
            self?.tell(["heat": ["level": ProcessInfo.processInfo.thermalState.rawValue]])
        }
        startLink()
        startMotion()
        becomeFirstResponder()
    }

    /// The display link that asks for a frame at the screen's rate, unless there is one.
    func startLink() {
        guard link == nil else { return }
        let l = CADisplayLink(target: self, selector: #selector(tick(_:)))
        l.preferredFrameRateRange = ToyView.frameRate(calm: chrome?.calm ?? false)
        l.add(to: .main, forMode: .common)
        link = l
    }

    /// The frames asked for: the screen's fastest, or at most 60 while the toy is calm (toy-kit's `Toy::calm`:
    /// the bare Earth's slow turn reads the same at 60 on a ProMotion screen, at half the GPU's work).
    static func frameRate(calm: Bool) -> CAFrameRateRange {
        calm ? CAFrameRateRange(minimum: 30, maximum: 60, preferred: 60)
            : CAFrameRateRange(minimum: 30, maximum: 120, preferred: 120)
    }

    /// The device's own acceleration (gravity out, in g) to the library at 60 Hz, on the main queue as
    /// every other call is; a few hard jolts there are a shake.
    /// With them, what the phone feels (toy-kit's `Sensors`): which way is down, and, where the compass
    /// is, the magnetic field through it (calibrated, in µT) and the heading, for the toys that tilt or
    /// follow north (The Delta, Magnet Marsh). None of it asks permission. Only while the toy asks for a
    /// sense (the chrome's `senses`), and the compass only while it asks for the field or the heading.
    func startMotion() {
        guard let want = chrome?.senses, want.any, motion.isDeviceMotionAvailable else {
            motion.stopDeviceMotionUpdates()
            return
        }
        if motion.isDeviceMotionActive {
            if want.compass == motionCompass { return }
            motion.stopDeviceMotionUpdates()
        }
        motionCompass = want.compass
        motion.deviceMotionUpdateInterval = 1.0 / 60.0
        let frames = CMMotionManager.availableAttitudeReferenceFrames()
        let handler: CMDeviceMotionHandler = { [weak self] m, _ in
            guard let m, let shell = self?.shell else { return }
            let a = m.userAcceleration
            toy_motion(shell, a.x, a.y, a.z, m.timestamp)
            // the device's axes turned to the screen's when the interface is turned (landscape)
            let turn: Double
            switch self?.window?.windowScene?.interfaceOrientation {
            case .landscapeRight: turn = 90
            case .landscapeLeft: turn = -90
            case .portraitUpsideDown: turn = 180
            default: turn = 0
            }
            let (c, s) = (cos(turn * .pi / 180), sin(turn * .pi / 180))
            let g = m.gravity
            let b = m.magneticField
            let known = b.accuracy != .uncalibrated && (b.field.x != 0 || b.field.y != 0 || b.field.z != 0)
            let nan = Double.nan
            // the heading can hold while the field's calibration comes and goes
            let h = m.heading >= 0 ? (m.heading + turn + 360).truncatingRemainder(dividingBy: 360) : nan
            toy_sense(shell, g.x * c - g.y * s, g.x * s + g.y * c, g.z,
                      known ? b.field.x * c - b.field.y * s : nan,
                      known ? b.field.x * s + b.field.y * c : nan,
                      known ? b.field.z : nan, h)
        }
        if want.compass && frames.contains(.xMagneticNorthZVertical) {
            motion.startDeviceMotionUpdates(using: .xMagneticNorthZVertical, to: .main, withHandler: handler)
        } else {
            motion.startDeviceMotionUpdates(to: .main, withHandler: handler)
        }
    }

    /// Words over the black when the library could not start (its log says why: Files › Terra › toy-log.txt).
    func showStartFailed() {
        guard viewWithTag(404) == nil else { return }
        let words = UILabel()
        words.tag = 404
        let name = Bundle.main.object(forInfoDictionaryKey: "CFBundleDisplayName") as? String ?? "The app"
        words.text = "\(name) couldn't start on this device's graphics."
        words.font = UIFont.preferredFont(forTextStyle: .headline)
        words.adjustsFontForContentSizeCategory = true
        words.textColor = .white
        words.textAlignment = .center
        words.numberOfLines = 0
        words.frame = bounds.insetBy(dx: 32, dy: 32)
        words.autoresizingMask = [.flexibleWidth, .flexibleHeight]
        addSubview(words)
    }

    /// The scratch the library fills on the audio thread (Sound.swift), allocated once, here.
    static let scratchFrames = 4096
    let scratch = UnsafeMutablePointer<Float>.allocate(capacity: ToyView.scratchFrames * 2)

    override func layoutSubviews() {
        super.layoutSubviews()
        guard let metal = layer as? CAMetalLayer, let shell else { return }
        let w = UInt32(max(bounds.width * metal.contentsScale, 1)), h = UInt32(max(bounds.height * metal.contentsScale, 1))
        if metal.drawableSize != CGSize(width: CGFloat(w), height: CGFloat(h)) {
            metal.drawableSize = CGSize(width: CGFloat(w), height: CGFloat(h))
            toy_resize(shell, w, h, Double(metal.contentsScale))
        }
        layoutTitle()
        layoutControls()
        layoutHalls()
        layoutCaption()
    }

    @objc func tick(_ link: CADisplayLink) {
        guard let shell else { return }
        toy_frame(shell, link.targetTimestamp)
        takeEvents()
        if let o = openAt.first, CACurrentMediaTime() >= o.1 {
            openAt.removeFirst()
            switch o.0 {
            case "rules", "switches": tell("rules")
            case "origins": tell("origins")
            case "back": goBack()
            default: tell(["demo": ["t": CACurrentMediaTime()]])
            }
        }
        if let c = readChrome() { apply(c) }
    }

    /// The chrome, changed: each part shown as it now is.
    func apply(_ c: Chrome) {
        let senses = chrome?.senses
        let calm = chrome?.calm
        // (a toy opened, its way back now a button: VoiceOver starts over on it, by its name)
        if c.backShown && chrome?.backShown != true, let name = c.about?.name {
            UIAccessibility.post(notification: .screenChanged, argument: name)
        }
        chrome = c
        showTitle(c.title)
        showCaption(c.caption)
        showControls(c)
        showReaction(c.reaction)
        showTogether(c.together)
        showHalls(c.halls)
        layoutTitle() // (its room is what the corner buttons leave)
        showSheet(c.sheet, about: c.about)
        showLabel(c.label)
        if senses != c.senses { startMotion() }
        if calm != c.calm { link?.preferredFrameRateRange = ToyView.frameRate(calm: c.calm) }
    }

    /// The largest text the toy's own words take (Accessibility Medium: the kit gives them room up to 1.7 times).
    static let largestWords = UIContentSizeCategory.accessibilityMedium

    /// The reader's text size against the default, as the toy's words will be set (capped as they are), so the
    /// kit gives them room (Terra's card grows).
    func tellTextSize() {
        let category = min(traitCollection.preferredContentSizeCategory, ToyView.largestWords)
        let traits = UITraitCollection(preferredContentSizeCategory: category)
        let scale = UIFontMetrics(forTextStyle: .subheadline).scaledValue(for: 15, compatibleWith: traits) / 15
        tell(["text": ["scale": Double(scale)]])
        labelNow = nil
        // (a size that leaves the kit's scale as it was sends no new chrome: the words are set again here)
        showLabel(chrome?.label)
    }

    /// The toy's own words (its box in points, alpha and ink; a heading, a quieter line, plain lines), or none.
    func showLabel(_ l: Chrome.Label?) {
        guard l != labelNow else { return }
        let sameWords = l?.lines == labelNow?.lines
        labelNow = l
        guard let l, l.at.count == 4 else {
            label.alpha = 0
            label.isAccessibilityElement = false
            return
        }
        if !sameWords {
            let ink = l.dark ? UIColor(white: 0.11, alpha: 1) : UIColor.white
            // (capped as tellTextSize told the kit, so the words fit the room it gave them)
            let traits = UITraitCollection(preferredContentSizeCategory: min(traitCollection.preferredContentSizeCategory, ToyView.largestWords))
            let fonts = [UIFont.preferredFont(forTextStyle: .title3, compatibleWith: traits).withWeight(.semibold),
                         UIFont.preferredFont(forTextStyle: .subheadline, compatibleWith: traits),
                         UIFont.preferredFont(forTextStyle: .subheadline, compatibleWith: traits)]
            let alphas: [CGFloat] = [1, 0.6, 0.85]
            let s = NSMutableAttributedString()
            for (i, line) in l.lines.enumerated() {
                let j = min(i, 2)
                let p = NSMutableParagraphStyle()
                p.paragraphSpacingBefore = i == 1 ? 2 : 0
                s.append(NSAttributedString(string: (i > 0 ? "\n" : "") + line,
                                            attributes: [.font: fonts[j], .foregroundColor: ink.withAlphaComponent(alphas[j]), .paragraphStyle: p]))
            }
            label.attributedText = s
            label.accessibilityLabel = l.lines.joined(separator: ". ")
        }
        let readable = l.alpha > 0.5
        // (VoiceOver goes to the card's words as soon as they can be read)
        if readable && !label.isAccessibilityElement { UIAccessibility.post(notification: .layoutChanged, argument: label) }
        label.isAccessibilityElement = readable
        label.frame = CGRect(x: l.at[0], y: l.at[1], width: l.at[2], height: l.at[3])
        label.sizeToFit()
        label.frame.size.width = l.at[2]
        label.alpha = l.alpha
    }

    /// VoiceOver's two-finger scrub: the way back, or the demo stopped (the sheet answers its own).
    override func accessibilityPerformEscape() -> Bool {
        guard chrome?.back != nil || captionText != nil else { return false }
        goBack()
        return true
    }

    func showTitle(_ text: String?) {
        guard text != titleText else { return }
        titleText = text
        title.text = text
        title.accessibilityLabel = text
        layoutTitle()
        UIView.animate(withDuration: 0.6) { self.title.alpha = text == nil ? 0 : 1 }
    }

    /// The quiet title line (a toy's, or a tagline on the Earth): centred, as far from each side as the wider side's
    /// corner buttons reach and 16 points more (back or info 60 points in, the reaction 112), at most 420 wide. A line
    /// too long shrinks a little (to 0.8); longer still, it wraps to a second line at its own size, never cut short.
    func layoutTitle() {
        let c = chrome
        let left = safeAreaInsets.left + (c?.back != nil && c?.backShown == true ? 60 : 0)
        let right = safeAreaInsets.right + (c?.together != nil ? 164 : c?.reaction != nil ? 112 : c.map { $0.mark.what != "none" } == true ? 60 : 0)
        let w = max(min(bounds.width - 2 * (max(left, right) + 16), 420), 0)
        let need = ((title.text ?? "") as NSString).size(withAttributes: [.font: title.font as Any]).width
        let two = need * title.minimumScaleFactor > w
        title.numberOfLines = two ? 2 : 1
        title.adjustsFontSizeToFitWidth = !two
        let line = ceil(title.font.lineHeight)
        title.frame = CGRect(x: (bounds.width - w) / 2, y: safeAreaInsets.top + 14, width: w, height: (two ? 2 * line : line) + 4)
    }

    /// Where the chosen file is kept: the app's own storage, not Documents (the Files app shows that).
    var keptDir: URL {
        FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0].appendingPathComponent("opened", isDirectory: true)
    }

    func keptFile() -> URL? {
        (try? FileManager.default.contentsOfDirectory(at: keptDir, includingPropertiesForKeys: nil))?.first
    }

    /// The Files picker, for a sound file of the reader's own.
    func pickFile() {
        guard !picking, let vc = window?.rootViewController else { return }
        picking = true
        let picker = UIDocumentPickerViewController(forOpeningContentTypes: [.audio, .movie], asCopy: true)
        picker.delegate = self
        picker.allowsMultipleSelection = false
        vc.present(picker, animated: true)
    }

    func documentPickerWasCancelled(_ controller: UIDocumentPickerViewController) { picking = false }

    func documentPicker(_ controller: UIDocumentPickerViewController, didPickDocumentsAt urls: [URL]) {
        picking = false
        guard let url = urls.first else { return }
        let fm = FileManager.default
        try? fm.removeItem(at: keptDir)
        try? fm.createDirectory(at: keptDir, withIntermediateDirectories: true)
        let kept = keptDir.appendingPathComponent(url.lastPathComponent)
        do { try fm.copyItem(at: url, to: kept) } catch { toyLog("could not keep \(url.lastPathComponent): \(error)"); return }
        open(kept)
    }

    /// Decodes a sound file (any format AVAudioFile reads) off the main thread, then hands it to the toy.
    func open(_ url: URL) {
        DispatchQueue.global(qos: .userInitiated).async { [weak self] in
            guard let file = try? AVAudioFile(forReading: url) else {
                DispatchQueue.main.async { self?.toyLog("could not read \(url.lastPathComponent)") }
                return
            }
            let format = file.processingFormat
            guard let buf = AVAudioPCMBuffer(pcmFormat: format, frameCapacity: AVAudioFrameCount(file.length)),
                  (try? file.read(into: buf)) != nil, let ch = buf.floatChannelData else {
                DispatchQueue.main.async { self?.toyLog("could not decode \(url.lastPathComponent)") }
                return
            }
            let name = url.deletingPathExtension().lastPathComponent
            DispatchQueue.main.async {
                guard let shell = self?.shell else { return }
                let right: UnsafePointer<Float>? = format.channelCount > 1 ? UnsafePointer(ch[1]) : nil
                name.withCString { toy_opened_audio(shell, $0, ch[0], right, UInt64(buf.frameLength), format.sampleRate) }
                _ = buf
            }
        }
    }

    func toyLog(_ line: String) {
        NSLog("toy: \(line)")
        let log = FileManager.default.urls(for: .documentDirectory, in: .userDomainMask)[0].appendingPathComponent("toy-log.txt")
        if let h = try? FileHandle(forWritingTo: log) {
            h.seekToEndOfFile()
            h.write(Data("\(Int(Date().timeIntervalSince1970)) \(line)\n".utf8))
            try? h.close()
        }
    }

    func showCaption(_ text: String?) {
        guard text != captionText else { return }
        captionText = text
        if let text {
            layoutCaption()
            fadeCaption(true, 0.25)
            UIAccessibility.post(notification: .announcement, argument: text)
        } else {
            fadeCaption(false, 0.35)
        }
    }

    /// The caption laid out for the screen as it is now (again when it turns): as wide as the line needs (as
    /// many lines as the reader's text size takes), centred where the line always was; a line too long for one breaks after its first
    /// sentence, not wherever the width runs out.
    func layoutCaption() {
        guard let text = captionText else { return }
        let pad = UIEdgeInsets(top: 8, left: 14, bottom: 8, right: 14), most = min(bounds.width - 48, 560)
        caption.text = text
        if caption.sizeThatFits(CGSize(width: CGFloat.greatestFiniteMagnitude, height: 100)).width > most - pad.left - pad.right,
           let r = text.range(of: ". ") {
            caption.text = text.replacingCharacters(in: r, with: ".\n")
        }
        let fit = caption.sizeThatFits(CGSize(width: most - pad.left - pad.right, height: .greatestFiniteMagnitude))
        let w = min(ceil(fit.width), most - pad.left - pad.right), h = ceil(fit.height)
        let mid = bounds.height - safeAreaInsets.bottom - 74
        captionGlass.frame = CGRect(x: (bounds.width - w) / 2 - pad.left, y: mid - h / 2 - pad.top,
                                    width: w + pad.left + pad.right, height: h + pad.top + pad.bottom)
        caption.frame = CGRect(x: pad.left, y: pad.top, width: w, height: h)
    }

    /// The caption's glass in or out: Liquid Glass (iOS 26) materialises by animating its effect, never its
    /// alpha, which would draw the glass wrongly; the blur before it fades.
    func fadeCaption(_ on: Bool, _ seconds: Double) {
        if #available(iOS 26.0, *) {
            captionGlass.alpha = 1
            UIView.animate(withDuration: seconds) {
                self.captionGlass.effect = on ? UIGlassEffect(style: .regular) : nil
                self.caption.alpha = on ? 1 : 0
            }
        } else {
            UIView.animate(withDuration: seconds) { self.captionGlass.alpha = on ? 1 : 0 }
        }
    }

    /// For VoiceOver: the sheet while it shows (its text, switches and buttons), the title, the toy's label and
    /// buttons, and the mark ("About this toy": it opens the sheet).
    override var accessibilityElements: [Any]? {
        get {
            var out: [Any] = []
            guard shell != nil, let chrome else { return viewWithTag(404).map { [$0] } ?? [] }
            if !backButton.isHidden { out.append(backButton) }
            if titleText != nil { title.isAccessibilityElement = true; out.append(title) }
            if label.isAccessibilityElement { out.append(label) }
            if captionText != nil { caption.isAccessibilityElement = true; out.append(caption) }
            for (i, b) in chrome.buttons.enumerated() where b.at.count == 2 {
                let e = buttonElements[b.label] ?? ButtonElement(accessibilityContainer: self)
                buttonElements[b.label] = e
                e.accessibilityLabel = b.label
                e.index = i
                e.accessibilityFrameInContainerSpace = CGRect(x: b.at[0] - 22, y: b.at[1] - 22, width: 44, height: 44)
                out.append(e)
            }
            if !togetherButton.isHidden { out.append(togetherButton) }
            if !hallsHost.isHidden { out.append(hallsSwitch) }
            if !reactButton.isHidden { out.append(reactButton) }
            if !infoButton.isHidden { out.append(infoButton) }
            return out
        }
        set {}
    }

    override var canBecomeFirstResponder: Bool { true }
    override func motionEnded(_ motion: UIEvent.EventSubtype, with event: UIEvent?) {
        if motion == .motionShake, let shell { toy_shaken(shell, event?.timestamp ?? CACurrentMediaTime()) }
    }

    func send(_ touches: Set<UITouch>, _ phase: UInt32) {
        guard let shell else { return }
        for t in touches {
            let key = ObjectIdentifier(t)
            let id: UInt64
            if let known = touchIds[key] { id = known } else { id = nextTouchId; nextTouchId += 1; touchIds[key] = id }
            let p = t.location(in: self)
            toy_pointer(shell, id, phase, Double(p.x), Double(p.y), t.timestamp)
            if phase >= 2 { touchIds.removeValue(forKey: key) }
        }
    }
    override func touchesBegan(_ touches: Set<UITouch>, with event: UIEvent?) { send(touches, 0) }
    override func touchesMoved(_ touches: Set<UITouch>, with event: UIEvent?) { send(touches, 1) }
    override func touchesEnded(_ touches: Set<UITouch>, with event: UIEvent?) {
        send(touches, 2)
        // (the sheet's switches and the file picker can take the first responder: the system's shake needs it)
        if !isFirstResponder { becomeFirstResponder() }
    }
    override func touchesCancelled(_ touches: Set<UITouch>, with event: UIEvent?) { send(touches, 3) }
}

/// One of the toy's own buttons (toy_buttons), pressed by its index in this frame's list.
final class ButtonElement: UIAccessibilityElement {
    var index = 0
    override init(accessibilityContainer container: Any) {
        super.init(accessibilityContainer: container)
        accessibilityTraits = .button
    }
    override func accessibilityActivate() -> Bool {
        guard let view = accessibilityContainer as? ToyView else { return false }
        view.tell(["press": ["i": index, "t": CACurrentMediaTime()] as [String: Any]])
        UIAccessibility.post(notification: .layoutChanged, argument: nil)
        return true
    }
}

final class ToyController: UIViewController {
    override func loadView() { view = ToyView(frame: UIScreen.main.bounds) }
    override var prefersStatusBarHidden: Bool { true }
    override var prefersHomeIndicatorAutoHidden: Bool { true }
    override var preferredScreenEdgesDeferringSystemGestures: UIRectEdge { .all }
    // the view asks for the first responder as it reaches the window, before the window is key, which
    // UIKit can refuse: ask again once it shows (the system's shake goes to the first responder)
    override func viewDidAppear(_ animated: Bool) {
        super.viewDidAppear(animated)
        view.becomeFirstResponder()
    }
}

// The scene lifecycle (an app built against the iOS 27 SDK must adopt it, or UIKit stops it at launch):
// one scene (Info.plist's UIApplicationSceneManifest), its window made by SceneDelegate.
@main
final class AppDelegate: UIResponder, UIApplicationDelegate {
    func application(_ application: UIApplication, configurationForConnecting connectingSceneSession: UISceneSession,
                     options: UIScene.ConnectionOptions) -> UISceneConfiguration {
        let config = UISceneConfiguration(name: nil, sessionRole: connectingSceneSession.role)
        config.delegateClass = SceneDelegate.self
        return config
    }
}

final class SceneDelegate: UIResponder, UIWindowSceneDelegate {
    var window: UIWindow?
    func scene(_ scene: UIScene, willConnectTo session: UISceneSession, options connectionOptions: UIScene.ConnectionOptions) {
        guard let scene = scene as? UIWindowScene else { return }
        let w = UIWindow(windowScene: scene)
        w.rootViewController = ToyController()
        w.makeKeyAndVisible()
        window = w
    }
}

extension UIFont {
    /// The same text style at another weight (title 3, semibold: a postcard's heading).
    func withWeight(_ weight: UIFont.Weight) -> UIFont {
        let d = fontDescriptor.addingAttributes([.traits: [UIFontDescriptor.TraitKey.weight: weight]])
        return UIFont(descriptor: d, size: 0)
    }
}
