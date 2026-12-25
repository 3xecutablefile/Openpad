import Foundation

/// Pure-Swift implementation of the $1 Unistroke Recognizer
/// (Wobbrock, Wilson & Li, UIST 2007).
///
/// Templates and candidates are resampled, rotated to a common indicative
/// angle, scaled, and translated. Matching uses golden-section search over a
/// small rotation window. Directional strokes such as "swipe up" can opt out
/// of rotation so that up and down stay distinct.
public struct UnistrokeRecognizer: Sendable {
    public static let sampleCount = 64
    public static let squareSize = 250.0
    public static let angleRange = 45.0 * Double.pi / 180.0
    public static let anglePrecision = 2.0 * Double.pi / 180.0
    public static let halfDiagonal = 0.5 * (squareSize * squareSize + squareSize * squareSize).squareRoot()

    public var templates: [UnistrokeTemplate]

    public init(templates: [UnistrokeTemplate] = []) {
        self.templates = templates
    }

    public mutating func addTemplate(_ template: UnistrokeTemplate) {
        templates.append(template)
    }

    public func recognize(_ points: [PadPoint]) -> RecognitionResult? {
        guard points.count >= 2, GeometryMath.pathLength(points) > 0.02 else { return nil }
        let candidateRotation = UnistrokeTemplate.normalized(points, rotationInvariant: true)
        let candidateOriented = UnistrokeTemplate.normalized(points, rotationInvariant: false)

        var best: RecognitionResult?
        for template in templates {
            let candidate = template.rotationInvariant ? candidateRotation : candidateOriented
            let distance: Double
            if template.rotationInvariant {
                distance = Self.distanceAtBestAngle(
                    candidate.points,
                    template: template,
                    from: -Self.angleRange,
                    to: Self.angleRange,
                    precision: Self.anglePrecision
                )
            } else {
                distance = Self.pathDistance(candidate.points, template.points)
            }
            let score = max(0, 1 - distance / Self.halfDiagonal)
            if best == nil || score > best!.score {
                best = RecognitionResult(name: template.name, score: score, templateID: template.id)
            }
        }
        return best
    }

    public func similarity(_ a: [PadPoint], _ b: [PadPoint], rotationInvariant: Bool = true) -> Double {
        let left = UnistrokeTemplate.normalized(a, rotationInvariant: rotationInvariant)
        let right = UnistrokeTemplate(name: "rhs", rawPoints: b, rotationInvariant: rotationInvariant)
        let distance: Double
        if rotationInvariant {
            distance = Self.distanceAtBestAngle(
                left.points,
                template: right,
                from: -Self.angleRange,
                to: Self.angleRange,
                precision: Self.anglePrecision
            )
        } else {
            distance = Self.pathDistance(left.points, right.points)
        }
        return max(0, 1 - distance / Self.halfDiagonal)
    }

    static func resample(_ points: [PadPoint], count: Int) -> [PadPoint] {
        guard let first = points.first else { return [] }
        let interval = GeometryMath.pathLength(points) / Double(count - 1)
        guard interval > 0 else { return Array(repeating: first, count: count) }

        var source = points
        var resampled: [PadPoint] = [first]
        var accumulated = 0.0
        var index = 1
        while index < source.count {
            let previous = source[index - 1]
            let current = source[index]
            let segment = previous.distance(to: current)
            if accumulated + segment >= interval, segment > 0 {
                let t = (interval - accumulated) / segment
                let interpolated = PadPoint(
                    x: previous.x + t * (current.x - previous.x),
                    y: previous.y + t * (current.y - previous.y)
                )
                resampled.append(interpolated)
                source.insert(interpolated, at: index)
                accumulated = 0
            } else {
                accumulated += segment
            }
            index += 1
        }
        if resampled.count == count - 1, let last = source.last {
            resampled.append(last)
        }
        while resampled.count < count, let last = resampled.last {
            resampled.append(last)
        }
        if resampled.count > count {
            resampled = Array(resampled.prefix(count))
        }
        return resampled
    }

    static func centroid(_ points: [PadPoint]) -> PadPoint {
        guard !points.isEmpty else { return PadPoint(x: 0, y: 0) }
        let sum = points.reduce(PadPoint(x: 0, y: 0)) { PadPoint(x: $0.x + $1.x, y: $0.y + $1.y) }
        return PadPoint(x: sum.x / Double(points.count), y: sum.y / Double(points.count))
    }

    static func indicativeAngle(_ points: [PadPoint]) -> Double {
        let center = centroid(points)
        guard let first = points.first else { return 0 }
        return atan2(center.y - first.y, center.x - first.x)
    }

