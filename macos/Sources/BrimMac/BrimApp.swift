import AppKit

@MainActor
public final class BrimAppDelegate: NSObject, NSApplicationDelegate {
    private var store: BrimStore?
    private var panelController: FloatingPanelController?
    private var menuBarController: MenuBarController?

    public func applicationDidFinishLaunching(_ notification: Notification) {
        let store = BrimStore()
        let panel = FloatingPanelController(
            store: store,
            onQuit: {
                NSApp.terminate(nil)
            }
        )
        let menuBar = MenuBarController(
            store: store,
            panelController: panel,
            onQuit: {
                NSApp.terminate(nil)
            }
        )

        self.store = store
        self.panelController = panel
        self.menuBarController = menuBar

        panel.showStartupSplash()

        Task {
            await store.bootstrap()
        }
    }

    public func applicationWillTerminate(_ notification: Notification) {
        menuBarController?.stop()
    }

    public func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool {
        false
    }
}

@main
public enum BrimApp {
    @MainActor
    public static func main() {
        let app = NSApplication.shared
        let delegate = BrimAppDelegate()
        app.delegate = delegate
        app.setActivationPolicy(.accessory)
        app.run()
    }
}
