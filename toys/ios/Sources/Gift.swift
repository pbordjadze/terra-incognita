// A gift the toy made for a friend (toy-kit's gift.rs): the whole gift rides in a link to Terra on the web, which
// every phone and computer can open, shown in the system's share sheet. Nothing is sent anywhere by the app.

import UIKit

extension ToyView {
    /// The share sheet with the gift's link and the toy's few words, from the middle of the screen on an iPad.
    func share(_ url: String, words: String) {
        guard let link = URL(string: url), let vc = window?.rootViewController, vc.presentedViewController == nil else { return }
        let sheet = UIActivityViewController(activityItems: [words, link], applicationActivities: nil)
        if let pop = sheet.popoverPresentationController {
            pop.sourceView = self
            pop.sourceRect = CGRect(x: bounds.midX, y: bounds.midY, width: 1, height: 1)
            pop.permittedArrowDirections = []
        }
        vc.present(sheet, animated: true)
    }
}
