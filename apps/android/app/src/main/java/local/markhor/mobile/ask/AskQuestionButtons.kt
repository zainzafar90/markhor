package local.markhor.mobile.ask

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import local.markhor.mobile.design.ButtonKind
import local.markhor.mobile.design.ZButton

/* Skip is always here; Answer needs the loaded detail and a pick */
@Composable
fun QuestionButtons(
    sender: QuestionSender,
    canSkip: Boolean,
    canAnswer: Boolean,
    failed: Boolean,
    onRetry: () -> Unit,
    onSkip: () -> Unit,
    onAnswer: () -> Unit,
) {
    Column(
        Modifier.padding(horizontal = 20.dp, vertical = 16.dp).navigationBarsPadding(),
        verticalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        QuestionError(sender.error)

        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
            ZButton("Skip", ButtonKind.Secondary, onSkip, Modifier.weight(1f), enabled = canSkip && !sender.busy)

            if (failed) {
                ZButton("Retry", ButtonKind.Primary, onRetry, Modifier.weight(1f), enabled = !sender.busy)
            } else {
                ZButton("Answer", ButtonKind.Primary, onAnswer, Modifier.weight(1f), enabled = canAnswer && !sender.busy)
            }
        }
    }
}
