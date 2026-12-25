import Foundation

public struct ShapeDefinition: Hashable, Codable, Sendable, Identifiable {
    public var id: UUID
    public var name: String
    public var action: PadAction
    public var templates: [UnistrokeTemplate]
    public var isBuiltIn: Bool
    public var rotationInvariant: Bool

    public init(
        id: UUID = UUID(),
        name: String,
        action: PadAction,
        templates: [UnistrokeTemplate],
        isBuiltIn: Bool = false,
        rotationInvariant: Bool = true
    ) {
        self.id = id
        self.name = name
        self.action = action
        self.templates = templates
        self.isBuiltIn = isBuiltIn
        self.rotationInvariant = rotationInvariant
    }
}

public struct ShapeMatch: Hashable, Sendable {
    public var shape: ShapeDefinition
    public var score: Double

    public init(shape: ShapeDefinition, score: Double) {
        self.shape = shape
        self.score = score
    }
}

public enum ShapeLibrary {
    public static let defaultThreshold = 0.86
    public static let similarityWarningThreshold = 0.80

    public static func builtInShapes() -> [ShapeDefinition] {
        [
            ShapeDefinition(
                name: "Circle",
                action: .missionControl,
                templates: [UnistrokeTemplate(name: "Circle", rawPoints: circlePoints())],
                isBuiltIn: true
            ),
            ShapeDefinition(
                name: "Checkmark",
                action: .openApplication(bundleIdentifier: "com.apple.Notes", name: "Notes"),
                templates: [UnistrokeTemplate(name: "Checkmark", rawPoints: checkmarkPoints())],
                isBuiltIn: true
            ),
            ShapeDefinition(
                name: "Z",
                action: .undo,
                templates: [UnistrokeTemplate(name: "Z", rawPoints: zPoints())],
                isBuiltIn: true
            ),
            ShapeDefinition(
                name: "Swipe Up",
                action: .newTab,
                templates: [UnistrokeTemplate(name: "Swipe Up", rawPoints: swipeUpPoints(), rotationInvariant: false)],
                isBuiltIn: true,
                rotationInvariant: false
            )
        ]
    }

    public static func recognizer(from shapes: [ShapeDefinition]) -> UnistrokeRecognizer {
        UnistrokeRecognizer(templates: shapes.flatMap(\.templates))
    }

    public static func match(
        stroke: [PadPoint],
        shapes: [ShapeDefinition],
        threshold: Double = defaultThreshold
    ) -> ShapeMatch? {
        let recognizer = recognizer(from: shapes)
        guard let result = recognizer.recognize(stroke), result.score >= threshold else {
            return nil
        }
        guard let shape = shapes.first(where: { definition in
            definition.templates.contains(where: { $0.id == result.templateID }) || definition.name == result.name
        }) else {
            return nil
        }
        return ShapeMatch(shape: shape, score: result.score)
    }

    public static func closestExistingShape(
        samples: [[PadPoint]],
        shapes: [ShapeDefinition]
    ) -> (shape: ShapeDefinition, score: Double)? {
        let recognizer = UnistrokeRecognizer()
        var best: (ShapeDefinition, Double)?
        for sample in samples {
            for shape in shapes {
                for template in shape.templates {
                    let score = recognizer.similarity(sample, template.rawPoints, rotationInvariant: shape.rotationInvariant)
                    if best == nil || score > best!.1 {
                        best = (shape, score)
                    }
                }
            }
        }
        return best.map { (shape: $0.0, score: $0.1) }
    }

    public static func circlePoints(samples: Int = 48) -> [PadPoint] {
        (0...samples).map { index in
            let t = Double(index) / Double(samples) * 2 * Double.pi
            return PadPoint(x: 0.5 + 0.26 * cos(t), y: 0.5 + 0.26 * sin(t))
        }
    }

    public static func checkmarkPoints() -> [PadPoint] {
        interpolate([
            PadPoint(x: 0.22, y: 0.48),
            PadPoint(x: 0.40, y: 0.22),
            PadPoint(x: 0.78, y: 0.78)
        ], stepsPerSegment: 16)
    }

    public static func zPoints() -> [PadPoint] {
        interpolate([
            PadPoint(x: 0.22, y: 0.78),
            PadPoint(x: 0.78, y: 0.78),
            PadPoint(x: 0.22, y: 0.22),
            PadPoint(x: 0.78, y: 0.22)
        ], stepsPerSegment: 14)
    }

    public static func swipeUpPoints() -> [PadPoint] {
        (0...20).map { index in
            let t = Double(index) / 20
            return PadPoint(x: 0.50, y: 0.18 + 0.64 * t)
        }
    }

    public static func interpolate(_ vertices: [PadPoint], stepsPerSegment: Int) -> [PadPoint] {
        guard vertices.count >= 2 else { return vertices }
        var points: [PadPoint] = []
        for index in 1..<vertices.count {
            let start = vertices[index - 1]
            let end = vertices[index]
            for step in 0..<stepsPerSegment {
                let t = Double(step) / Double(stepsPerSegment)
                points.append(PadPoint(
                    x: start.x + t * (end.x - start.x),
                    y: start.y + t * (end.y - start.y)
                ))
            }
        }
        if let last = vertices.last {
            points.append(last)
        }
        return points
    }
}

public struct ShapeTrainer: Sendable {
    public var requiredSamples: Int
    public private(set) var samples: [[PadPoint]]

    public init(requiredSamples: Int = 3) {
        self.requiredSamples = requiredSamples
        self.samples = []
    }

    public var isComplete: Bool { samples.count >= requiredSamples }

    public mutating func reset() {
        samples.removeAll()
    }

    public mutating func addSample(_ points: [PadPoint]) -> Bool {
        guard points.count >= 2, GeometryMath.pathLength(points) > 0.05 else { return false }
        samples.append(points)
        return true
    }

    public func similarityWarning(against shapes: [ShapeDefinition]) -> (shape: ShapeDefinition, score: Double)? {
        guard let closest = ShapeLibrary.closestExistingShape(samples: samples, shapes: shapes) else {
            return nil
        }
        if closest.score >= ShapeLibrary.similarityWarningThreshold {
            return closest
        }
        return nil
    }

    public func makeShape(name: String, action: PadAction, rotationInvariant: Bool = true) -> ShapeDefinition? {
        guard isComplete else { return nil }
        let templates = samples.enumerated().map { index, points in
            UnistrokeTemplate(
                name: name,
                rawPoints: points,
                rotationInvariant: rotationInvariant
            )
        }
        return ShapeDefinition(
            name: name,
            action: action,
            templates: templates,
            isBuiltIn: false,
            rotationInvariant: rotationInvariant
        )
    }
}
