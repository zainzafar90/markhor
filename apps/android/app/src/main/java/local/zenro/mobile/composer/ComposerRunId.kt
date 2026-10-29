package local.zenro.mobile.composer

import local.zenro.mobile.core.ComposerState
import local.zenro.mobile.core.SendMode
import local.zenro.mobile.core.SteerAvailability

/* the run the screen showed, so the core can refuse a changed run */
fun expectedRunId(state: ComposerState?, mode: SendMode): String? {
    if (state == null || !state.running) {
        return null
    }

    return when (mode) {
        SendMode.STEER -> (state.steer as? SteerAvailability.Ready)?.runId
        SendMode.QUEUE -> state.stopRunId
    }
}
