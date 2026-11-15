import UIKit

struct ChatRowActions {
    var link: (URL) -> Void
    var tool: (ToolLine) -> Void
    var ask: (ChatRow) -> Void
    var resolve: (String, SendResolution) -> Void
    var fork: (String) -> Void
    var toggleReasoning: (String) -> Void
    var toggleToolGroup: (String) -> Void
    var updating: () -> Bool
    var thumbnail: (String) async -> UIImage?
    var openImage: (AttachmentView) -> Void
    var cachedThumbnail: (String) -> UIImage?
    var retryUpload: (String) -> Void
    var cancelWaiting: (String) -> Void
    var openTasks: () -> Void
    var projectThumbnail: (String) async -> UIImage?
    var openProjectImage: (String, String) -> Void
    var openProjectFile: (String) -> Void
    var openPage: (String) -> Void
    var pageKey: (String) -> String
}
