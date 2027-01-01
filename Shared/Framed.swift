import SwiftUI
import WidgetKit

/// The gallery's wall: deep green, lit from above.
struct Wall: View {
    var body: some View {
        ZStack {
            Color(red: 0.09, green: 0.20, blue: 0.17)
            RadialGradient(colors: [Color(red: 1, green: 0.93, blue: 0.75).opacity(0.30), .clear],
                           center: .init(x: 0.5, y: -0.1), startRadius: 0, endRadius: 320)
        }
    }
}

/// A photo in a gold frame. `flat` is for a tinted Home Screen, where color and shading are lost.
struct Framed: View {
    var photo: Data?
    var rail: CGFloat
    var flat = false

    private var image: UIImage? { photo.flatMap(UIImage.init(data:)) }

    var body: some View {
        let image = image
        let shape = image.map { $0.size.width / max($0.size.height, 1) } ?? 0.8
        Color.clear
            .aspectRatio(min(max(shape, 0.56), 1.8), contentMode: .fit)
            .overlay {
                if let image {
                    Image(uiImage: image).resizable().widgetAccentedRenderingMode(.fullColor).scaledToFill()
                } else {
                    Thumb()
                }
            }
            .clipped()
            .privacySensitive()
            .overlay { if !flat { Rectangle().strokeBorder(.black.opacity(0.35), lineWidth: 1) } }
            .padding(flat ? 5 : rail)
            .background {
                if flat { Rectangle().strokeBorder(.primary, lineWidth: 2) } else { Rails(width: rail) }
            }
            .shadow(color: .black.opacity(flat ? 0 : 0.5), radius: rail * 0.45, y: rail * 0.4)
    }
}

/// Four mitred lengths of gold molding, lit from the top left.
private struct Rails: View {
    var width: CGFloat

    private static let gold = Gradient(stops: [
        .init(color: Color(red: 0.42, green: 0.28, blue: 0.09), location: 0),
        .init(color: Color(red: 0.98, green: 0.86, blue: 0.52), location: 0.16),
        .init(color: Color(red: 0.80, green: 0.60, blue: 0.24), location: 0.42),
        .init(color: Color(red: 0.47, green: 0.32, blue: 0.10), location: 0.62),
        .init(color: Color(red: 0.93, green: 0.76, blue: 0.40), location: 0.74),
        .init(color: Color(red: 1.00, green: 0.91, blue: 0.62), location: 0.90),
        .init(color: Color(red: 0.36, green: 0.24, blue: 0.08), location: 1)])

    var body: some View {
        Canvas { context, size in
            let (w, h, d) = (size.width, size.height, width)
            // Each side: its corners, where its outer and inner edges are, and how much shade it is in.
            let sides: [([CGPoint], CGPoint, CGPoint, Double)] = [
                ([.zero, .init(x: w, y: 0), .init(x: w - d, y: d), .init(x: d, y: d)],
                 .zero, .init(x: 0, y: d), 0),
                ([.zero, .init(x: d, y: d), .init(x: d, y: h - d), .init(x: 0, y: h)],
                 .zero, .init(x: d, y: 0), 0.10),
                ([.init(x: w, y: 0), .init(x: w, y: h), .init(x: w - d, y: h - d), .init(x: w - d, y: d)],
                 .init(x: w, y: 0), .init(x: w - d, y: 0), 0.24),
                ([.init(x: 0, y: h), .init(x: d, y: h - d), .init(x: w - d, y: h - d), .init(x: w, y: h)],
                 .init(x: 0, y: h), .init(x: 0, y: h - d), 0.32)]
            for (corners, outer, inner, shade) in sides {
                var path = Path()
                path.addLines(corners)
                path.closeSubpath()
                context.fill(path, with: .linearGradient(Self.gold, startPoint: outer, endPoint: inner))
                context.fill(path, with: .color(.black.opacity(shade)))
                context.stroke(path, with: .color(.black.opacity(0.18)), lineWidth: 0.5)
            }
        }
        .accessibilityHidden(true)
    }
}

/// The brass plate under a picture.
struct Plaque: View {
    var contender: Contender
    var size: CGFloat = 11
    var flat = false

    var body: some View {
        VStack(spacing: 0) {
            Text(contender.title).font(.system(size: size, weight: .semibold, design: .serif)).italic()
            Text("\(contender.monthText) · \(contender.scoreText)")
                .font(.system(size: size - 1.5, design: .serif)).monospacedDigit()
        }
        .lineLimit(1)
        .minimumScaleFactor(0.7)
        .foregroundStyle(flat ? AnyShapeStyle(.primary) : AnyShapeStyle(Color(red: 0.20, green: 0.13, blue: 0.04)))
        .padding(.horizontal, size * 0.8)
        .padding(.vertical, size * 0.3)
        .background {
            if !flat {
                RoundedRectangle(cornerRadius: 2)
                    .fill(LinearGradient(colors: [Color(red: 0.95, green: 0.83, blue: 0.52), Color(red: 0.78, green: 0.60, blue: 0.27)],
                                         startPoint: .top, endPoint: .bottom))
                    .shadow(color: .black.opacity(0.4), radius: 1.5, y: 1)
            }
        }
        .accessibilityElement(children: .ignore)
        .accessibilityLabel("\(contender.title), \(contender.monthText), score \(contender.scoreText)")
    }
}

/// The stand-in for the widget gallery: a living room, mostly thumb.
struct Thumb: View {
    var body: some View {
        GeometryReader { space in
            let (w, h) = (space.size.width, space.size.height)
            ZStack {
                LinearGradient(colors: [Color(red: 0.72, green: 0.66, blue: 0.56), Color(red: 0.36, green: 0.28, blue: 0.22)],
                               startPoint: .top, endPoint: .bottom)
                Rectangle().fill(Color(red: 0.93, green: 0.95, blue: 0.90))
                    .frame(width: w * 0.30, height: h * 0.34).rotationEffect(.degrees(13)).position(x: w * 0.26, y: h * 0.26)
                Ellipse().fill(Color(red: 0.30, green: 0.36, blue: 0.46))
                    .frame(width: w * 0.9, height: h * 0.3).rotationEffect(.degrees(13)).position(x: w * 0.3, y: h * 0.86)
                Capsule()
                    .fill(RadialGradient(colors: [Color(red: 0.98, green: 0.66, blue: 0.54), Color(red: 0.74, green: 0.33, blue: 0.26)],
                                         center: .init(x: 0.4, y: 0.25), startRadius: 0, endRadius: w * 0.7))
                    .frame(width: w * 0.62, height: h * 1.1).rotationEffect(.degrees(-28)).position(x: w * 0.88, y: h * 0.72)
            }
            .blur(radius: w * 0.035)
            .frame(width: w, height: h)
        }
        .clipped()
    }
}
