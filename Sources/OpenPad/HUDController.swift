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
        hosting?.rootView = HUDRootView(model: model)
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
        let base: NSSize = model.state.mode == .fullPad ? NSSize(width: 360, height: 240) : NSSize(width: 260, height: 120)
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
        Group {
            if model.state.mode == .fullPad {
                FullPadHUD(state: model.state)
            } else {
                MinimalHUD(state: model.state)
            }
        }
        .padding(14)
        .background(.ultraThinMaterial, in: RoundedRectangle(cornerRadius: 16, style: .continuous))
    }
}

private struct MinimalHUD: View {
    let state: HUDState

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            Text(state.title.isEmpty ? "OpenPad" : state.title)
                .font(.headline)
            if !state.subtitle.isEmpty {
                Text(state.subtitle)
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }
            if let level = state.sliderLevel {
                ProgressView(value: level)
            }
            if let button = state.hoveredButton {
                Text(button)
                    .font(.title3.weight(.semibold))
            }
            if !state.stroke.isEmpty {
                StrokePreview(points: state.stroke)
                    .frame(height: 54)
                if let matched = state.matchedShape {
                    Text(matched).font(.caption.weight(.semibold))
                }
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}

private struct FullPadHUD: View {
    let state: HUDState

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            Text(state.layout?.name ?? "OpenPad")
                .font(.headline)
            PadCanvas(state: state)
                .frame(height: 170)
            Text(state.title)
                .font(.caption)
                .foregroundStyle(.secondary)
        }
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
                zoneRect(x: 0, y: 1 - metrics.topHeight, w: 1, h: metrics.topHeight, active: state.activeZone == .topButtons, in: proxy.size)
                if layout?.zones.bottomEdge == true {
                    zoneRect(x: 0, y: 0, w: 1, h: metrics.bottomHeight, active: state.activeZone == .bottomEdge, in: proxy.size)
                }
                if !state.stroke.isEmpty {
                    StrokePreview(points: state.stroke)
                }
                if let finger = state.finger {
                    Circle()
                        .fill(Color.accentColor)
                        .frame(width: 12, height: 12)
                        .position(
                            x: finger.x * proxy.size.width,
                            y: (1 - finger.y) * proxy.size.height
                        )
                }
            }
        }
    }

    private func zoneRect(x: Double, y: Double, w: Double, h: Double, active: Bool, in size: CGSize) -> some View {
        let fill = active ? Color.accentColor.opacity(0.28) : Color.white.opacity(0.06)
        let width = CGFloat(w) * size.width
        let height = CGFloat(h) * size.height
        let centerX = CGFloat(x + w / 2) * size.width
        let centerY = CGFloat(1 - (y + h / 2)) * size.height
        return Rectangle()
            .fill(fill)
            .frame(width: width, height: height)
            .position(x: centerX, y: centerY)
    }
}
