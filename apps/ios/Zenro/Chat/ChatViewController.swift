import SafariServices
import UIKit

final class ChatViewController: UIViewController {
    let viewModel: ChatViewModel
    let model: AppModel
    let header = ChatHeaderView()
    var transcript: ChatTranscriptController!
    var composer: ComposerBar!
    let picker = ComposerAttachmentPicker()
    private let floor = UIView()
    private var bench: ChatScrollBenchmark?

    init(model: AppModel, conversationId: String) throws {
        self.model = model
        viewModel = try ChatViewModel(model: model, conversationId: conversationId)
        super.init(nibName: nil, bundle: nil)
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    override func viewDidLoad() {
        super.viewDidLoad()
        view.backgroundColor = .r4(\.ground)
        floor.backgroundColor = .r4(\.panel)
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
            chat.floor.backgroundColor = .r4(\.panel)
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

        if isMovingFromParent {
            viewModel.stopListening()
        }
    }

    func refreshAll() {
        header.show(viewModel.header, status: viewModel.status)
        refreshComposer()
    }

    func refreshComposer() {
        composer.show(viewModel.composer, staged: viewModel.staged, settings: viewModel.settings, models: viewModel.models, text: viewModel.text)
    }

    func toast(_ message: String) {
        ToastView.show(message, in: transcript.view)
    }

    private func bind() {
        viewModel.onRows = { [weak self] in self?.transcript.apply($0) }
        viewModel.onHeader = { [weak self] in
            guard let self else {
                return
            }

            header.show(viewModel.header, status: viewModel.status)
        }
        viewModel.onComposer = { [weak self] in self?.refreshComposer() }
        viewModel.onSettings = { [weak self] in self?.refreshComposer() }
        viewModel.onProblem = { [weak self] in self?.toast($0) }
        header.back.addAction(UIAction { [weak self] _ in self?.navigationController?.popViewController(animated: true) }, for: .touchUpInside)
        header.stop.addAction(UIAction { [weak self] _ in self?.confirmStop() }, for: .touchUpInside)
        picker.onPick = { [weak self] in self?.viewModel.attach($0) }
        picker.onProblem = { [weak self] in self?.toast($0) }
    }

    private func layout() {
        addChild(transcript)
        for subview in [floor, header, transcript.view!, composer!] {
            subview.translatesAutoresizingMaskIntoConstraints = false
            view.addSubview(subview)
        }

        transcript.didMove(toParent: self)
        NSLayoutConstraint.activate([
            header.topAnchor.constraint(equalTo: view.safeAreaLayoutGuide.topAnchor),
            header.leadingAnchor.constraint(equalTo: view.leadingAnchor),
            header.trailingAnchor.constraint(equalTo: view.trailingAnchor),
            transcript.view.topAnchor.constraint(equalTo: header.bottomAnchor),
            transcript.view.leadingAnchor.constraint(equalTo: view.leadingAnchor),
            transcript.view.trailingAnchor.constraint(equalTo: view.trailingAnchor),
            transcript.view.bottomAnchor.constraint(equalTo: composer.topAnchor),
            composer.leadingAnchor.constraint(equalTo: view.leadingAnchor),
            composer.trailingAnchor.constraint(equalTo: view.trailingAnchor),
            composer.bottomAnchor.constraint(equalTo: view.keyboardLayoutGuide.topAnchor),
            floor.topAnchor.constraint(equalTo: composer.bottomAnchor),
            floor.bottomAnchor.constraint(equalTo: view.bottomAnchor),
            floor.leadingAnchor.constraint(equalTo: view.leadingAnchor),
            floor.trailingAnchor.constraint(equalTo: view.trailingAnchor),
        ])
    }
}
