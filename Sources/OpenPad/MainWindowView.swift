import SwiftUI
import OpenPadCore

struct MainWindowView: View {
    @EnvironmentObject private var model: AppModel

    var body: some View {
        NavigationSplitView {
            List(MainSidebarItem.allCases, selection: sidebarSelection) { item in
                Label(item.title, systemImage: item.symbol)
                    .tag(item)
            }
            .navigationSplitViewColumnWidth(min: 200, ideal: 220, max: 260)
            .listStyle(.sidebar)
        } detail: {
            detail
                .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
        }
        .navigationTitle("OpenPad")
        .background(OpenWindowBridge())
        .onAppear {
            WindowCoordinator.shared.mainWindowDidAppear()
        }
    }

    private var sidebarSelection: Binding<MainSidebarItem?> {
        Binding(
            get: { model.selectedSidebar ?? .overview },
            set: { model.selectedSidebar = $0 ?? .overview }
        )
    }

    @ViewBuilder
    private var detail: some View {
        switch model.selectedSidebar ?? .overview {
        case .overview:
            OverviewView()
        case .zones:
            ZonesEditorView()
        case .presets:
            PresetsView()
        case .shapes:
            ShapesSettingsView()
                .padding(8)
        case .layouts:
            LayoutsSettingsView()
                .padding(8)
        case .appearance:
            AppearanceSettingsView()
        case .backup:
            BackupDiagnosticsView()
        }
    }
}
