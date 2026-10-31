package local.markhor.mobile.composer

import local.markhor.mobile.core.ComposerState
import local.markhor.mobile.core.SendMode
import local.markhor.mobile.core.SteerAvailability

/* run shown on screen; core refuses changes */
fun expectedRunId(state: ComposerState?, mode: SendMode): String? {
    if (state == null || !state.running) {
        return null
    }

    return when (mode) {
        SendMode.STEER -> (state.steer as? SteerAvailability.Ready)?.runId
        SendMode.QUEUE -> state.stopRunId
    }
}
