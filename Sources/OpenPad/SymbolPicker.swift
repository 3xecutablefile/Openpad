import SwiftUI

struct SymbolPicker: View {
    @Binding var symbolName: String?
    @State private var query = ""

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            HStack {
                TextField("Search symbols", text: $query)
                Button("Clear") { symbolName = nil }
                    .disabled(symbolName == nil)
            }
            ScrollView {
                LazyVGrid(columns: [GridItem(.adaptive(minimum: 44), spacing: 8)], spacing: 8) {
                    ForEach(filtered, id: \.self) { name in
                        Button {
                            symbolName = name
                        } label: {
                            Image(systemName: name)
                                .frame(width: 36, height: 36)
                                .background(symbolName == name ? Color.accentColor.opacity(0.2) : Color.secondary.opacity(0.08), in: RoundedRectangle(cornerRadius: 8))
                        }
                        .buttonStyle(.plain)
                        .help(name)
                    }
                }
            }
            .frame(maxHeight: 160)
        }
    }

    private var filtered: [String] {
        let trimmed = query.trimmingCharacters(in: .whitespacesAndNewlines)
        if trimmed.isEmpty { return Self.symbols }
        return Self.symbols.filter { $0.localizedCaseInsensitiveContains(trimmed) }
    }

    static let symbols: [String] = [
        "play.fill", "pause.fill", "playpause.fill", "forward.fill", "backward.fill",
        "speaker.wave.2.fill", "speaker.slash.fill", "speaker.plus.fill", "speaker.minus.fill",
        "sun.max.fill", "sun.min.fill", "keyboard", "display", "lock.fill", "camera.fill",
        "rectangle.3.group", "macwindow", "desktopcomputer", "magnifyingglass",
        "doc.on.doc", "clipboard", "scissors", "arrow.uturn.backward", "arrow.uturn.forward",
        "plus.square", "xmark.square", "chevron.left", "chevron.right", "arrow.clockwise",
        "minus.rectangle", "arrow.up.left.and.arrow.down.right", "arrow.left.arrow.right",
        "safari", "globe", "folder", "app", "terminal", "hammer", "wrench.and.screwdriver",
        "note.text", "music.note", "message", "envelope", "calendar", "clock",
        "star.fill", "heart.fill", "bolt.fill", "gearshape", "slider.horizontal.3",
        "hand.tap", "hand.draw", "circle", "checkmark", "xmark", "questionmark",
        "command", "option", "shift", "control", "escape", "delete.left",
        "wifi", "airplane", "moon.fill", "lightbulb", "bell", "flag",
        "house", "person", "person.2", "book", "bookmark", "paperplane",
        "square.and.arrow.up", "square.and.arrow.down", "trash", "pencil",
        "link", "qrcode", "mic", "video", "photo", "map"
    ]
}

struct TintSwatch: Identifiable {
    var id: String { name }
    var name: String
    var hex: String?
}

enum TintPalette {
    static let swatches: [TintSwatch] = [
        TintSwatch(name: "Default", hex: nil),
        TintSwatch(name: "Blue", hex: "#0A84FF"),
        TintSwatch(name: "Purple", hex: "#BF5AF2"),
        TintSwatch(name: "Pink", hex: "#FF375F"),
        TintSwatch(name: "Red", hex: "#FF453A"),
        TintSwatch(name: "Orange", hex: "#FF9F0A"),
        TintSwatch(name: "Yellow", hex: "#FFD60A"),
        TintSwatch(name: "Green", hex: "#30D158"),
        TintSwatch(name: "Teal", hex: "#64D2FF"),
        TintSwatch(name: "Gray", hex: "#8E8E93")
    ]

    static func color(from hex: String?) -> Color? {
        guard var value = hex?.trimmingCharacters(in: .whitespacesAndNewlines), !value.isEmpty else { return nil }
        if value.hasPrefix("#") { value.removeFirst() }
        guard value.count == 6, let int = UInt32(value, radix: 16) else { return nil }
        let red = Double((int >> 16) & 0xFF) / 255
        let green = Double((int >> 8) & 0xFF) / 255
        let blue = Double(int & 0xFF) / 255
        return Color(red: red, green: green, blue: blue)
    }
}
