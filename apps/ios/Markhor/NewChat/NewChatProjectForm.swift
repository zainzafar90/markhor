import SwiftUI

struct NewChatProjectForm: View {
    @StateObject var model: NewChatProjectModel
    let done: (ProjectOption) -> Void
    @Environment(\.dismiss) private var dismiss

    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            header
            Picker("How to add the project", selection: $model.kind) {
                ForEach(NewProjectKind.allCases, id: \.self) { Text($0.rawValue).tag($0) }
            }
            .pickerStyle(.segmented)
            .accessibilityIdentifier("new-project-kind")
            if model.kind == .clone {
                field("owner/repo or repository URL", text: $model.url, id: "new-project-url")
            }
            field(model.kind == .clone ? "Folder name (optional)" : "Folder name", text: $model.name, id: "new-project-name")
            if model.kind == .clone {
                field("Parent folder (optional)", text: $model.parent, id: "new-project-parent")
            }
            Text(hint).font(.r4(13)).foregroundStyle(Color.r4(\.muted)).padding(.leading, 4)
            if let error = model.error {
                Text(error).font(.r4(14)).foregroundStyle(Color.r4(\.failed)).accessibilityIdentifier("new-project-error")
            }
            Button(model.buttonTitle) { Task { await submit() } }
                .buttonStyle(R4ButtonStyle(kind: .primary))
                .disabled(!model.canSubmit)
                .accessibilityIdentifier("new-project-submit")
            if model.kind == .clone {
                cloneStatus
            }
            Spacer(minLength: 0)
        }
        .padding(.horizontal, 12)
        .padding(.top, 16)
        .padding(.bottom, 8)
        .background(Color.r4(\.ground).ignoresSafeArea())
        .toolbar(.hidden, for: .navigationBar)
    }

    private var cloneStatus: some View {
        HStack {
            Text(model.progress).font(.r4(13)).foregroundStyle(Color.r4(\.muted)).lineLimit(1)
                .padding(.leading, 4)
                .accessibilityIdentifier("new-project-progress")
            Spacer(minLength: 8)
            Button("Cancel") { Task { await model.cancel() } }
                .font(.r4(15, .semibold))
                .foregroundStyle(Color.r4(\.text))
                .frame(minWidth: 64, minHeight: 44)
                .opacity(model.working ? 1 : 0)
                .disabled(!model.working)
                .accessibilityIdentifier("new-project-cancel")
        }
        .frame(minHeight: 44)
    }

    private var hint: String {
        model.kind == .clone
            ? "Use owner/repo, or an https://, ssh:// or user@host:path address. The parent folder is a full path on the Mac; empty uses your projects folder."
            : "Makes a folder in your projects folder with git and an empty first commit."
    }

    private var header: some View {
        HStack {
            Button {
                dismiss()
            } label: {
                Image.lucide(.arrowLeft).resizable().frame(width: 18, height: 18).frame(width: 44, height: 44)
            }
            .accessibilityLabel("Back")
            Text("New project").font(.r4(20, .semibold)).lineLimit(1)
            Spacer()
        }
        .foregroundStyle(Color.r4(\.text))
    }

    private func field(_ title: String, text: Binding<String>, id: String) -> some View {
        TextField(title, text: text)
            .font(.r4(16))
            .foregroundStyle(Color.r4(\.text))
            .autocorrectionDisabled()
            .textInputAutocapitalization(.never)
            .keyboardType(.URL)
            .padding(12)
            .r4Panel()
            .accessibilityIdentifier(id)
    }

    private func submit() async {
        if let project = await model.submit() {
            Haptics.tick()
            done(project)
        }
    }
}
