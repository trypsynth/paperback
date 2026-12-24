import UIKit
import WebKit

/// One formula on its own, drawn as math, which VoiceOver can move through piece by piece.
@MainActor
final class FormulaViewController: UIViewController {
	private let page: String
	private let webView = WKWebView()

	init(page: String) {
		self.page = page
		super.init(nibName: nil, bundle: nil)
	}

	required init?(coder: NSCoder) { fatalError("not used") }

	override func loadView() {
		view = webView
	}

	override func viewDidLoad() {
		super.viewDidLoad()
		// TRANSLATORS: Title of the screen showing one formula on its own, drawn as math
		title = t("Formula View")
		navigationItem.rightBarButtonItem = UIBarButtonItem(
			systemItem: .done, primaryAction: UIAction { [weak self] _ in self?.dismiss(animated: true) })
		webView.isOpaque = false
		webView.backgroundColor = .systemBackground
		webView.loadHTMLString(page, baseURL: nil)
	}

	override func accessibilityPerformEscape() -> Bool {
		dismiss(animated: true)
		return true
	}
}