    static func rotate(_ points: [PadPoint], by radians: Double) -> [PadPoint] {
        let center = centroid(points)
        let cosine = cos(radians)
        let sine = sin(radians)
        return points.map { point in
            let dx = point.x - center.x
            let dy = point.y - center.y
            return PadPoint(
                x: dx * cosine - dy * sine + center.x,
                y: dx * sine + dy * cosine + center.y
            )
        }
    }

    static func scale(_ points: [PadPoint], to size: Double) -> [PadPoint] {
        guard let first = points.first else { return [] }
        var minX = first.x, maxX = first.x, minY = first.y, maxY = first.y
        for point in points {
            minX = min(minX, point.x)
            maxX = max(maxX, point.x)
            minY = min(minY, point.y)
            maxY = max(maxY, point.y)
        }
        let width = maxX - minX
        let height = maxY - minY
        let longest = max(width, height)
        return points.map { point in
            let sx = width < 0.000_001 ? (longest < 0.000_001 ? 1 : size / longest) : size / width
            let sy = height < 0.000_001 ? (longest < 0.000_001 ? 1 : size / longest) : size / height
            return PadPoint(x: point.x * sx, y: point.y * sy)
        }
    }

    static func translate(_ points: [PadPoint], to origin: PadPoint) -> [PadPoint] {
        let center = centroid(points)
        return points.map { PadPoint(x: $0.x + origin.x - center.x, y: $0.y + origin.y - center.y) }
    }

    static func pathDistance(_ a: [PadPoint], _ b: [PadPoint]) -> Double {
        let count = min(a.count, b.count)
        guard count > 0 else { return .infinity }
        var total = 0.0
        for index in 0..<count {
            total += a[index].distance(to: b[index])
        }
        return total / Double(count)
    }

    static func distanceAtAngle(_ points: [PadPoint], template: UnistrokeTemplate, radians: Double) -> Double {
        pathDistance(rotate(points, by: radians), template.points)
    }

    static func distanceAtBestAngle(
        _ points: [PadPoint],
        template: UnistrokeTemplate,
        from start: Double,
        to end: Double,
        precision: Double
    ) -> Double {
        let phi = 0.5 * (-1 + 5.0.squareRoot())
        var a = start
        var b = end
        var x1 = phi * a + (1 - phi) * b
        var f1 = distanceAtAngle(points, template: template, radians: x1)
        var x2 = (1 - phi) * a + phi * b
        var f2 = distanceAtAngle(points, template: template, radians: x2)
        while abs(b - a) > precision {
            if f1 < f2 {
                b = x2
                x2 = x1
                f2 = f1
                x1 = phi * a + (1 - phi) * b
                f1 = distanceAtAngle(points, template: template, radians: x1)
            } else {
                a = x1
                x1 = x2
                f1 = f2
                x2 = (1 - phi) * a + phi * b
                f2 = distanceAtAngle(points, template: template, radians: x2)
            }
        }
        return min(f1, f2)
    }
}

public struct UnistrokeTemplate: Hashable, Codable, Sendable, Identifiable {
    public var id: UUID
    public var name: String
    public var rawPoints: [PadPoint]
    public var points: [PadPoint]
    public var rotationInvariant: Bool

    public init(
        id: UUID = UUID(),
        name: String,
        rawPoints: [PadPoint],
        rotationInvariant: Bool = true
    ) {
        self.id = id
        self.name = name
        self.rawPoints = rawPoints
        self.rotationInvariant = rotationInvariant
        self.points = Self.normalized(rawPoints, rotationInvariant: rotationInvariant).points
    }

    public static func normalized(_ raw: [PadPoint], rotationInvariant: Bool) -> (points: [PadPoint], angle: Double) {
        var points = UnistrokeRecognizer.resample(raw, count: UnistrokeRecognizer.sampleCount)
        let angle = UnistrokeRecognizer.indicativeAngle(points)
        if rotationInvariant {
            points = UnistrokeRecognizer.rotate(points, by: -angle)
        }
        points = UnistrokeRecognizer.scale(points, to: UnistrokeRecognizer.squareSize)
        points = UnistrokeRecognizer.translate(points, to: PadPoint(x: 0, y: 0))
        return (points, angle)
    }
}

public struct RecognitionResult: Hashable, Sendable {
    public var name: String
    public var score: Double
    public var templateID: UUID

    public init(name: String, score: Double, templateID: UUID) {
        self.name = name
        self.score = score
        self.templateID = templateID
    }
}
