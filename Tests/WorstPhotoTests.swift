import SwiftUI
import WidgetKit
import XCTest

@MainActor
final class WorstPhotoTests: XCTestCase {
    override func tearDown() async throws { SharedStore.deleteEverything() }

    private let three = [Contender(id: "a", title: "A", takenAt: .now, score: -0.9),
                         Contender(id: "b", title: "B", takenAt: .now, score: -0.4),
                         Contender(id: "c", title: "C", takenAt: .now, score: 0.1)]

    func testNotThatOneHangsTheNextWorst() async throws {
        Gallery.hang(three, images: ["a": Data([1]), "b": Data([2]), "c": Data([3])])
        XCTAssertEqual(WorstPhotoProvider.current().content, .hung(three[0], photo: Data([1])))
        _ = try await NotThatOne(photo: "a").perform()
        XCTAssertEqual(WorstPhotoProvider.current().content, .hung(three[1], photo: Data([2])))
        XCTAssertNil(Gallery.image("a"))
        for id in ["b", "c"] { Gallery.pardon(id) }
        XCTAssertEqual(WorstPhotoProvider.current().content, .bareWall)
    }

    func testAPictureTakenDownLeavesNoCopy() {
        Gallery.hang(three, images: ["a": Data([1]), "b": Data([2]), "c": Data([3])])
        Gallery.hang([three[1]], images: [:])
        XCTAssertNil(Gallery.image("a"))
        XCTAssertEqual(Gallery.image("b"), Data([2]))
    }

    func testADeletedPhotoIsPassedOver() {
        XCTAssertEqual(Gallery.worst(of: three, pardoned: ["b"], gone: ["a"]), three[2])
    }

    func testAPhotosWorthOfDataFits() {
        let photo = Data(repeating: 7, count: 600_000)
        XCTAssertEqual(SharedStore.write("big", photo), errSecSuccess)
        XCTAssertEqual(SharedStore.read("big"), photo)
    }

    func testWords() {
        XCTAssertEqual(PhotoTitle.make([("structure", 0.9), ("ceiling_fan", 0.6), ("lamp", 0.4)]), "Untitled (Ceiling Fan)")
        XCTAssertEqual(PhotoTitle.make([("lamp", 0.1)]), "Untitled")
        XCTAssertEqual(Contender(id: "", title: "", takenAt: .now, score: -0.001).scoreText, "0.00")
    }

    /// Draws each size and state at its size, for a person to look at.
    func testDrawsEachWidget() throws {
        let out = ProcessInfo.processInfo.environment["OUT"]
        let photos = ProcessInfo.processInfo.environment["PHOTOS"]
        func photo(_ name: String) -> Data? { photos.flatMap { try? Data(contentsOf: URL(fileURLWithPath: "\($0)/\(name).jpg")) } }
        let ceiling = Contender(id: "x", title: "Untitled (Ceiling Fan)", takenAt: .now, score: -0.38)
        let contents: [(String, WorstPhotoEntry.Content)] = [
            ("sample", .hung(.sample, photo: nil)), ("wide", .hung(ceiling, photo: photo("lamp"))),
            ("not-opened", .notOpened), ("bare", .bareWall)]
        let sizes: [(String, WidgetFamily, CGSize)] = [
            ("small", .systemSmall, CGSize(width: 170, height: 170)), ("medium", .systemMedium, CGSize(width: 364, height: 170)),
            ("large", .systemLarge, CGSize(width: 364, height: 382))]
        for (size, family, frame) in sizes {
            for (name, content) in contents {
                for flat in [false, true] {
                    let view = WorstPhotoLayout(family: family, flat: flat, entry: WorstPhotoEntry(date: .now, content: content))
                        .frame(width: frame.width, height: frame.height)
                        .background { if flat { Color(white: 0.2) } else { Wall() } }
                        .environment(\.colorScheme, flat ? .dark : .light)
                    let renderer = ImageRenderer(content: view)
                    renderer.scale = 3
                    let png = try XCTUnwrap(renderer.uiImage?.pngData())
                    if let out { try png.write(to: URL(fileURLWithPath: "\(out)/worst-\(size)-\(name)\(flat ? "-tinted" : "").png")) }
                }
            }
        }
    }
}
