import AppKit
import WebKit

final class AppDelegate: NSObject, NSApplicationDelegate, NSWindowDelegate, WKNavigationDelegate, WKDownloadDelegate, WKScriptMessageHandler {
    private var window: NSWindow!
    private var webView: WKWebView!
    private var monitor: Process?
    private let port = 18787
    private var attempts = 0
    private var quitMenuItem: NSMenuItem!
    private var windowMenuItem: NSMenuItem!
    private var closeMenuItem: NSMenuItem!

    func applicationDidFinishLaunching(_ notification: Notification) {
        do {
            let menu = NSMenu()
            let appItem = NSMenuItem()
            menu.addItem(appItem)
            let appMenu = NSMenu()
            quitMenuItem = appMenu.addItem(withTitle: "Encerrar Monitor do Nobreak", action: #selector(NSApplication.terminate(_:)), keyEquivalent: "q")
            appItem.submenu = appMenu
            let windowItem = NSMenuItem()
            windowMenuItem = windowItem
            menu.addItem(windowItem)
            let windowMenu = NSMenu(title: "Janela")
            closeMenuItem = windowMenu.addItem(withTitle: "Fechar", action: #selector(NSWindow.performClose(_:)), keyEquivalent: "w")
            windowItem.submenu = windowMenu
            NSApplication.shared.mainMenu = menu
            let directory = try FileManager.default.url(for: .applicationSupportDirectory, in: .userDomainMask, appropriateFor: nil, create: true).appendingPathComponent("SMS UPS Monitor", isDirectory: true)
            try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
            let database = directory.appendingPathComponent("historico.sqlite3")
            let executable = Bundle.main.bundleURL.appendingPathComponent("Contents/MacOS/sms-ups-monitor")
            let process = Process()
            process.executableURL = executable
            process.arguments = ["serve", "--port", String(port), "--db", database.path]
            process.standardOutput = FileHandle.nullDevice
            process.standardError = FileHandle.nullDevice
            try process.run()
            monitor = process
            window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 1080, height: 780), styleMask: [.titled, .closable, .miniaturizable, .resizable], backing: .buffered, defer: false)
            window.title = "Monitor do nobreak"
            window.center()
            window.delegate = self
            let configuration = WKWebViewConfiguration()
            configuration.userContentController.add(self, name: "language")
            webView = WKWebView(frame: window.contentView!.bounds, configuration: configuration)
            webView.navigationDelegate = self
            window.contentView = webView
            window.makeKeyAndOrderFront(nil)
            NSApplication.shared.activate(ignoringOtherApps: true)
            waitForServer()
        } catch {
            showError("Não foi possível iniciar o monitor: \(error.localizedDescription)")
        }
    }

    func userContentController(_ userContentController: WKUserContentController, didReceive message: WKScriptMessage) {
        guard message.name == "language", let language = message.body as? String else { return }
        let english = language == "en-US"
        window.title = english ? "UPS Monitor" : "Monitor do nobreak"
        quitMenuItem.title = english ? "Quit UPS Monitor" : "Encerrar Monitor do Nobreak"
        windowMenuItem.title = english ? "Window" : "Janela"
        closeMenuItem.title = english ? "Close" : "Fechar"
    }

    private func waitForServer() {
        guard let monitor, monitor.isRunning else {
            showError("O monitor não conseguiu iniciar. Verifique se a porta 18787 está disponível.")
            return
        }
        let url = URL(string: "http://127.0.0.1:\(port)/api/measurements")!
        URLSession.shared.dataTask(with: url) { [weak self] _, response, _ in
            DispatchQueue.main.async {
                guard let self else { return }
                if (response as? HTTPURLResponse)?.statusCode == 200 {
                    self.webView.load(URLRequest(url: URL(string: "http://127.0.0.1:\(self.port)/")!, cachePolicy: .reloadIgnoringLocalCacheData))
                } else if self.attempts < 40 {
                    self.attempts += 1
                    DispatchQueue.main.asyncAfter(deadline: .now() + 0.15) { self.waitForServer() }
                } else {
                    self.showError("O painel não respondeu ao iniciar.")
                }
            }
        }.resume()
    }

    func webView(_ webView: WKWebView, decidePolicyFor action: WKNavigationAction, decisionHandler: @escaping (WKNavigationActionPolicy) -> Void) {
        if action.request.url?.path == "/api/export.csv" {
            decisionHandler(.download)
        } else { decisionHandler(.allow) }
    }
    func webView(_ webView: WKWebView, navigationAction: WKNavigationAction, didBecome download: WKDownload) { download.delegate = self }
    func download(_ download: WKDownload, decideDestinationUsing response: URLResponse, suggestedFilename: String, completionHandler: @escaping (URL?) -> Void) {
        let panel = NSSavePanel()
        panel.nameFieldStringValue = suggestedFilename
        panel.begin { result in completionHandler(result == .OK ? panel.url : nil) }
    }
    func windowWillClose(_ notification: Notification) { NSApplication.shared.terminate(nil) }
    func applicationWillTerminate(_ notification: Notification) {
        if let monitor, monitor.isRunning { monitor.terminate(); monitor.waitUntilExit() }
    }
    private func showError(_ message: String) {
        let alert = NSAlert()
        alert.messageText = "Monitor do nobreak"
        alert.informativeText = message
        alert.runModal()
        NSApplication.shared.terminate(nil)
    }
}

let app = NSApplication.shared
let delegate = AppDelegate()
app.delegate = delegate
app.setActivationPolicy(.regular)
app.run()
