package local.markhor.mobile.ask

import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.produceState

sealed interface Load<out T> {
    data object Loading : Load<Nothing>
    data class Ready<T>(val value: T) : Load<T>
    data class Failed(val message: String) : Load<Nothing>
}

@Composable
fun <T> rememberLoad(key: Any, fetch: suspend () -> Result<T>, describe: (Throwable) -> String): State<Load<T>> =
    produceState<Load<T>>(Load.Loading, key) {
        value = fetch().fold(
            onSuccess = { Load.Ready(it) },
            onFailure = { Load.Failed(describe(it)) },
        )
    }
