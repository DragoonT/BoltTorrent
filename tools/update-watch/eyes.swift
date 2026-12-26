// What stands on a Mac's screen, as macOS tells it to anybody: eyes <name of a program> <seconds>. A line of JSON for each change:
// the program's windows from the front to the back (which process, number, place, how much it hides) among all the others, who
// has the keys and whose menus stand above. Nothing is photographed: that would need the user's leave.
import AppKit

setvbuf(stdout, nil, _IOLBF, 0)
let name = CommandLine.arguments[1], long = Double(CommandLine.arguments[2])!
let app = NSApplication.shared
app.setActivationPolicy(.prohibited)

func windows() -> String {
    let all = CGWindowListCopyWindowInfo([.optionOnScreenOnly, .excludeDesktopElements], kCGNullWindowID) as? [[String: Any]] ?? []
    var over = 0, out: [String] = []
    // Usual windows, and those that stay above them for a moment (3).
    for w in all where [0, 3].contains(w["kCGWindowLayer"] as? Int) {
        guard w["kCGWindowOwnerName"] as? String == name, let b = w["kCGWindowBounds"] as? [String: Double] else { over += 1; continue }
        out.append("{\"pid\": \(w["kCGWindowOwnerPID"]!), \"number\": \(w["kCGWindowNumber"]!), \"at\": [\(b["X"]!), \(b["Y"]!), \(b["Width"]!), \(b["Height"]!)], \"alpha\": \(w["kCGWindowAlpha"]!), \"under\": \(over), \"above\": \(w["kCGWindowLayer"] as? Int == 3)}")
    }
    return "[" + out.joined(separator: ", ") + "]"
}

func programs() -> String {
    let space = NSWorkspace.shared
    let running = space.runningApplications.filter { $0.localizedName == name }
    return "\"programs\": [" + running.map { "{\"pid\": \($0.processIdentifier), \"dock\": \($0.activationPolicy == .regular)}" }.joined(separator: ", ")
        + "], \"keys\": \(space.frontmostApplication?.processIdentifier ?? 0), \"menus\": \(space.menuBarOwningApplication?.processIdentifier ?? 0)"
}

var last = "", steps = 0, others = programs()
let began = Date()
Timer.scheduledTimer(withTimeInterval: 0.002, repeats: true) { _ in
    // The windows are what matters; to ask about the programs takes longer.
    if steps % 5 == 0 { others = programs() }
    let now = "\"windows\": \(windows()), \(others)"
    steps += 1
    if now != last {
        last = now
        print("{\"t\": \(Date().timeIntervalSince1970), \(now)}")
    }
    if Date().timeIntervalSince(began) > long {
        print("{\"t\": \(Date().timeIntervalSince1970), \"looks\": \(steps)}")
        exit(0)
    }
}
app.run()
