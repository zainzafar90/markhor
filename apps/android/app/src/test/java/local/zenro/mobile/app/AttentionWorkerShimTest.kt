package local.zenro.mobile.app

import android.content.Context
import androidx.work.CoroutineWorker
import androidx.work.WorkerParameters
import org.junit.Assert.assertTrue
import org.junit.Test

class AttentionWorkerShimTest {
    @Test
    fun theOldWorkerClassNameStillLoadsAsAWorker() {
        val old = Class.forName("local.zenro.mobile.app.AttentionWorker")

        assertTrue(CoroutineWorker::class.java.isAssignableFrom(old))
        old.getConstructor(Context::class.java, WorkerParameters::class.java)
    }
}
