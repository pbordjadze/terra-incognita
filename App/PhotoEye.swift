import ImageIO
import Photos
import UIKit
import Vision

/// One photo at a time: loading it, and what Vision makes of it. All on the iPhone.
enum PhotoEye {
    /// A copy about this many pixels on its long side, the right way up. A photo kept in iCloud is fetched.
    static func image(_ asset: PHAsset, side: CGFloat) async -> UIImage? {
        let options = PHImageRequestOptions()
        options.deliveryMode = .highQualityFormat  // so that the handler is called once
        options.resizeMode = .fast
        options.isNetworkAccessAllowed = true
        return await withCheckedContinuation { done in
            PHImageManager.default().requestImage(for: asset, targetSize: CGSize(width: side, height: side),
                                                  contentMode: .aspectFit, options: options) { image, _ in
                done.resume(returning: image)
            }
        }
    }

    static func upright(_ image: UIImage) -> CGImage? {
        if image.imageOrientation == .up, let plain = image.cgImage { return plain }
        let format = UIGraphicsImageRendererFormat()
        format.scale = 1
        return UIGraphicsImageRenderer(size: image.size, format: format).image { _ in
            image.draw(in: CGRect(origin: .zero, size: image.size))
        }.cgImage
    }

    /// Whether a camera took it: saved memes and pictures from the web say nothing of an exposure.
    /// Nil when the original can't be read just now (in iCloud, with no connection).
    static func tookWithCamera(_ asset: PHAsset) async -> Bool? {
        let options = PHImageRequestOptions()
        options.version = .original
        options.deliveryMode = .highQualityFormat
        options.isNetworkAccessAllowed = true
        let data: Data? = await withCheckedContinuation { done in
            PHImageManager.default().requestImageDataAndOrientation(for: asset, options: options) { data, _, _, _ in
                done.resume(returning: data)
            }
        }
        guard let data, let source = CGImageSourceCreateWithData(data as CFData, nil) else { return nil }
        let facts = CGImageSourceCopyPropertiesAtIndex(source, 0, nil) as? [CFString: Any]
        let exif = facts?[kCGImagePropertyExifDictionary] as? [CFString: Any]
        let tiff = facts?[kCGImagePropertyTIFFDictionary] as? [CFString: Any]
        return exif?[kCGImagePropertyExifExposureTime] != nil || tiff?[kCGImagePropertyTIFFMake] != nil
    }

    /// Vision's score, and whether it's a receipt, a document and the like.
    static func score(_ image: CGImage) async throws -> (score: Float, utility: Bool) {
        #if targetEnvironment(simulator)
        // The simulator can't run this request. Darker is worse here, which is enough to test the rest.
        return (brightness(image) * 2 - 1, false)
        #else
        let seen = try await CalculateImageAestheticsScoresRequest().perform(on: image)
        return (seen.overallScore, seen.isUtility)
        #endif
    }

    static func title(_ image: CGImage) async -> String {
        let labels = (try? await ClassifyImageRequest().perform(on: image)) ?? []
        return PhotoTitle.make(labels.map { ($0.identifier, $0.confidence) })
    }

    #if targetEnvironment(simulator)
    private static func brightness(_ image: CGImage) -> Float {
        var pixel: UInt8 = 0
        let context = CGContext(data: &pixel, width: 1, height: 1, bitsPerComponent: 8, bytesPerRow: 1,
                                space: CGColorSpaceCreateDeviceGray(), bitmapInfo: CGImageAlphaInfo.none.rawValue)
        context?.interpolationQuality = .medium
        context?.draw(image, in: CGRect(x: 0, y: 0, width: 1, height: 1))
        return Float(pixel) / 255
    }
    #endif
}
