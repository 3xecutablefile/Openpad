import Foundation

public struct PadEngineOutput: Sendable {
    public var suppressPointer: Bool
    public var hapticTick: Bool
    public var actions: [PadAction]
    public var hud: HUDState

    public init(
        suppressPointer: Bool = false,
        hapticTick: Bool = false,
        actions: [PadAction] = [],
        hud: HUDState = .hidden
    ) {
        self.suppressPointer = suppressPointer
        self.hapticTick = hapticTick
        self.actions = actions
        self.hud = hud
    }
}

/// Hardware-independent state machine: modifier gating, zone routing,
/// slider quantization, button hover, and stroke recognition.
public final class PadEngine: @unchecked Sendable {
    public private(set) var settings: AppSettings
    public private(set) var triggerHeld = false
    public private(set) var frontmostBundleIdentifier: String?
    public private(set) var lastOutput = PadEngineOutput()

    private var slider = SliderEngine()
    private var activeZone: PadZone = .none
    private var stroke: [PadPoint] = []
    private var hoveredButtonIndex: Int?
    private var capturedFingerID: Int?
    private var lastHUD = HUDState.hidden

    public init(settings: AppSettings = PresetCatalog.factorySettings()) {
        self.settings = settings
    }

    public var currentLayout: PadLayout {
        settings.layout(forBundleIdentifier: frontmostBundleIdentifier)
    }

    public func updateSettings(_ settings: AppSettings) {
        self.settings = settings
        resetGesture()
    }

    public func setPaused(_ paused: Bool) {
        settings.paused = paused
        if paused {
            resetGesture()
        }
    }

    public func setFrontmostBundleIdentifier(_ identifier: String?) {
        frontmostBundleIdentifier = identifier
    }

    public func setTriggerHeld(_ held: Bool) -> PadEngineOutput {
        triggerHeld = held
        if !held {
            let output = finishGestureIfNeeded()
            lastOutput = output
            return output
        }
        let output = PadEngineOutput(hud: hudForIdle())
        lastOutput = output
        return output
    }

    public func handleFrame(_ frame: TrackpadFrame) -> PadEngineOutput {
        if settings.paused || !triggerHeld {
            resetGesture()
            let output = PadEngineOutput()
            lastOutput = output
            return output
        }

        let touching = frame.touching.filter { $0.size >= 0.08 }
        if touching.count >= 2 {
            resetGesture()
            let output = PadEngineOutput(suppressPointer: false, hud: hudForIdle(subtitle: "Multi-finger gesture"))
            lastOutput = output
            return output
        }

        guard let finger = touching.first else {
            let output = finishGestureIfNeeded()
            lastOutput = output
            return output
        }

        if capturedFingerID == nil {
            capturedFingerID = finger.id
            return beginGesture(with: finger)
        }

        if capturedFingerID != finger.id {
            resetGesture()
            capturedFingerID = finger.id
            return beginGesture(with: finger)
        }

        return continueGesture(with: finger)
    }

    private func beginGesture(with finger: TrackpadTouch) -> PadEngineOutput {
        let layout = currentLayout
        let zone = ZoneHitTester.zone(at: finger.point, metrics: layout.metrics, enabled: layout.zones)
        activeZone = zone
        stroke = [finger.point]
        hoveredButtonIndex = nil

        switch zone {
        case .leftEdge, .rightEdge, .bottomEdge:
            guard let slot = layout.slider(for: zone), slot.binding != .none else {
                activeZone = .none
                return passthroughOutput(finger: finger.point)
            }
            slider = SliderEngine(configuration: slot.configuration)
            let axis = sliderAxis(for: zone, point: finger.point)
            slider.begin(at: axis)
            return sliderOutput(zone: zone, slot: slot, update: SliderUpdate(steps: 0, level: axis, didTick: false), finger: finger.point)
        case .topButtons:
            hoveredButtonIndex = ButtonRow.buttonIndex(atX: finger.x, buttons: layout.buttons)
            return buttonOutput(layout: layout, finger: finger.point, fire: false)
        case .middleDraw:
            return drawOutput(layout: layout, finger: finger.point, matched: nil)
        case .none:
            return passthroughOutput(finger: finger.point)
        }
    }

    private func continueGesture(with finger: TrackpadTouch) -> PadEngineOutput {
        let layout = currentLayout
        switch activeZone {
        case .leftEdge, .rightEdge, .bottomEdge:
            guard let slot = layout.slider(for: activeZone) else {
                return passthroughOutput(finger: finger.point)
            }
            let axis = sliderAxis(for: activeZone, point: finger.point)
            let update = slider.update(position: axis)
            var actions: [PadAction] = []
            if update.steps != 0 {
                let direction = update.steps > 0 ? 1 : -1
                for _ in 0..<abs(update.steps) {
                    let action = slot.binding.action(for: direction)
                    if action != .none {
                        actions.append(action)
                    }
                }
            }
            var output = sliderOutput(zone: activeZone, slot: slot, update: update, finger: finger.point)
            output.actions = actions
            return output
        case .topButtons:
            hoveredButtonIndex = ButtonRow.buttonIndex(atX: finger.x, buttons: layout.buttons)
            if finger.y < 1 - layout.metrics.topHeight - 0.04 {
                hoveredButtonIndex = nil
            }
            return buttonOutput(layout: layout, finger: finger.point, fire: false)
        case .middleDraw:
            if stroke.last?.distance(to: finger.point) ?? 1 > 0.004 {
                stroke.append(finger.point)
            }
            return drawOutput(layout: layout, finger: finger.point, matched: nil)
        case .none:
            return passthroughOutput(finger: finger.point)
        }
    }

