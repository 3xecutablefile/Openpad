import SwiftUI
import OpenPadCore

@main
struct OpenPadApp: App {
    @NSApplicationDelegateAdaptor(AppDelegate.self) private var appDelegate

    var body: some Scene {
        MenuBarExtra("OpenPad", systemImage: "rectangle.and.hand.point.up.left") {
            MenuBarView()
                .environmentObject(appDelegate.model)
        }
        .menuBarExtraStyle(.window)

        Settings {
            SettingsRootView()
                .environmentObject(appDelegate.model)
                .frame(minWidth: 760, minHeight: 520)
        }
    }
}
