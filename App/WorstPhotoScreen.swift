import Photos
import SwiftUI

struct WorstPhotoScreen: View {
    @Environment(\.scenePhase) private var phase
    @State private var judge = Judge.shared
    @State private var access = PHPhotoLibrary.authorizationStatus(for: .readWrite)
    @State private var open: Contender?

    var body: some View {
        NavigationStack {
            ScrollView {
                VStack(spacing: 28) {
                    switch access {
                    case .authorized, .limited: exhibition
                    case .notDetermined: ask
                    default: refused
                    }
                }
                .frame(maxWidth: .infinity)
                .padding(20)
            }
            .background { Wall().ignoresSafeArea() }
            .navigationTitle("Worst Photo")
            .toolbarColorScheme(.dark, for: .navigationBar)
        }
        .environment(\.colorScheme, .dark)
        .tint(.white)
        .sheet(item: $open) { HallPicture(contender: $0) }
        .task(id: phase) {
            guard phase == .active else { return }
            access = PHPhotoLibrary.authorizationStatus(for: .readWrite)
            await judge.run()
        }
    }

    private var ask: some View {
        VStack(spacing: 20) {
            Framed(photo: nil, rail: 20).frame(height: 300)
            Text("Widget Pack scores your photos and frames the worst one each month. It all happens on this iPhone, and nothing leaves it.")
                .multilineTextAlignment(.center)
            Button("Allow Photos") {
                Task {
                    access = await PHPhotoLibrary.requestAuthorization(for: .readWrite)
                    await judge.run()
                }
            }
            .buttonStyle(.borderedProminent).foregroundStyle(.black)
            .controlSize(.large)
        }
    }

    private var refused: some View {
        VStack(spacing: 20) {
            Text("Widget Pack can't see your photos. Turn on Photos for it in Settings.").multilineTextAlignment(.center)
            if let settings = URL(string: UIApplication.openSettingsURLString) {
                Link("Open Settings", destination: settings).buttonStyle(.borderedProminent).foregroundStyle(.black)
            }
        }
        .padding(.top, 60)
    }

    @ViewBuilder private var exhibition: some View {
        if let worst = judge.worst {
            VStack(spacing: 16) {
                Framed(photo: judge.worstPhoto, rail: 22).frame(maxHeight: 420)
                Plaque(contender: worst, size: 16)
                Button("Not That One") { Task { await judge.pardon(worst) } }.buttonStyle(.bordered)
            }
        } else if !judge.busy {
            Text(judge.problem ?? "No bad photos yet. Give it time.")
                .multilineTextAlignment(.center).foregroundStyle(.secondary).padding(.vertical, 60)
        }
        if let progress = judge.progress {
            ProgressView(value: Double(progress.done), total: Double(max(progress.of, 1))) {
                Text("Judging \(progress.month): \(progress.done) of \(progress.of)").font(.footnote).monospacedDigit()
            }
        }
        if access == .limited {
            Text("Only the photos you shared with Widget Pack are in the running. Allow all of them in Settings for a fair fight.")
                .font(.footnote).foregroundStyle(.secondary).multilineTextAlignment(.center)
        }
        if !judge.hall.isEmpty {
            VStack(alignment: .leading, spacing: 20) {
                Text("Hall of Shame").font(.system(.title2, design: .serif, weight: .semibold))
                LazyVGrid(columns: [GridItem(.flexible(), spacing: 20), GridItem(.flexible())], spacing: 28) {
                    ForEach(judge.hall) { winner in
                        Button { open = winner } label: {
                            VStack(spacing: 10) {
                                Framed(photo: judge.hallPhoto(winner), rail: 11).frame(height: 170)
                                Plaque(contender: winner, size: 11)
                            }
                        }
                        .buttonStyle(.plain)
                    }
                }
            }
        }
        if judge.pardons > 0 {
            Button("Let \(judge.pardons) Back In") { Task { await judge.letEveryoneBackIn() } }.font(.footnote)
        }
    }
}

/// One month's winner, large, to share or take down.
private struct HallPicture: View {
    @Environment(\.dismiss) private var dismiss
    var contender: Contender
    var body: some View {
        let photo = Judge.shared.hallPhoto(contender)
        VStack(spacing: 20) {
            Spacer(minLength: 0)
            Framed(photo: photo, rail: 22)
            Plaque(contender: contender, size: 16)
            Spacer(minLength: 0)
            HStack {
                Button("Not That One") {
                    dismiss()
                    Task { await Judge.shared.pardon(contender) }
                }
                .buttonStyle(.bordered)
                Spacer()
                if let picture = framed(photo) {
                    ShareLink(item: picture, preview: SharePreview(contender.title, image: picture)).buttonStyle(.bordered)
                }
            }
        }
        .padding(24)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .background { Wall().ignoresSafeArea() }
        .environment(\.colorScheme, .dark)
        .tint(.white)
        .presentationDragIndicator(.visible)
    }

    private func framed(_ photo: Data?) -> Image? {
        let renderer = ImageRenderer(content: VStack(spacing: 20) {
            Framed(photo: photo, rail: 22)
            Plaque(contender: contender, size: 16)
        }.padding(28).frame(width: 400, height: 500).background { Wall() })
        renderer.scale = 3
        return renderer.uiImage.map(Image.init(uiImage:))
    }
}
