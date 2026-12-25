import AppKit
import SwiftUI
import OpenPadCore

final class HUDController {
    private var panel: NSPanel?
    private var hosting: NSHostingView<HUDRootView>?
    private var model = HUDViewModel()

    func update(_ state: HUDState, position: HUDPosition, opacity: Double = 1, scale: Double = 1) {
        if !state.isVisible || state.mode == .off {
            panel?.orderOut(nil)
            return
        }
        ensurePanel()
        model.state = state
        panel?.alphaValue = CGFloat(min(max(opacity, 0.2), 1))
        positionPanel(position, scale: scale)
        panel?.orderFrontRegardless()
    }

    private func ensurePanel() {
        if panel != nil { return }
        let panel = NSPanel(
            contentRect: NSRect(x: 0, y: 0, width: 280, height: 160),
            styleMask: [.nonactivatingPanel, .borderless, .fullSizeContentView],
            backing: .buffered,
            defer: false
        )
        panel.isFloatingPanel = true
        panel.level = .statusBar
        panel.collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary, .stationary, .ignoresCycle]
        panel.isOpaque = false
        panel.backgroundColor = .clear
        panel.hasShadow = true
        panel.ignoresMouseEvents = true
        panel.hidesOnDeactivate = false
        panel.becomesKeyOnlyIfNeeded = true
        let hosting = NSHostingView(rootView: HUDRootView(model: model))
        hosting.frame = panel.contentView?.bounds ?? .zero
        hosting.autoresizingMask = [.width, .height]
        panel.contentView = hosting
        self.panel = panel
        self.hosting = hosting
    }

    private func positionPanel(_ position: HUDPosition, scale: Double = 1) {
        guard let panel else { return }
        let clamped = min(max(scale, 0.7), 1.6)
        let base: NSSize = model.state.mode == .fullPad ? NSSize(width: 380, height: 268) : NSSize(width: 300, height: 196)
        let size = NSSize(width: base.width * clamped, height: base.height * clamped)
        panel.setContentSize(size)
        switch position {
        case .bottomCenter:
            if let screen = NSScreen.main {
                let frame = screen.visibleFrame
                let origin = NSPoint(
                    x: frame.midX - size.width / 2,
                    y: frame.minY + 36
                )
                panel.setFrameOrigin(origin)
            }
        case .nearCursor:
            let mouse = NSEvent.mouseLocation
            panel.setFrameOrigin(NSPoint(x: mouse.x + 18, y: mouse.y - size.height - 18))
        }
    }
}

final class HUDViewModel: ObservableObject {
    @Published var state = HUDState.hidden
}

struct HUDRootView: View {
    @ObservedObject var model: HUDViewModel

    var body: some View {
        ZStack {
            Group {
                if model.state.mode == .fullPad {
                    FullPadHUD(state: model.state)
                } else {
                    MinimalHUD(state: model.state)
                }
            }
            .padding(14)
            .background(.ultraThinMaterial, in: RoundedRectangle(cornerRadius: 16, style: .continuous))

            if model.state.confirmationFlash {
                RoundedRectangle(cornerRadius: 16, style: .continuous)
                    .fill(Color.accentColor.opacity(0.28))
                    .overlay(
                        RoundedRectangle(cornerRadius: 16, style: .continuous)
                            .strokeBorder(Color.accentColor.opacity(0.9), lineWidth: 2)
                    )
                    .allowsHitTesting(false)
            }
        }
    }
}

private struct MinimalHUD: View {
    let state: HUDState

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            HoveredActionBanner(state: state)
            PadCanvas(state: state)
                .frame(height: 92)
            if let level = state.sliderLevel {
                ProgressView(value: level)
            }
            if !state.stroke.isEmpty {
                StrokePreview(points: state.stroke)
                    .frame(height: 36)
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}

private struct FullPadHUD: View {
    let state: HUDState

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            HoveredActionBanner(state: state)
            PadCanvas(state: state)
                .frame(height: 176)
            if let level = state.sliderLevel {
                ProgressView(value: level)
            }
        }
    }
}

private struct HoveredActionBanner: View {
    let state: HUDState

    var body: some View {
        HStack(alignment: .center, spacing: 10) {
            if let symbol = state.hoveredSymbol, !symbol.isEmpty {
                Image(systemName: symbol)
                    .font(.title2)
                    .frame(width: 28)
            }
            VStack(alignment: .leading, spacing: 2) {
                Text(primaryTitle)
                    .font(.headline)
                    .lineLimit(1)
                Text(secondaryTitle)
                    .font(.caption)
                    .foregroundStyle(.secondary)
                    .lineLimit(1)
            }
            Spacer(minLength: 0)
        }
    }

    private var primaryTitle: String {
        if let button = state.hoveredButton, !button.isEmpty { return button }
        if !state.title.isEmpty { return state.title }
        return state.layout?.name ?? "OpenPad"
    }

    private var secondaryTitle: String {
        if let action = state.hoveredAction, !action.isEmpty { return action }
        if !state.subtitle.isEmpty { return state.subtitle }
        return state.activeZone == .none ? "Touch a zone" : state.activeZone.displayName
    }
}

