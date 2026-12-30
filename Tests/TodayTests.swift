import SwiftUI
import WidgetKit
import XCTest

@MainActor
final class TodayTests: XCTestCase {
    /// Draws each size and state at its size, for a person to look at.
    func testDrawsEachWidget() throws {
        let contents: [(String, TodayEntry.Content)] = [
            ("day", .day(.sample)), ("midnight", .day(.empty(at: .now))),
            ("needs-access", .needsAccess), ("unreadable", .unreadable)]
        let sizes: [(String, WidgetFamily, CGSize)] = [
            ("small", .systemSmall, CGSize(width: 170, height: 170)),
            ("medium", .systemMedium, CGSize(width: 364, height: 170))]
        for (size, family, frame) in sizes {
            for (name, content) in contents {
                for scheme in [ColorScheme.light, .dark] {
                    let view = TodayLayout(family: family, entry: TodayEntry(date: .now, content: content))
                        .padding(16)
                        .frame(width: frame.width, height: frame.height)
                        .background(scheme == .dark ? Color.black : .white)
                        .environment(\.colorScheme, scheme)
                    let renderer = ImageRenderer(content: view)
                    renderer.scale = 3
                    let png = try XCTUnwrap(renderer.uiImage?.pngData())
                    if let out = ProcessInfo.processInfo.environment["OUT"] {
                        try png.write(to: URL(fileURLWithPath: "\(out)/\(size)-\(name)-\(scheme == .dark ? "dark" : "light").png"))
                    }
                }
            }
        }
    }

    func testMidnightCountIsZeroNotADash() {
        XCTAssertEqual(HealthDay.empty(at: .now).stepsText, "0")
    }
}
