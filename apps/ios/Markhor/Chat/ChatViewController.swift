import SafariServices
import UIKit

final class ChatViewController: UIViewController {
    let viewModel: ChatViewModel
    let model: AppModel
    let header = ChatHeaderView()
    var transcript: ChatTranscriptController!
    var composer: ComposerBar!
    let picker = ComposerAttachmentPicker()
    let artifacts = ChatArtifactsModel()
    private var bench: ChatScrollBenchmark?
    private var wasUpdating = false
    weak var stopAlert: UIAlertController?
    weak var tasksModel: ChatBackgroundTasksModel?
    private var shownTasks: [TaskLine] = []
    private var shownTotal: UInt32 = 0

    let showsBack: Bool

    init(model: AppModel, serverId: String, conversationId: String, showsBack: Bool = true) throws {
        self.model = model
        self.showsBack = showsBack
        viewModel = try ChatViewModel(model: model, serverId: serverId, conversationId: conversationId)
        super.init(nibName: nil, bundle: nil)
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    override func viewDidLoad() {
        super.viewDidLoad()
        view.backgroundColor = .r4(\.ground)
        transcript = ChatTranscriptController(viewModel: viewModel, actions: rowActions())
        composer = ComposerBar(actions: composerActions())
        layout()
        bind()
        viewModel.start()
        refreshAll()

        if model.options.bench {
            bench = ChatScrollBenchmark(transcript: transcript)
            DispatchQueue.main.asyncAfter(deadline: .now() + 2) { [weak self] in self?.bench?.start() }
        }

        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (chat: ChatViewController, _) in
            chat.view.backgroundColor = .r4(\.ground)
        }
    }

    override func viewWillAppear(_ animated: Bool) {
        super.viewWillAppear(animated)
        navigationController?.setNavigationBarHidden(true, animated: false)
    }

    override func viewDidDisappear(_ animated: Bool) {
        super.viewDidDisappear(animated)
        viewModel.flushDraft()
        composer.stopDictation()

        if isMovingFromParent {
            shutDown()
        }
    }

    /* one live chat at a time */
    func shutDown() {
        SpeechReader.shared.stop()
        viewModel.stopListening()
    }

    func refreshAll() {
        header.show(viewModel.header, status: viewModel.status)
        refreshComposer()
        refreshArtifacts()
    }

    private func refreshTasks() {
        let current = viewModel.header

        guard current.backgroundTasks != shownTasks || current.backgroundTotal != shownTotal else {
            return
        }

        shownTasks = current.backgroundTasks
        shownTotal = current.backgroundTotal
        tasksModel?.tasks = current.backgroundTasks
        tasksModel?.total = Int(current.backgroundTotal)
        transcript.refreshBackgroundLine()
    }

    private func refreshWait() {
        let before = viewModel.waitClock.state

        viewModel.waitClock.observe(viewModel.composer.wait)

        let after = viewModel.waitClock.state

        guard before != after else {
            return
        }

        transcript.refreshBackgroundLine()

        if before == .none, after != .none, after != .queued {
            UIAccessibility.post(notification: .announcement, argument: "Waiting for the agent")
        }
    }

    func refreshComposer() {
        refreshWait()
        transcript.setJump(working: viewModel.composer.running)
        closeStopAlertIfRunEnded()
        composer.show(viewModel.composer, staged: viewModel.staged, settings: viewModel.settings, text: viewModel.text, quickAllowed: quickAllowed, notice: viewModel.composer.blockedReason ?? viewModel.core.draftProblem().map { _ in "Drafts are not being saved on this phone." })
    }

    private var quickAllowed: Bool {
        guard let key = viewModel.store.keys.last, case .runEnd(let kind, _)? = viewModel.store.row(key)?.body else {
            return false
        }

        return !viewModel.composer.running && kind != .failed && viewModel.status != .needsYou
    }

    func toast(_ message: String) {
        ToastView.show(message, in: transcript.view)
    }

    @objc private func dismissKeyboard() {
        view.endEditing(true)
    }

    private func bind() {
        viewModel.onRows = { [weak self] in
            self?.transcript.apply($0)
            self?.refreshArtifacts()
            self?.refreshComposer()
        }
        viewModel.onHeader = { [weak self] in
            guard let self else {
                return
            }

            header.show(viewModel.header, status: viewModel.status)
            refreshTasks()

            if viewModel.header.updating != wasUpdating {
                wasUpdating = viewModel.header.updating
                transcript.reconfigureAsks()
            }
        }
        viewModel.onComposer = { [weak self] in self?.refreshComposer() }
        viewModel.onSettings = { [weak self] in self?.refreshComposer() }
        viewModel.onProblem = { [weak self] in self?.toast($0) }
        let tap = UITapGestureRecognizer(target: self, action: #selector(dismissKeyboard))

        tap.cancelsTouchesInView = false
        transcript.view.addGestureRecognizer(tap)
        header.back.isHidden = !showsBack
        header.back.addAction(UIAction { [weak self] _ in self?.navigationController?.popViewController(animated: true) }, for: .touchUpInside)
        header.changes.addAction(UIAction { [weak self] _ in self?.showDiff() }, for: .touchUpInside)
        header.files.addAction(UIAction { [weak self] _ in self?.showFiles() }, for: .touchUpInside)
        composer.artifacts.addAction(UIAction { [weak self] _ in self?.showArtifacts() }, for: .touchUpInside)
        picker.onPick = { [weak self] in self?.viewModel.attach($0) }
        picker.onProblem = { [weak self] in self?.toast($0) }
    }

    private func layout() {
        addChild(transcript)
        for subview in [header, transcript.view!, composer!] {
            subview.translatesAutoresizingMaskIntoConstraints = false
            view.addSubview(subview)
        }

        transcript.didMove(toParent: self)
        NSLayoutConstraint.activate([
            header.topAnchor.constraint(equalTo: view.safeAreaLayoutGuide.topAnchor),
            header.leadingAnchor.constraint(equalTo: view.safeAreaLayoutGuide.leadingAnchor),
            header.trailingAnchor.constraint(equalTo: view.safeAreaLayoutGuide.trailingAnchor),
            transcript.view.topAnchor.constraint(equalTo: header.bottomAnchor),
            transcript.view.leadingAnchor.constraint(equalTo: view.safeAreaLayoutGuide.leadingAnchor),
            transcript.view.trailingAnchor.constraint(equalTo: view.safeAreaLayoutGuide.trailingAnchor),
            transcript.view.bottomAnchor.constraint(equalTo: composer.topAnchor),
            composer.leadingAnchor.constraint(equalTo: view.safeAreaLayoutGuide.leadingAnchor),
            composer.trailingAnchor.constraint(equalTo: view.safeAreaLayoutGuide.trailingAnchor),
            composer.bottomAnchor.constraint(equalTo: view.keyboardLayoutGuide.topAnchor),
        ])
    }
}
