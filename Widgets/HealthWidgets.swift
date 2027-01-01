import SwiftUI
import WidgetKit

@main
struct HealthWidgets: WidgetBundle {
    var body: some Widget {
        TodayWidget()
        WorstPhotoWidget()
    }
}