    private func finishGestureIfNeeded() -> PadEngineOutput {
        defer { resetGesture() }
        let layout = currentLayout
        switch activeZone {
        case .topButtons:
            if let index = hoveredButtonIndex, layout.buttons.indices.contains(index) {
                let button = layout.buttons[index]
                var hud = hudForIdle()
                hud.title = button.label
                hud.subtitle = button.isEnabled ? button.action.displayName : "Disabled"
                hud.hoveredButton = button.label
                let actions: [PadAction] = button.isEnabled ? [button.action] : []
                return PadEngineOutput(suppressPointer: false, hapticTick: button.isEnabled && settings.hapticsEnabled, actions: actions, hud: hud)
            }
            return PadEngineOutput(hud: hudForIdle())
        case .middleDraw:
            let shapes = layout.shapes.isEmpty ? settings.globalShapes : layout.shapes
            if let match = ShapeLibrary.match(stroke: stroke, shapes: shapes, threshold: settings.recognitionThreshold) {
                var hud = hudForIdle()
                hud.title = match.shape.name
                hud.subtitle = match.shape.action.displayName
                hud.stroke = stroke
                hud.matchedShape = match.shape.name
                return PadEngineOutput(
                    suppressPointer: false,
                    hapticTick: settings.hapticsEnabled,
                    actions: [match.shape.action],
                    hud: hud
                )
            }
            var hud = hudForIdle()
            hud.stroke = stroke
            hud.subtitle = stroke.count > 4 ? "No match" : ""
            return PadEngineOutput(hud: hud)
        default:
            return PadEngineOutput(hud: triggerHeld && !settings.paused ? hudForIdle() : .hidden)
        }
    }

    private func sliderAxis(for zone: PadZone, point: PadPoint) -> Double {
        switch zone {
        case .bottomEdge:
            return point.x
        default:
            return point.y
        }
    }

    private func sliderOutput(zone: PadZone, slot: SliderSlot, update: SliderUpdate, finger: PadPoint) -> PadEngineOutput {
        var hud = HUDState(
            isVisible: settings.hudMode != .off,
            mode: settings.hudMode,
            title: slot.binding.displayName,
            subtitle: currentLayout.name,
            sliderLevel: slot.binding.isContinuousLevel ? update.level : nil,
            finger: finger,
            activeZone: zone,
            layout: currentLayout
        )
        if settings.hudMode == .off { hud.isVisible = false }
        return PadEngineOutput(
            suppressPointer: true,
            hapticTick: update.didTick && settings.hapticsEnabled,
            hud: hud
        )
    }

    private func buttonOutput(layout: PadLayout, finger: PadPoint, fire: Bool) -> PadEngineOutput {
        let label: String
        if let index = hoveredButtonIndex, layout.buttons.indices.contains(index) {
            label = layout.buttons[index].label
        } else {
            label = "Buttons"
        }
        var hud = HUDState(
            isVisible: settings.hudMode != .off,
            mode: settings.hudMode,
            title: label,
            subtitle: layout.name,
            hoveredButton: hoveredButtonIndex.flatMap { layout.buttons.indices.contains($0) ? layout.buttons[$0].label : nil },
            finger: finger,
            activeZone: .topButtons,
            layout: layout
        )
        if settings.hudMode == .off { hud.isVisible = false }
        let action: [PadAction]
        if fire, let index = hoveredButtonIndex, layout.buttons.indices.contains(index) {
            action = [layout.buttons[index].action]
        } else {
            action = []
        }
        return PadEngineOutput(suppressPointer: true, hapticTick: fire && settings.hapticsEnabled, actions: action, hud: hud)
    }

    private func drawOutput(layout: PadLayout, finger: PadPoint, matched: String?) -> PadEngineOutput {
        var hud = HUDState(
            isVisible: settings.hudMode != .off,
            mode: settings.hudMode,
            title: matched ?? "Draw",
            subtitle: layout.name,
            stroke: stroke,
            matchedShape: matched,
            finger: finger,
            activeZone: .middleDraw,
            layout: layout
        )
        if settings.hudMode == .off { hud.isVisible = false }
        return PadEngineOutput(suppressPointer: true, hud: hud)
    }

    private func passthroughOutput(finger: PadPoint) -> PadEngineOutput {
        var hud = hudForIdle()
        hud.finger = finger
        hud.activeZone = .none
        return PadEngineOutput(suppressPointer: false, hud: hud)
    }

    private func hudForIdle(subtitle: String = "") -> HUDState {
        guard triggerHeld, !settings.paused, settings.hudMode != .off else { return .hidden }
        return HUDState(
            isVisible: true,
            mode: settings.hudMode,
            title: currentLayout.name,
            subtitle: subtitle.isEmpty ? "Hold \(settings.triggerKey.displayName)" : subtitle,
            layout: currentLayout
        )
    }

    private func resetGesture() {
        slider.end()
        activeZone = .none
        stroke = []
        hoveredButtonIndex = nil
        capturedFingerID = nil
    }
}
