package local.markhor.mobile.newchat

import local.markhor.mobile.chat.isSelected
import local.markhor.mobile.core.BranchList
import local.markhor.mobile.core.BranchOption
import local.markhor.mobile.core.ModelOption

/* null picked keeps the server's own choice */
fun isPickedModel(option: ModelOption, picked: String?): Boolean = isSelected(option, picked ?: "")

fun modelTitle(models: List<ModelOption>, picked: String?): String =
    models.firstOrNull { isPickedModel(it, picked) }?.label ?: "Default"

/* a lone non-default still differs from Default */
fun offersModels(models: List<ModelOption>): Boolean = models.size > 1 || models.firstOrNull()?.isDefault == false

fun offersBranches(list: BranchList?): Boolean = list?.branches?.any { it.name != list.startsFrom } == true

/* a local `origin/x` hides the remote one */
fun menuBranches(branches: List<BranchOption>): List<BranchOption> =
    branches.filter { option -> !option.isRemote || branches.none { it.name == option.name && !it.isRemote } }
