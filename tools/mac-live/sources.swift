// Turns the named input sources on for the live test (P15) and picks the first, as System Settings does.
import Carbon

for (n, id) in CommandLine.arguments.dropFirst().enumerated() {
    let wanted = [kTISPropertyInputSourceID as String: id] as CFDictionary
    let found = TISCreateInputSourceList(wanted, true)?.takeRetainedValue() as? [TISInputSource] ?? []
    guard let source = found.first else { print("no source \(id)"); continue }
    print(id, "on", TISEnableInputSource(source), n == 0 ? "picked \(TISSelectInputSource(source))" : "")
}
