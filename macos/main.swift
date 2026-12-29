import AppKit
import QuartzCore

let portName = "com.nathanhekman.terminal-vibes.\(getuid())" as CFString
let names = ["Jellyfish", "Shark", "Bloom", "Clownfish", "Rays", "Whale", "Curl", "Colony"]

struct Options {
  let behind: Bool
  var scene: Int32
  let opacity: Double
  let idle: Double
  let fps: Double
  let speed: Double
  init?(_ args: [String]) {
    guard args.count == 6, ["background", "behind"].contains(args[0]),
      let index = Int32(args[1]), (-1..<Int32(names.count)).contains(index),
      let alpha = Double(args[2]), (0.02...1.0).contains(alpha),
      let delay = Double(args[3]), (0...86400).contains(delay),
      let rate = Double(args[4]), (1...30).contains(rate),
      let factor = Double(args[5]), (0.1...4).contains(factor)
    else { return nil }
    behind = args[0] == "behind"
    scene = index
    opacity = alpha
    idle = delay
    fps = rate
    speed = factor
  }
}

final class Surface: NSPanel {
  override var canBecomeKey: Bool { false }
  override var canBecomeMain: Bool { false }
  let ocean = CALayer()
  init() {
    super.init(
      contentRect: .zero, styleMask: [.borderless, .nonactivatingPanel],
      backing: .buffered, defer: false)
    isReleasedWhenClosed = false
    isOpaque = false
    hasShadow = false
    backgroundColor = .clear
    ignoresMouseEvents = true
    hidesOnDeactivate = false
    level = .normal
    animationBehavior = .none
    isExcludedFromWindowsMenu = true
    collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary, .ignoresCycle, .stationary]
    contentView?.wantsLayer = true
    contentView?.layer?.cornerRadius = 10
    contentView?.layer?.masksToBounds = true
    ocean.contentsGravity = .resize
    ocean.magnificationFilter = .linear
    contentView?.layer?.addSublayer(ocean)
  }

  func place(in rect: CGRect, window: Int, options: Options, reorder: Bool) {
    // Keep clear of title bars and window shadows. The surface never accepts focus.
    let area = rect.insetBy(dx: 2, dy: 2)
    let w = min(area.width, area.height * 5 / 3)
    let h = w * 3 / 5
    if frame != area { setFrame(area, display: false) }
    ocean.frame = CGRect(x: (area.width - w) / 2, y: (area.height - h) / 2, width: w, height: h)
    alphaValue = options.opacity
    backgroundColor =
      options.behind
      ? NSColor(srgbRed: 0.012, green: 0.05, blue: 0.10, alpha: 1) : .clear
    if reorder || !isVisible {
      order(options.behind ? .below : .above, relativeTo: window)
    }
  }
}

// Only window IDs, ownership, geometry and stacking order are used. No pixel
// capture, Accessibility access, keystroke taps, or shell integration.
final class Ocean: NSObject, NSApplicationDelegate, NSMenuDelegate {
  var options: Options
  var surfaces = [Int: Surface]()
  var port: CFMessagePort?
  var item: NSStatusItem!
  var timer: Timer?
  var paused = false
  var time = 0.0
  var last = ProcessInfo.processInfo.systemUptime
  var lastScan = -1.0
  var lastFrame = -1.0
  var frames = 0
  var ordered = 0
  var sleeping = false
  var latest: CGImage?
  let rgb = CGColorSpace(name: CGColorSpace.sRGB)!
  init(_ configuration: Options) { options = configuration }

  func applicationDidFinishLaunching(_ notification: Notification) {
    var context = CFMessagePortContext(
      version: 0, info: Unmanaged.passUnretained(self).toOpaque(),
      retain: nil, release: nil, copyDescription: nil)
    port = CFMessagePortCreateLocal(
      nil, portName,
      { _, _, raw, pointer in
        guard let raw, let pointer, let text = String(data: raw as Data, encoding: .utf8) else {
          return nil
        }
        let host = Unmanaged<Ocean>.fromOpaque(pointer).takeUnretainedValue()
        let answer = host.receive(text)
        return Unmanaged.passRetained(Data(answer.utf8) as CFData)
      }, &context, nil)
    guard let port else {
      NSApp.terminate(nil)
      return
    }
    CFRunLoopAddSource(
      CFRunLoopGetMain(), CFMessagePortCreateRunLoopSource(nil, port, 0), .commonModes)
    item = NSStatusBar.system.statusItem(withLength: NSStatusItem.squareLength)
    item.button?.image =
      NSImage(systemSymbolName: "water.waves", accessibilityDescription: "Terminal Vibes")
      ?? NSImage(systemSymbolName: "waveform", accessibilityDescription: "Terminal Vibes")
    item.button?.toolTip = "Terminal Vibes"
    let menu = NSMenu()
    menu.delegate = self
    item.menu = menu
    let center = NSWorkspace.shared.notificationCenter
    center.addObserver(
      self, selector: #selector(sleepScreen), name: NSWorkspace.screensDidSleepNotification,
      object: nil)
    center.addObserver(
      self, selector: #selector(wakeScreen), name: NSWorkspace.screensDidWakeNotification,
      object: nil)
    center.addObserver(
      self, selector: #selector(sleepScreen), name: NSWorkspace.sessionDidResignActiveNotification,
      object: nil)
    center.addObserver(
      self, selector: #selector(wakeScreen), name: NSWorkspace.sessionDidBecomeActiveNotification,
      object: nil)
    schedule()
  }

