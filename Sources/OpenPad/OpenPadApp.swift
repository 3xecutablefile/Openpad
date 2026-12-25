import SwiftUI
import OpenPadCore

@main
struct OpenPadApp: App {
    @NSApplicationDelegateAdaptor(AppDelegate.self) private var appDelegate

    var body: some Scene {
        Window("OpenPad", id: "main") {
            MainWindowView()
                .environmentObject(appDelegate.model)
                .frame(minWidth: 860, minHeight: 560)
        }
        .defaultSize(width: 960, height: 640)
        .windowResizability(.contentMinSize)
        .commands {
            CommandGroup(replacing: .newItem) {}
            CommandMenu("OpenPad") {
                Button("Open OpenPad…") {
                    WindowCoordinator.shared.showMainWindow()
                }
                .keyboardShortcut("0", modifiers: [.command])
            }
        }

        MenuBarExtra("OpenPad", systemImage: "rectangle.and.hand.point.up.left") {
            MenuBarView()
                .environmentObject(appDelegate.model)
        }
        .menuBarExtraStyle(.window)

        Settings {
            MainWindowView()
                .environmentObject(appDelegate.model)
                .frame(minWidth: 860, minHeight: 560)
        }
    }
}
