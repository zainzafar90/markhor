package local.markhor.mobile.newchat

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import local.markhor.mobile.core.BranchList
import local.markhor.mobile.core.BranchOption
import local.markhor.mobile.core.ModelOption

/* the model and branch the person picked */
class NewChatPicks {
    var models by mutableStateOf<List<ModelOption>>(emptyList())
        private set
    var modelsUnavailable by mutableStateOf(false)
        private set
    var branches by mutableStateOf<BranchList?>(null)
        private set

    /* null keeps the server's own choice */
    var modelId by mutableStateOf<String?>(null)
        private set
    var branch by mutableStateOf<String?>(null)
        private set

    val modelTitle: String get() = modelTitle(models, modelId)

    val branchTitle: String get() = branch ?: branches?.startsFrom ?: "Detached"

    val offersDefaultModel: Boolean get() = models.none { it.isDefault }

    fun isPicked(option: BranchOption): Boolean = option.name == (branch ?: branches?.startsFrom)

    fun pick(option: ModelOption) {
        modelId = option.id.takeUnless { option.isDefault }
    }

    fun pickDefaultModel() {
        modelId = null
    }

    fun pick(option: BranchOption) {
        branch = option.name.takeUnless { it == branches?.startsFrom }
    }

    fun resetModels(saved: List<ModelOption>) {
        models = saved
        modelsUnavailable = false
        modelId = null
    }

    fun modelsFound(found: List<ModelOption>) {
        models = found.ifEmpty { models }

        if (modelId != null && models.none { it.id == modelId }) {
            modelId = null
        }
    }

    fun modelsFailed() {
        modelsUnavailable = models.isEmpty()
    }

    fun resetBranches() {
        branches = null
        branch = null
    }

    fun branchesFound(found: BranchList?) {
        branches = found
    }
}
