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
    private var lastSettledZone: PadZone = .none
    private var lastSettledButtonIndex: Int?
    private var virtualFinger: PadPoint?
    private var lastRawFinger: PadPoint?
    private var sliderVirtualAxis: [PadZone: Double] = [:]
    private var lastRawSliderAxis: Double?
    private var lastSliderZone: PadZone = .none

    public init(settings: AppSettings = PresetCatalog.factorySettings()) {
        self.settings = settings
    }

    public var currentLayout: PadLayout {
        settings.layout(forBundleIdentifier: frontmostBundleIdentifier)
    }

    public func updateSettings(_ settings: AppSettings) {
        self.settings = settings
        resetSession()
    }

    public func setPaused(_ paused: Bool) {
        settings.paused = paused
        if paused {
            resetSession()
        }
    }

    public func setFrontmostBundleIdentifier(_ identifier: String?) {
        frontmostBundleIdentifier = identifier
    }

    public func setTriggerHeld(_ held: Bool) -> PadEngineOutput {
        triggerHeld = held
        if !held {
            let output = finishGestureIfNeeded()
            resetSession()
            lastOutput = output
            return output
        }
        resetSession()
        let output = PadEngineOutput(hud: hudForIdle())
        lastOutput = output
        return output
    }

    public func handleFrame(_ frame: TrackpadFrame) -> PadEngineOutput {
        if settings.paused || !triggerHeld {
            resetSession()
            let output = PadEngineOutput()
            lastOutput = output
            return output
        }

        let touching = frame.touching.filter { $0.size >= 0.08 }
        if touching.count >= 2 {
            endTouch()
            let output = PadEngineOutput(suppressPointer: false, hud: hudForIdle(subtitle: "Lift extra fingers to use the pad"))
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
            endTouch()
            capturedFingerID = finger.id
            return beginGesture(with: finger)
        }

        return continueGesture(with: finger)
    }

    private func beginGesture(with finger: TrackpadTouch) -> PadEngineOutput {
        let layout = currentLayout
        let point = finger.point
        let zone = ZoneHitTester.zone(
            at: point,
            metrics: layout.metrics,
            enabled: layout.zones,
            previous: lastSettledZone,
            hysteresis: ZoneHitTester.defaultHysteresis
        )
        let zoneChanged = zone != lastSettledZone && zone != .none
        activeZone = zone
        lastSettledZone = zone
        stroke = [point]
        hoveredButtonIndex = nil

        switch zone {
        case .leftEdge, .rightEdge, .bottomEdge:
            guard let slot = layout.slider(for: zone), slot.binding != .none else {
                activeZone = .none
                lastSettledZone = .none
                virtualFinger = point
                lastRawFinger = point
                return passthroughOutput(finger: point)
            }
            let clutching = lastSliderZone == zone && sliderVirtualAxis[zone] != nil && virtualFinger != nil
            slider = SliderEngine(configuration: slot.configuration)
            let rawAxis = sliderAxis(for: zone, point: point)
            lastRawSliderAxis = rawAxis
            lastRawFinger = point
            if clutching, let preserved = sliderVirtualAxis[zone] {
                slider.begin(at: preserved)
            } else {
                sliderVirtualAxis[zone] = rawAxis
                virtualFinger = point
                slider.begin(at: rawAxis)
            }
            lastSliderZone = zone
            let level = displayedSliderLevel(slot: slot, axis: sliderVirtualAxis[zone] ?? rawAxis)
            var output = sliderOutput(
                zone: zone,
                slot: slot,
                update: SliderUpdate(steps: 0, level: level, didTick: false),
                finger: virtualFinger ?? point
            )
            output.hapticTick = zoneChanged && settings.hapticsEnabled
            return output
        case .topButtons:
            virtualFinger = point
            lastRawFinger = point
            hoveredButtonIndex = ButtonRow.buttonIndex(
                atX: point.x,
                buttons: layout.buttons,
                previous: lastSettledButtonIndex,
                hysteresis: ButtonRow.defaultHysteresis
            )
            lastSettledButtonIndex = hoveredButtonIndex
            var output = buttonOutput(layout: layout, finger: point, fire: false)
            output.hapticTick = (zoneChanged || hoveredButtonIndex != nil) && settings.hapticsEnabled
            return output
        case .middleDraw:
            virtualFinger = point
            lastRawFinger = point
            var output = drawOutput(layout: layout, finger: point, matched: nil)
            output.hapticTick = zoneChanged && settings.hapticsEnabled
            return output
        case .none:
            virtualFinger = point
            lastRawFinger = point
            return passthroughOutput(finger: point)
        }
    }

    private func continueGesture(with finger: TrackpadTouch) -> PadEngineOutput {
        let layout = currentLayout
        let point = finger.point
        switch activeZone {
        case .leftEdge, .rightEdge, .bottomEdge:
            guard let slot = layout.slider(for: activeZone) else {
                return passthroughOutput(finger: point)
            }
            let rawAxis = sliderAxis(for: activeZone, point: point)
            let previousRaw = lastRawSliderAxis ?? rawAxis
            let previousVirtual = sliderVirtualAxis[activeZone] ?? rawAxis
            let virtualAxis = GeometryMath.clamp(previousVirtual + (rawAxis - previousRaw))
            sliderVirtualAxis[activeZone] = virtualAxis
            lastRawSliderAxis = rawAxis
            virtualFinger = clutchedFinger(from: point)
            lastRawFinger = point
            let update = slider.update(position: virtualAxis)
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
            var output = sliderOutput(zone: activeZone, slot: slot, update: update, finger: virtualFinger ?? point)
            output.actions = actions
            return output
        case .topButtons:
            let previousButton = hoveredButtonIndex
            if point.y < 1 - layout.metrics.topHeight - 0.04 {
                hoveredButtonIndex = nil
            } else {
                hoveredButtonIndex = ButtonRow.buttonIndex(
                    atX: point.x,
                    buttons: layout.buttons,
                    previous: hoveredButtonIndex ?? lastSettledButtonIndex,
                    hysteresis: ButtonRow.defaultHysteresis
                )
            }
            lastSettledButtonIndex = hoveredButtonIndex
            var output = buttonOutput(layout: layout, finger: point, fire: false)
            if hoveredButtonIndex != previousButton, hoveredButtonIndex != nil {
                output.hapticTick = settings.hapticsEnabled
            }
            return output
        case .middleDraw:
            if stroke.last?.distance(to: point) ?? 1 > 0.004 {
                stroke.append(point)
            }
            return drawOutput(layout: layout, finger: point, matched: nil)
        case .none:
            return passthroughOutput(finger: point)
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
                hud.hoveredAction = button.isEnabled ? button.action.displayName : "Disabled"
                hud.hoveredSymbol = button.symbolName
                hud.hoveredButtonIndex = index
                hud.confirmationFlash = button.isEnabled && button.action != .none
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
                hud.hoveredAction = match.shape.action.displayName
                hud.confirmationFlash = match.shape.action != .none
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

    private func displayedSliderLevel(slot: SliderSlot, axis: Double) -> Double {
        slot.configuration.invert ? (1 - axis) : axis
    }

    private func clutchedFinger(from raw: PadPoint) -> PadPoint {
        guard let lastRawFinger, let virtualFinger else { return raw }
        return virtualFinger.applying(dx: raw.x - lastRawFinger.x, dy: raw.y - lastRawFinger.y)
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
            layout: currentLayout,
            hoveredAction: slot.binding.displayName
        )
        if settings.hudMode == .off { hud.isVisible = false }
        return PadEngineOutput(
            suppressPointer: true,
            hapticTick: update.didTick && settings.hapticsEnabled,
            hud: hud
        )
    }

    private func buttonOutput(layout: PadLayout, finger: PadPoint, fire: Bool) -> PadEngineOutput {
        let hovered = hoveredButtonIndex.flatMap { layout.buttons.indices.contains($0) ? layout.buttons[$0] : nil }
        let label = hovered?.label ?? "Buttons"
        var hud = HUDState(
            isVisible: settings.hudMode != .off,
            mode: settings.hudMode,
            title: label,
            subtitle: hovered.map { $0.isEnabled ? $0.action.displayName : "Disabled" } ?? layout.name,
            hoveredButton: hovered?.label,
            finger: finger,
            activeZone: .topButtons,
            layout: layout,
            hoveredAction: hovered.map { $0.isEnabled ? $0.action.displayName : "Disabled" },
            hoveredSymbol: hovered?.symbolName,
            hoveredButtonIndex: hoveredButtonIndex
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
            layout: layout,
            hoveredAction: matched ?? "Draw a shape, then lift"
        )
        if settings.hudMode == .off { hud.isVisible = false }
        return PadEngineOutput(suppressPointer: true, hud: hud)
    }

    private func passthroughOutput(finger: PadPoint) -> PadEngineOutput {
        var hud = hudForIdle()
        hud.finger = finger
        hud.activeZone = .none
        hud.hoveredAction = "This zone is off — lift and try another"
        return PadEngineOutput(suppressPointer: false, hud: hud)
    }

    private func hudForIdle(subtitle: String = "") -> HUDState {
        guard triggerHeld, !settings.paused, settings.hudMode != .off else { return .hidden }
        return HUDState(
            isVisible: true,
            mode: settings.hudMode,
            title: currentLayout.name,
            subtitle: subtitle.isEmpty ? idleHint : subtitle,
            layout: currentLayout,
            hoveredAction: subtitle.isEmpty ? idleHint : subtitle
        )
    }

    private var idleHint: String {
        if settings.triggerMode == .toggle {
            return "Pad on — slide, tap, or draw. Esc to exit."
        }
        return "Hold \(settings.triggerKey.displayName) · slide, tap, or draw"
    }

    private func endTouch() {
        slider.end()
        activeZone = .none
        stroke = []
        hoveredButtonIndex = nil
        capturedFingerID = nil
        lastRawFinger = nil
        lastRawSliderAxis = nil
    }

    private func resetGesture() {
        endTouch()
    }

    private func resetSession() {
        endTouch()
        lastSettledZone = .none
        lastSettledButtonIndex = nil
        virtualFinger = nil
        sliderVirtualAxis = [:]
        lastSliderZone = .none
    }
}
