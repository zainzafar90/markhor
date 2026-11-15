import SwiftUI

struct SettingsSheet: View {
    @ObservedObject var model: AppModel
    let close: () -> Void
    let addServer: () -> Void
    @State private var theme = R4Theme.theme
    @State private var roundness = R4Theme.roundness
    @State private var haptics = Haptics.enabled
    @State private var textSize = ChatTextSize.current
    @State private var codeFont = ChatCodeFont.current
    @State private var toolDisplay = ChatToolDisplay.current
    @State private var diffColours = DiffColours.current
    @State private var shelveAfter = ShelfPrefs.after
    @State private var keepOpenPrs = ShelfPrefs.keepOpenPrs
    @State private var idleMode = IdleMode.onReturn

    var body: some View {
        NavigationStack {
            ScrollView {
                VStack(alignment: .leading, spacing: 20) {
                    header
                    group("Appearance") {
                        picker("Theme", ThemeChoice.allCases, $theme, title: \.title)
                        RowDivider()
                        picker("Chat text size", ChatTextSize.allCases, $textSize, title: \.title)
                        RowDivider()
                        picker("Code font", ChatCodeFont.allCases, $codeFont, title: \.title)
                        RowDivider()
                        picker("Tool calls", ChatToolDisplay.allCases, $toolDisplay, title: \.title)
                        RowDivider()
                        picker("Diff colours", DiffColours.allCases, $diffColours, title: \.title)
                        RowDivider()
                        picker("Roundness", RoundnessChoice.allCases, $roundness, title: \.title)
                        RowDivider()
                        Toggle("Haptics", isOn: $haptics).tint(Color.r4(\.text)).padding(14)
                    }
                    group("Shelf") {
                        picker("Shelve chats after", ShelveAfter.allCases, $shelveAfter, title: \.title)
                        RowDivider()
                        Toggle("Keep chats with open PRs on the Deck", isOn: $keepOpenPrs)
                            .tint(Color.r4(\.text)).padding(14)
                    }
                    group("Server settings") {
                        picker("Compact idle chats", IdleMode.allCases, $idleMode, title: \.title)
                    }
                    group("Servers") {
                        SettingsServersSection(model: model, add: addServer)
                        RowDivider()
                        SettingsRow(label: "This phone", value: UIDevice.current.name)
                    }
                    group("Storage") {
                        SettingsStorageSection()
                    }
                    group("About") {
                        SettingsRow(label: "App", value: appVersion)
                        RowDivider()
                        SettingsRow(label: "Build", value: buildCommit)
                        RowDivider()
                        SettingsRow(label: "Core", value: coreVersion())
                        RowDivider()
                        SettingsSupportRows(app: appVersion)
                        RowDivider()
                        NavigationLink { LicencesView() } label: {
                            HStack {
                                Text("Licences").font(.r4(16))
                                Spacer()
                                Image.lucide(.chevronRight).resizable().frame(width: 14, height: 14)
                            }
                            .padding(14)
                            .foregroundStyle(Color.r4(\.text))
                        }
                    }
                }
                .padding(16)
            }
            .background(Color.r4(\.ground).ignoresSafeArea())
            .toolbar(.hidden, for: .navigationBar)
        }
        .onChange(of: theme) { _, value in R4Theme.theme = value }
        .onChange(of: roundness) { _, value in R4Theme.roundness = value }
        .onChange(of: textSize) { _, value in ChatTextSize.current = value }
        .onChange(of: codeFont) { _, value in ChatCodeFont.current = value }
        .onChange(of: toolDisplay) { _, value in ChatToolDisplay.current = value }
        .onChange(of: diffColours) { _, value in DiffColours.current = value }
        .onChange(of: haptics) { _, value in Haptics.enabled = value }
        .onChange(of: shelveAfter) { _, _ in saveShelf() }
        .onChange(of: keepOpenPrs) { _, _ in saveShelf() }
        .onChange(of: idleMode) { _, value in saveIdleMode(value) }
        .task { await loadShared() }
    }

    /* the server holds these for every device; this phone shows its copy first */
    private func loadShared() async {
        await model.settleSharedSettings()
        shelveAfter = ShelfPrefs.after
        keepOpenPrs = ShelfPrefs.keepOpenPrs

        if let id = model.servers.first?.id, let mode = await model.idleMode(of: id) {
            idleMode = mode
        }
    }

    private func saveShelf() {
        guard shelveAfter != ShelfPrefs.after || keepOpenPrs != ShelfPrefs.keepOpenPrs else {
            return
        }

        Task {
            if let problem = await model.saveShelf(after: shelveAfter, keepOpenPrs: keepOpenPrs) {
                model.show(notice: problem)
            }

            shelveAfter = ShelfPrefs.after
            keepOpenPrs = ShelfPrefs.keepOpenPrs
        }
    }

    private func saveIdleMode(_ value: IdleMode) {
        guard value != model.idleModes[model.servers.first?.id ?? ""] else {
            return
        }

        Task {
            if let problem = await model.saveIdleMode(value) {
                model.show(notice: problem)
            }

            idleMode = model.idleModes[model.servers.first?.id ?? ""] ?? .onReturn
        }
    }

    private var header: some View {
        HStack {
            Text("Settings").font(.r4(24, .semibold)).foregroundStyle(Color.r4(\.text))
            Spacer()
            R4HeaderButton(title: "Done", action: close)
        }
        .padding(.top, 12)
    }

    private var buildCommit: String {
        let commit = Bundle.main.object(forInfoDictionaryKey: "MarkhorCommit") as? String ?? ""

        return commit.isEmpty ? "Local" : commit
    }

    private var appVersion: String {
        Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String ?? "0"
    }

    private func group<Content: View>(_ title: String, @ViewBuilder _ content: () -> Content) -> some View {
        VStack(alignment: .leading, spacing: 8) {
            Text(title).font(.r4(13, .semibold)).foregroundStyle(Color.r4(\.muted))
            VStack(spacing: 0, content: content).r4Panel()
        }
    }

    private func picker<Value: Hashable>(
        _ label: String, _ options: [Value], _ selection: Binding<Value>, title: KeyPath<Value, String>
    ) -> some View {
        HStack {
            Text(label).font(.r4(16)).foregroundStyle(Color.r4(\.text))
            Spacer()
            Picker(label, selection: selection) {
                ForEach(options, id: \.self) { Text($0[keyPath: title]).tag($0) }
            }
            .pickerStyle(.menu)
            .tint(Color.r4(\.muted))
        }
        .padding(.horizontal, 14)
        .padding(.vertical, 6)
    }
}
