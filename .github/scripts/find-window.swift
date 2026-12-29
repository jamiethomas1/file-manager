// Prints the window ID of the first normal on-screen window owned by the given PID.
import CoreGraphics
import Foundation

let pid = Int(CommandLine.arguments[1])!
let deadline = Date().addingTimeInterval(30)
while Date() < deadline {
    let windows =
        CGWindowListCopyWindowInfo([.optionOnScreenOnly, .excludeDesktopElements], kCGNullWindowID)
        as? [[String: Any]] ?? []
    for window in windows
    where window[kCGWindowOwnerPID as String] as? Int == pid
        && window[kCGWindowLayer as String] as? Int == 0
    {
        FileHandle.standardError.write("bounds: \(window[kCGWindowBounds as String]!)\n".data(using: .utf8)!)
        print(window[kCGWindowNumber as String]!)
        exit(0)
    }
    Thread.sleep(forTimeInterval: 0.25)
}
exit(1)