  func schedule() {
    timer?.invalidate()
    let source = Timer(timeInterval: 1 / max(8, options.fps), repeats: true) { [weak self] _ in
      self?.tick()
    }
    source.tolerance = 0.008
    timer = source
    RunLoop.main.add(source, forMode: .common)
    tick()
  }
  func receive(_ message: String) -> String {
    if message == "stop" {
      DispatchQueue.main.async { NSApp.terminate(nil) }
      return "Terminal Vibes stopped."
    }
    if let new = Options(message.components(separatedBy: " ")) {
      options = new
      paused = false
      time = 0
      lastScan = -1
      lastFrame = -1
      latest = nil
      removeAll()
      schedule()
    }
    let label = options.scene < 0 ? "all" : names[Int(options.scene)].lowercased()
    let mode = options.behind ? "behind" : "background"
    let state = paused ? "paused" : (surfaces.isEmpty ? "waiting" : "playing")
    return
      "Terminal Vibes \(state) · \(mode) · \(label) · \(surfaces.count) windows · \(ordered) aligned · \(frames) frames"
  }
  func menuNeedsUpdate(_ menu: NSMenu) {
    menu.removeAllItems()
    func add(_ title: String, _ action: Selector, _ tag: Int = 0) {
      let row = menu.addItem(withTitle: title, action: action, keyEquivalent: "")
      row.target = self
      row.tag = tag
    }
    add(paused ? "Resume" : "Pause", #selector(toggle))
    menu.addItem(.separator())
    for (i, name) in (["All scenes"] + names).enumerated() {
      add(name, #selector(selectScene(_:)), i - 1)
      menu.items.last?.state = Int(options.scene) == i - 1 ? .on : .off
    }
    menu.addItem(.separator())
    add("Quit Terminal Vibes", #selector(quit))
  }
  @objc func selectScene(_ sender: NSMenuItem) {
    options.scene = Int32(sender.tag)
    time = 0
    paused = false
    lastFrame = -1
  }
  @objc func toggle() { paused.toggle() }
  @objc func quit() { NSApp.terminate(nil) }
  @objc func sleepScreen() {
    sleeping = true
    removeAll()
  }
  @objc func wakeScreen() {
    sleeping = false
    lastScan = -1
  }
  func removeAll() {
    for surface in surfaces.values {
      surface.orderOut(nil)
      surface.close()
    }
    surfaces.removeAll()
    ordered = 0
  }
  func scan() {
    guard let primary = NSScreen.screens.first,
      let windows = CGWindowListCopyWindowInfo(
        [.optionOnScreenOnly, .excludeDesktopElements], kCGNullWindowID)
        as? [[String: Any]]
    else {
      removeAll()
      return
    }
    let pids = Set(
      NSRunningApplication.runningApplications(withBundleIdentifier: "com.apple.Terminal").map(
        \.processIdentifier))
    var live = Set<Int>()
    var stack = [Int: Int]()
    var targets = [(Int, CGRect)]()
    for info in windows {
      guard info[kCGWindowLayer as String] as? Int == 0,
        let id = info[kCGWindowNumber as String] as? Int
      else { continue }
      stack[id] = stack.count
      guard let pid = info[kCGWindowOwnerPID as String] as? Int32, pids.contains(pid),
        let bounds = info[kCGWindowBounds as String] as? [String: Any],
        var rect = CGRect(dictionaryRepresentation: bounds as CFDictionary),
        rect.width >= 180, rect.height >= 100,
        (info[kCGWindowAlpha as String] as? Double ?? 1) > 0
      else { continue }
      rect.origin.y = primary.frame.maxY - rect.maxY
      rect.size.height -= 32
      targets.append((id, rect))
      live.insert(id)
    }
    for id in Set(surfaces.keys).subtracting(live) {
      if let surface = surfaces.removeValue(forKey: id) {
        surface.orderOut(nil)
        surface.close()
      }
    }
    ordered = 0
    for (id, rect) in targets.reversed() {
      let surface = surfaces[id] ?? Surface()
      surfaces[id] = surface
      let aligned = stack[surface.windowNumber] == (stack[id]! + (options.behind ? 1 : -1))
      if aligned { ordered += 1 }
      surface.place(in: rect, window: id, options: options, reorder: !aligned)
      if surface.ocean.contents == nil { surface.ocean.contents = latest }
    }
  }
  func tick() {
    let now = ProcessInfo.processInfo.systemUptime
    let elapsed = min(0.25, now - last)
    last = now
    guard !sleeping else { return }
    CATransaction.begin()
    CATransaction.setDisableActions(true)
    defer { CATransaction.commit() }
    if now - lastScan > 0.115 {
      lastScan = now
      let inputs: [CGEventType] = [
        .keyDown, .flagsChanged, .mouseMoved, .leftMouseDown,
        .rightMouseDown, .otherMouseDown, .leftMouseDragged, .scrollWheel,
      ]
      if options.idle > 0
        && inputs.contains(where: {
          CGEventSource.secondsSinceLastEventType(.combinedSessionState, eventType: $0)
            < options.idle
        })
      {
        if !surfaces.isEmpty { removeAll() }
        return
      }
      scan()
    }
    guard !paused, !surfaces.isEmpty,
      surfaces.values.contains(where: { $0.occlusionState.contains(.visible) })
    else { return }
    time += elapsed * options.speed
    guard now - lastFrame >= 0.95 / options.fps else { return }
    lastFrame = now
    var pixels = Data(count: 320 * 144 * 4)
    let rendered = pixels.withUnsafeMutableBytes { b in
      vibes_render(
        b.bindMemory(to: UInt8.self).baseAddress, b.count, options.scene, time, !options.behind)
    }
    guard rendered, let provider = CGDataProvider(data: pixels as CFData),
      let image = CGImage(
        width: 320, height: 144, bitsPerComponent: 8, bitsPerPixel: 32,
        bytesPerRow: 1280, space: rgb,
        bitmapInfo: CGBitmapInfo(rawValue: CGImageAlphaInfo.premultipliedLast.rawValue),
        provider: provider, decode: nil,
        shouldInterpolate: true, intent: .defaultIntent)
    else { return }
    latest = image
    for surface in surfaces.values where surface.occlusionState.contains(.visible) {
      surface.ocean.contents = image
    }
    frames += 1
  }
}

func send(_ message: String) -> String? {
  guard let remote = CFMessagePortCreateRemote(nil, portName) else { return nil }
  var response: Unmanaged<CFData>?
  guard
    CFMessagePortSendRequest(
      remote, 1, Data(message.utf8) as CFData, 1, 2,
      CFRunLoopMode.defaultMode.rawValue, &response) == kCFMessagePortSuccess,
    let data = response?.takeRetainedValue()
  else { return nil }
  return String(data: data as Data, encoding: .utf8)
}
func fail(_ message: String) -> Never {
  FileHandle.standardError.write(Data(("terminal-vibes: " + message + "\n").utf8))
  exit(1)
}

var args = Array(CommandLine.arguments.dropFirst())
if args.first == "serve" {
  args.removeFirst()
  guard let options = Options(args) else { fail("invalid companion options") }
  let app = NSApplication.shared
  app.setActivationPolicy(.accessory)
  let ocean = Ocean(options)
  app.delegate = ocean
  withExtendedLifetime(ocean) { app.run() }
} else if let cmd = args.first, cmd == "stop" || cmd == "status" {
  print(send(cmd) ?? "Terminal Vibes is off.")
} else if Options(args) != nil {
  if let answer = send(args.joined(separator: " ")) {
    print(answer)
  } else {
    let child = Process()
    child.executableURL = URL(fileURLWithPath: CommandLine.arguments[0])
    child.arguments = ["serve"] + args
    child.standardInput = FileHandle.nullDevice
    child.standardOutput = FileHandle.nullDevice
    child.standardError = FileHandle.nullDevice
    try child.run()
    for _ in 0..<60 {
      Thread.sleep(forTimeInterval: 0.05)
      if let result = send("status") {
        print(result)
        exit(0)
      }
      if !child.isRunning { break }
    }
    fail("could not start the companion. Run from a logged-in macOS desktop.")
  }
} else {
  fail("use terminal-vibes --help")
}
