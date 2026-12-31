import UIKit
import WebKit
import AVFoundation

/// Grand Bird Learning for iPhone and iPad. The program lies inside the app; only links to bird pages use the internet.
@main
final class AppDelegate: UIResponder, UIApplicationDelegate {
    var window: UIWindow?
    func application(_ a: UIApplication, didFinishLaunchingWithOptions o: [UIApplication.LaunchOptionsKey: Any]?) -> Bool {
        try? AVAudioSession.sharedInstance().setCategory(.ambient)
        a.isIdleTimerDisabled = true
        let w = UIWindow(frame: UIScreen.main.bounds)
        w.rootViewController = PageController()
        w.makeKeyAndVisible()
        window = w
        return true
    }
}

/// gives the page its own files: gbf://app/...
final class Files: NSObject, WKURLSchemeHandler {
    static let types = ["html": "text/html; charset=utf-8", "bin": "application/octet-stream", "mp3": "audio/mpeg"]
    func webView(_ v: WKWebView, start t: WKURLSchemeTask) {
        guard let u = t.request.url, let www = Bundle.main.resourceURL?.appendingPathComponent("www") else { return }
        let f = www.appendingPathComponent(u.path).standardizedFileURL
        guard f.path.hasPrefix(www.standardizedFileURL.path), let d = try? Data(contentsOf: f) else {
            t.didReceive(HTTPURLResponse(url: u, statusCode: 404, httpVersion: "HTTP/1.1", headerFields: nil)!)
            t.didFinish()
            return
        }
        let h = ["Content-Type": Files.types[f.pathExtension] ?? "application/octet-stream", "Content-Length": String(d.count)]
        t.didReceive(HTTPURLResponse(url: u, statusCode: 200, httpVersion: "HTTP/1.1", headerFields: h)!)
        t.didReceive(d)
        t.didFinish()
    }
    func webView(_ v: WKWebView, stop t: WKURLSchemeTask) {}
}

final class PageController: UIViewController, WKNavigationDelegate, WKUIDelegate {
    var web: WKWebView!
    let green = UIColor(red: 207 / 255, green: 230 / 255, blue: 189 / 255, alpha: 1)
    override var prefersStatusBarHidden: Bool { true }
    override var prefersHomeIndicatorAutoHidden: Bool { true }
    override var preferredScreenEdgesDeferringSystemGestures: UIRectEdge { .all }
    override var supportedInterfaceOrientations: UIInterfaceOrientationMask { .landscape }
    override func viewDidLoad() {
        super.viewDidLoad()
        view.backgroundColor = green
        let c = WKWebViewConfiguration()
        c.setURLSchemeHandler(Files(), forURLScheme: "gbf")
        c.allowsInlineMediaPlayback = true
        c.mediaTypesRequiringUserActionForPlayback = []
        web = WKWebView(frame: view.bounds, configuration: c)
        web.autoresizingMask = [.flexibleWidth, .flexibleHeight]
        web.isOpaque = false
        web.backgroundColor = green
        web.scrollView.isScrollEnabled = false
        web.scrollView.contentInsetAdjustmentBehavior = .never
        web.navigationDelegate = self
        web.uiDelegate = self
        view.addSubview(web)
        web.load(URLRequest(url: URL(string: "gbf://app/grand-bird-learning.html")!))
    }
    func webView(_ v: WKWebView, createWebViewWith c: WKWebViewConfiguration, for a: WKNavigationAction, windowFeatures f: WKWindowFeatures) -> WKWebView? {
        if let u = a.request.url, u.scheme == "https" { UIApplication.shared.open(u) }
        return nil
    }
    func webView(_ v: WKWebView, decidePolicyFor a: WKNavigationAction, decisionHandler: @escaping (WKNavigationActionPolicy) -> Void) {
        let s = a.request.url?.scheme ?? ""
        decisionHandler(s == "gbf" || s == "blob" || s == "about" ? .allow : .cancel)
    }
    // iOS may end the page when memory is short: start it again, the program has saved
    func webViewWebContentProcessDidTerminate(_ v: WKWebView) { v.load(URLRequest(url: URL(string: "gbf://app/grand-bird-learning.html")!)) }
}
