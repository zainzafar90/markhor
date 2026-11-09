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

    /* a recovered choice, applied once its list arrives */
    private var wantedModel: String? = null
    private var wantedBranch: String? = null

    /* which scope each list and each wish belongs to */
    private var modelsScope: Any? = null
    private var branchesScope: Any? = null
    private var wantedModelsScope: Any? = null
    private var wantedBranchesScope: Any? = null

    val modelTitle: String get() = modelTitle(models, modelId)

    val branchTitle: String get() = branch ?: branches?.startsFrom ?: "Detached"

    val offersDefaultModel: Boolean get() = models.none { it.isDefault }

    fun isPicked(option: BranchOption): Boolean = option.name == (branch ?: branches?.startsFrom)

    fun recover(model: String?, base: String?, modelsScope: Any? = null, branchesScope: Any? = null) {
        wantedModel = model
        wantedBranch = base
        wantedModelsScope = modelsScope
        wantedBranchesScope = branchesScope
        applyWanted()
    }

    private fun applyWanted() {
        wantedModel?.takeIf { wanted -> modelsScope == wantedModelsScope && models.any { it.id == wanted && !it.isDefault } }?.let {
            modelId = it
            wantedModel = null
        }

        wantedBranch?.takeIf { wanted -> branchesScope == wantedBranchesScope && branches?.branches?.any { it.name == wanted } == true }?.let {
            branch = it.takeUnless { name -> name == branches?.startsFrom }
            wantedBranch = null
        }
    }

    fun pick(option: ModelOption) {
        wantedModel = null
        modelId = option.id.takeUnless { option.isDefault }
    }

    fun pickDefaultModel() {
        wantedModel = null
        modelId = null
    }

    fun pick(option: BranchOption) {
        wantedBranch = null
        branch = option.name.takeUnless { it == branches?.startsFrom }
    }

    fun resetModels(saved: List<ModelOption>, scope: Any? = null) {
        modelsScope = scope
        models = saved
        modelsUnavailable = false
        modelId = null
    }

    fun modelsFound(found: List<ModelOption>) {
        models = found.ifEmpty { models }

        if (modelId != null && models.none { it.id == modelId }) {
            modelId = null
        }

        applyWanted()
    }

    fun modelsFailed() {
        modelsUnavailable = models.isEmpty()
    }

    fun resetBranches(scope: Any? = null) {
        branchesScope = scope
        branches = null
        branch = null
    }

    fun branchesFound(found: BranchList?) {
        branches = found
        applyWanted()
    }
}
