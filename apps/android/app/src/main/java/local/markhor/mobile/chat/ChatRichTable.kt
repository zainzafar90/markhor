package local.markhor.mobile.chat

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import local.markhor.mobile.core.ColumnAlign
import local.markhor.mobile.core.RichBlock
import local.markhor.mobile.core.TableCell
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.TextKind

private val CellWidth = 140.dp

@Composable
fun RichTable(table: RichBlock.Table) {
    val colors = Design.colors

    Column(Modifier.horizontalScroll(rememberScrollState()).border(1.dp, colors.line)) {
        TableRow(table.header, table.aligns, header = true)
        table.rows.forEach { TableRow(it, table.aligns, header = false) }
    }
}

@Composable
private fun TableRow(cells: List<TableCell>, aligns: List<ColumnAlign>, header: Boolean) {
    val colors = Design.colors

    Row(Modifier.background(if (header) colors.raised else colors.panel)) {
        cells.forEachIndexed { index, cell ->
            Row(
                Modifier.width(CellWidth).border(0.5.dp, colors.line).padding(horizontal = 10.dp, vertical = 8.dp),
                horizontalArrangement = rowAlign(aligns.getOrNull(index)),
                verticalAlignment = Alignment.Top,
            ) {
                RichText(cell.spans, if (header) TextKind.MetaStrong else TextKind.Meta, colors.text)
            }
        }
    }
}

private fun rowAlign(align: ColumnAlign?) = when (align) {
    ColumnAlign.CENTER -> androidx.compose.foundation.layout.Arrangement.Center
    ColumnAlign.END -> androidx.compose.foundation.layout.Arrangement.End
    else -> androidx.compose.foundation.layout.Arrangement.Start
}
