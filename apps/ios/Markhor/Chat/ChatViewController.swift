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
    weak var pagePlayer: PageViewController?
    private var bench: ChatScrollBenchmark?
    private var wasUpdating = false
    weak var stopAlert: UIAlertController?
    weak var tasksModel: ChatBackgroundTasksModel?
    private var shownTasks: [TaskLine] = []
    private var shownTotal: UInt32 = 0
    private var shownRunning: UInt32 = 0
    private var shownWakeup: UInt64?
    var statusScrim: GlassScrim?
    var bottomFloor: UIView?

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
        layoutChrome()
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

    override func viewDidLayoutSubviews() {
        super.viewDidLayoutSubviews()
        syncInsets()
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

        guard current.backgroundTasks != shownTasks || current.backgroundTotal != shownTotal || current.wakeupAt != shownWakeup || current.backgroundRunning != shownRunning else {
            return
        }

        shownTasks = current.backgroundTasks
        shownTotal = current.backgroundTotal
        shownWakeup = current.wakeupAt
        shownRunning = current.backgroundRunning
        tasksModel?.wakeup = current.wakeupAt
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
        transcript.refreshReplyActions()
        closeStopAlertIfRunEnded()
        composer.show(viewModel.composer, staged: viewModel.staged, settings: viewModel.settings, text: viewModel.text, quickAllowed: quickAllowed, notice: viewModel.composer.blockedReason ?? viewModel.core.draftProblem().map { _ in "Drafts are not being saved on this phone." }, cacheNotice: viewModel.cacheNoticeView())
    }

    private var quickAllowed: Bool {
        guard let key = viewModel.store.keys.last, case .runEnd(let kind, _)? = viewModel.store.row(key)?.body else {
            return false
        }

        return !viewModel.composer.running && kind != .failed && viewModel.status != .needsYou
    }

    func toast(_ message: String) {
        ToastView.show(message, in: transcript.view, lift: transcript.bottomDistance)
    }

    @objc private func dismissKeyboard() {
        view.endEditing(true)
    }

    private func bind() {
        viewModel.onRows = { [weak self] in
            self?.transcript.apply($0)
            self?.refreshArtifacts()
            self?.refreshPage()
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
        header.showsBack = showsBack
        header.back.addAction(UIAction { [weak self] _ in self?.navigationController?.popViewController(animated: true) }, for: .touchUpInside)
        header.onChanges = { [weak self] in self?.showDiff() }
        header.onFiles = { [weak self] in self?.showFiles() }
        composer.artifacts.addAction(UIAction { [weak self] _ in self?.showArtifacts() }, for: .touchUpInside)
        picker.onPick = { [weak self] in self?.viewModel.attach($0) }
        picker.onProblem = { [weak self] in self?.toast($0) }
    }
}
