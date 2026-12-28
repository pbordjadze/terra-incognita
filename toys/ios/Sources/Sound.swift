// The toy's sound on the iPhone: an AVAudioEngine whose source node asks the library for samples (the ambient
// category: the silent switch silences it, and other apps' audio plays on; a toy that plays music takes the
// playback category). The library fills interleaved stereo into a scratch buffer allocated by the view, never
// on the audio thread; it is then copied into whatever layout the engine hands over (two deinterleaved
// buffers on a device, or one interleaved), in chunks no larger than the scratch.
//
// The engine stops by itself when the system takes the audio (a call, Siri, an alarm), when the route changes
// under it (AirPods connected or gone, a speaker, CarPlay: AVAudioEngineConfigurationChange) and when the media
// services restart. Each time it is built again, at the new route's rate, once the app is in front: without
// that the toy went silent until the app was left and opened again.
import UIKit
import AVFoundation

extension ToyView {
    func startSound() {
        // (once: the observers below are added each time this runs, and each would rebuild the engine again)
        guard synth == nil, let shell, let s = toy_synth(shell) else { return }
        synth = s
        let session = AVAudioSession.sharedInstance()
        setCategory()
        try? session.setActive(true)
        buildEngine()
        let center = NotificationCenter.default
        center.addObserver(forName: AVAudioSession.interruptionNotification, object: session, queue: .main) { [weak self] note in
            let raw = note.userInfo?[AVAudioSessionInterruptionTypeKey] as? UInt
            guard raw.flatMap(AVAudioSession.InterruptionType.init) == .ended else { return }
            self?.restartSound("the interruption ended")
        }
        center.addObserver(forName: .AVAudioEngineConfigurationChange, object: nil, queue: .main) { [weak self] note in
            guard let self, let engine = note.object as? AVAudioEngine, engine === self.engine else { return }
            self.restartSound("the audio route changed")
        }
        center.addObserver(forName: AVAudioSession.mediaServicesWereResetNotification, object: session, queue: .main) { [weak self] _ in
            // (a reset puts the session back in its default category: ours is set again)
            self?.setCategory()
            self?.restartSound("the media services restarted")
        }
    }

    /// Ambient (the silent switch silences it, other apps' audio plays on), or playback for a toy's music.
    func setCategory() {
        let session = AVAudioSession.sharedInstance()
        if chrome?.music == true {
            try? session.setCategory(.playback, mode: .default, options: [])
        } else {
            try? session.setCategory(.ambient, mode: .default, options: [.mixWithOthers])
        }
    }

    /// The engine built again from nothing (the old one stopped and dropped), while the app is in front; in the
    /// background nothing is built, and coming back to the front builds it (main.swift's foreground observer,
    /// `coming` true: the app is still in the background while it is told it will come to the front).
    func restartSound(_ why: String, coming: Bool = false) {
        guard synth != nil else { return }
        engine?.stop()
        engine = nil
        guard coming || UIApplication.shared.applicationState != .background else { return }
        if !coming { toyLog("sound: \(why), started again") }
        try? AVAudioSession.sharedInstance().setActive(true)
        buildEngine()
    }

    /// A new engine at the output's rate now, its source node pulling from the library.
    func buildEngine() {
        guard let s = synth else { return }
        let engine = AVAudioEngine()
        let hw = engine.outputNode.outputFormat(forBus: 0).sampleRate
        let rate = hw > 0 ? hw : 48000
        guard let format = AVAudioFormat(standardFormatWithSampleRate: rate, channels: 2) else { return }
        let ptr = OpaquePointer(UnsafeMutableRawPointer(s))
        let scratch = self.scratch
        let cap = ToyView.scratchFrames
        let node = AVAudioSourceNode(format: format) { silence, _, frames, list -> OSStatus in
            let buffers = UnsafeMutableAudioBufferListPointer(list)
            let total = Int(frames)
            var done = 0
            while done < total {
                let n = min(cap, total - done)
                toy_audio(ptr, scratch, UInt32(n), 2, rate)
                if buffers.count >= 2 {
                    // deinterleaved: one buffer a channel
                    for c in 0..<2 {
                        guard let d = buffers[c].mData?.assumingMemoryBound(to: Float.self) else { continue }
                        let room = Int(buffers[c].mDataByteSize) / MemoryLayout<Float>.size
                        for i in 0..<n where done + i < room { d[done + i] = scratch[2 * i + c] }
                    }
                } else if buffers.count == 1, let d = buffers[0].mData?.assumingMemoryBound(to: Float.self) {
                    let ch = max(Int(buffers[0].mNumberChannels), 1)
                    let room = Int(buffers[0].mDataByteSize) / MemoryLayout<Float>.size
                    for i in 0..<n {
                        for c in 0..<ch where (done + i) * ch + c < room { d[(done + i) * ch + c] = scratch[2 * i + min(c, 1)] }
                    }
                }
                done += n
            }
            silence.pointee = false
            return noErr
        }
        engine.attach(node)
        engine.connect(node, to: engine.mainMixerNode, format: format)
        do { try engine.start(); self.engine = engine } catch { toyLog("no sound: \(error)") }
    }
}
