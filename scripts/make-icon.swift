#!/usr/bin/env swift
import AppKit

let size: CGFloat = 1024
let image = NSImage(size: NSSize(width: size, height: size))
image.lockFocus()

let rect = NSRect(x: 0, y: 0, width: size, height: size)
NSColor(calibratedRed: 0.10, green: 0.12, blue: 0.16, alpha: 1).setFill()
rect.fill()

let pad = NSBezierPath(roundedRect: NSRect(x: 140, y: 180, width: 744, height: 664), xRadius: 80, yRadius: 80)
NSColor(calibratedRed: 0.18, green: 0.22, blue: 0.28, alpha: 1).setFill()
pad.fill()

NSColor(calibratedRed: 0.35, green: 0.72, blue: 0.98, alpha: 0.95).setFill()
NSBezierPath(roundedRect: NSRect(x: 168, y: 220, width: 70, height: 520), xRadius: 18, yRadius: 18).fill()
NSBezierPath(roundedRect: NSRect(x: 786, y: 220, width: 70, height: 520), xRadius: 18, yRadius: 18).fill()

NSColor(calibratedRed: 0.98, green: 0.78, blue: 0.32, alpha: 0.95).setFill()
NSBezierPath(roundedRect: NSRect(x: 260, y: 700, width: 504, height: 88), xRadius: 18, yRadius: 18).fill()

NSColor(calibratedRed: 0.55, green: 0.90, blue: 0.62, alpha: 0.9).setStroke()
let stroke = NSBezierPath()
stroke.lineWidth = 28
stroke.lineCapStyle = .round
stroke.move(to: NSPoint(x: 360, y: 360))
stroke.curve(to: NSPoint(x: 660, y: 520), controlPoint1: NSPoint(x: 420, y: 560), controlPoint2: NSPoint(x: 560, y: 300))
stroke.stroke()

image.unlockFocus()

guard let tiff = image.tiffRepresentation,
      let bitmap = NSBitmapImageRep(data: tiff),
      let png = bitmap.representation(using: .png, properties: [:]) else {
    fputs("Failed to render icon\n", stderr)
    exit(1)
}

let output = URL(fileURLWithPath: CommandLine.arguments.count > 1 ? CommandLine.arguments[1] : "Resources/AppIcon.png")
try png.write(to: output)
print("Wrote \(output.path)")
