import SwiftUI
import OpenPadCore

struct TrackpadDiagramView: View {
    let layout: PadLayout
    @Binding var selectedZone: PadZone
    var liveHUD: HUDState? = nil
    var metricsOverride: ZoneMetrics? = nil

    var body: some View {
        GeometryReader { proxy in
            let metrics = metricsOverride ?? layout.metrics
            ZStack {
                RoundedRectangle(cornerRadius: 18, style: .continuous)
                    .fill(Color(nsColor: .windowBackgroundColor))
                    .overlay(
                        RoundedRectangle(cornerRadius: 18, style: .continuous)
                            .strokeBorder(Color.secondary.opacity(0.25), lineWidth: 1)
                    )

                zoneButton(.topButtons, enabled: layout.zones.topButtons) {
                    topButtons(in: proxy.size, metrics: metrics)
                }
                zoneButton(.leftEdge, enabled: layout.zones.leftEdge) {
                    edgeLabel("Left", subtitle: layout.leftSlider.binding.displayName)
                }
                .frame(width: proxy.size.width * metrics.edgeWidth)
                .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .leading)
                .padding(.vertical, proxy.size.height * metrics.topHeight)

                zoneButton(.rightEdge, enabled: layout.zones.rightEdge) {
                    edgeLabel("Right", subtitle: layout.rightSlider.binding.displayName)
                }
                .frame(width: proxy.size.width * metrics.edgeWidth)
                .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .trailing)
                .padding(.vertical, proxy.size.height * metrics.topHeight)

                if layout.zones.bottomEdge {
                    zoneButton(.bottomEdge, enabled: true) {
                        Text("Bottom · \(layout.bottomSlider.binding.displayName)")
                            .font(.caption.weight(.semibold))
                    }
                    .frame(height: proxy.size.height * metrics.bottomHeight)
                    .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .bottom)
                }

                zoneButton(.middleDraw, enabled: layout.zones.middleDraw) {
                    VStack(spacing: 4) {
                        Text("Draw Pad")
                            .font(.headline)
                        Text("\(layout.shapes.count) shapes")
                            .font(.caption)
                            .foregroundStyle(.secondary)
                    }
                }
                .padding(.horizontal, proxy.size.width * metrics.edgeWidth + 8)
                .padding(.top, proxy.size.height * metrics.topHeight + 8)
                .padding(.bottom, (layout.zones.bottomEdge ? proxy.size.height * metrics.bottomHeight : 12) + 8)

                if let liveHUD, liveHUD.activeZone != .none {
                    RoundedRectangle(cornerRadius: 18, style: .continuous)
                        .strokeBorder(Color.accentColor.opacity(0.55), lineWidth: 2)
                }
                if let finger = liveHUD?.finger {
                    ZStack {
                        Circle()
                            .fill(Color.accentColor.opacity(0.28))
                            .frame(width: 24, height: 24)
                        Circle()
                            .fill(Color.white)
                            .frame(width: 11, height: 11)
                            .overlay(Circle().strokeBorder(Color.accentColor, lineWidth: 2))
                    }
                    .position(
                        x: finger.x * proxy.size.width,
                        y: (1 - finger.y) * proxy.size.height
                    )
                }
            }
        }
    }

    private func topButtons(in size: CGSize, metrics: ZoneMetrics) -> some View {
        let slots = ButtonRow.visualSlots(for: layout.buttons)
        let barHeight = size.height * metrics.topHeight
        return ZStack {
            ForEach(Array(layout.buttons.enumerated()), id: \.element.id) { index, button in
                let slot = slots.indices.contains(index) ? slots[index] : (start: 0.0, width: 0.0)
                VStack(spacing: 2) {
                    if let symbol = button.symbolName, !symbol.isEmpty {
                        Image(systemName: symbol)
                    }
                    Text(button.label)
                        .font(.caption2.weight(.semibold))
                        .lineLimit(1)
                }
                .frame(width: max(CGFloat(slot.width) * size.width - 8, 0), height: max(barHeight - 12, 0))
                .opacity(button.isEnabled ? 1 : 0.4)
                .position(
                    x: CGFloat(slot.start + slot.width / 2) * size.width,
                    y: barHeight / 2
                )
            }
        }
        .frame(height: barHeight)
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
    }

    private func edgeLabel(_ title: String, subtitle: String) -> some View {
        VStack(spacing: 4) {
            Text(title).font(.caption.weight(.semibold))
            Text(subtitle)
                .font(.caption2)
                .foregroundStyle(.secondary)
                .multilineTextAlignment(.center)
        }
        .padding(4)
    }

    private func zoneButton<Content: View>(_ zone: PadZone, enabled: Bool, @ViewBuilder content: () -> Content) -> some View {
        Button {
            selectedZone = zone
        } label: {
            content()
                .frame(maxWidth: .infinity, maxHeight: .infinity)
                .background(selectedZone == zone ? Color.accentColor.opacity(0.18) : Color.secondary.opacity(enabled ? 0.08 : 0.03))
                .overlay(
                    RoundedRectangle(cornerRadius: 8)
                        .strokeBorder(selectedZone == zone ? Color.accentColor : Color.clear, lineWidth: 2)
                )
                .opacity(enabled ? 1 : 0.45)
        }
        .buttonStyle(.plain)
        .disabled(!enabled && zone != selectedZone)
    }
}