struct StrokePreview: View {
    let points: [PadPoint]

    var body: some View {
        GeometryReader { proxy in
            Path { path in
                guard let first = points.first else { return }
                path.move(to: convert(first, in: proxy.size))
                for point in points.dropFirst() {
                    path.addLine(to: convert(point, in: proxy.size))
                }
            }
            .stroke(Color.accentColor, style: StrokeStyle(lineWidth: 2, lineCap: .round, lineJoin: .round))
        }
    }

    private func convert(_ point: PadPoint, in size: CGSize) -> CGPoint {
        CGPoint(x: point.x * size.width, y: (1 - point.y) * size.height)
    }
}

private struct PadCanvas: View {
    let state: HUDState

    var body: some View {
        GeometryReader { proxy in
            let layout = state.layout
            let metrics = layout?.metrics ?? ZoneMetrics()
            ZStack {
                RoundedRectangle(cornerRadius: 12).fill(Color.black.opacity(0.18))
                zoneRect(x: 0, y: 0, w: metrics.edgeWidth, h: 1, active: state.activeZone == .leftEdge, in: proxy.size)
                zoneRect(x: 1 - metrics.edgeWidth, y: 0, w: metrics.edgeWidth, h: 1, active: state.activeZone == .rightEdge, in: proxy.size)
                topButtons(layout: layout, metrics: metrics, in: proxy.size)
                if layout?.zones.bottomEdge == true {
                    zoneRect(x: 0, y: 0, w: 1, h: metrics.bottomHeight, active: state.activeZone == .bottomEdge, in: proxy.size)
                }
                if state.activeZone == .middleDraw {
                    zoneRect(
                        x: metrics.edgeWidth,
                        y: layout?.zones.bottomEdge == true ? metrics.bottomHeight : 0,
                        w: 1 - metrics.edgeWidth * 2,
                        h: 1 - metrics.topHeight - (layout?.zones.bottomEdge == true ? metrics.bottomHeight : 0),
                        active: true,
                        in: proxy.size
                    )
                }
                if !state.stroke.isEmpty {
                    StrokePreview(points: state.stroke)
                }
                if let finger = state.finger {
                    FingerDot()
                        .position(
                            x: finger.x * proxy.size.width,
                            y: (1 - finger.y) * proxy.size.height
                        )
                }
            }
        }
    }

    @ViewBuilder
    private func topButtons(layout: PadLayout?, metrics: ZoneMetrics, in size: CGSize) -> some View {
        let buttons = layout?.buttons ?? []
        let widths = ButtonRow.normalizedWidths(for: buttons)
        let height = CGFloat(metrics.topHeight) * size.height
        let y = height / 2
        ZStack {
            zoneRect(x: 0, y: 1 - metrics.topHeight, w: 1, h: metrics.topHeight, active: state.activeZone == .topButtons, in: size)
            HStack(spacing: 0) {
                ForEach(Array(buttons.enumerated()), id: \.element.id) { index, button in
                    let hovered = state.hoveredButtonIndex == index
                    VStack(spacing: 2) {
                        if let symbol = button.symbolName, !symbol.isEmpty {
                            Image(systemName: symbol)
                                .font(.caption)
                        }
                        Text(button.label)
                            .font(.caption2.weight(.semibold))
                            .lineLimit(1)
                    }
                    .frame(width: CGFloat(widths.indices.contains(index) ? widths[index] : 0) * size.width, height: height)
                    .background(hovered ? Color.accentColor.opacity(0.42) : Color.clear)
                    .opacity(button.isEnabled ? 1 : 0.4)
                }
            }
            .frame(width: size.width, height: height)
            .position(x: size.width / 2, y: y)
        }
    }

    private func zoneRect(x: Double, y: Double, w: Double, h: Double, active: Bool, in size: CGSize) -> some View {
        let fill = active ? Color.accentColor.opacity(0.32) : Color.white.opacity(0.06)
        let width = CGFloat(w) * size.width
        let height = CGFloat(h) * size.height
        let centerX = CGFloat(x + w / 2) * size.width
        let centerY = CGFloat(1 - (y + h / 2)) * size.height
        return Rectangle()
            .fill(fill)
            .overlay(
                Rectangle()
                    .strokeBorder(active ? Color.accentColor.opacity(0.9) : Color.clear, lineWidth: 1.5)
            )
            .frame(width: width, height: height)
            .position(x: centerX, y: centerY)
    }
}

private struct FingerDot: View {
    var body: some View {
        ZStack {
            Circle()
                .fill(Color.accentColor.opacity(0.28))
                .frame(width: 26, height: 26)
                .blur(radius: 1.2)
            Circle()
                .fill(Color.white)
                .frame(width: 12, height: 12)
                .overlay(Circle().strokeBorder(Color.accentColor, lineWidth: 2))
                .shadow(color: Color.accentColor.opacity(0.9), radius: 6)
        }
    }
}
