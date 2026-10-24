import sqlite3
from contextlib import closing

FIXTURES = {'F1', 'F2', 'F3'}
ASSETS = {'code', 'diff', 'single-line', 'output'}


def connection(root, fixture):
    if fixture not in FIXTURES:
        raise ValueError('Unknown fixture')
    db = sqlite3.connect(f'file:{root / (fixture + ".sqlite")}?mode=ro', uri=True)
    db.row_factory = sqlite3.Row
    return db


def page(root, fixture, before):
    if before is not None and (not isinstance(before, int) or isinstance(before, bool) or before < 0 or before > 2**63-1):
        raise ValueError('Invalid cursor')
    with closing(connection(root, fixture)) as db:
        total = db.execute('SELECT max(seq)+1 FROM blocks').fetchone()[0]
        cursor = total if before is None else before
        rows = db.execute('SELECT * FROM blocks WHERE seq < ? ORDER BY seq DESC LIMIT 100',
                          (cursor,)).fetchall()
        blocks = [{**dict(row), 'id': f'{fixture}:{row["seq"]}'} for row in reversed(rows)]
        first = blocks[0]['seq'] if blocks else 0
        return {'fixture': fixture, 'blocks': blocks, 'before': first if first else None,
                'totalBlocks': total}


def lines(root, fixture, asset, start):
    if asset not in ASSETS or asset == 'output' or not isinstance(start, int) or isinstance(start, bool) or start < 0 or start > 2**63-1:
        raise ValueError('Invalid asset range')
    with closing(connection(root, fixture)) as db:
        rows = db.execute('SELECT seq,substr(text,1,512) AS text FROM content_lines '
                          'WHERE asset=? AND seq>=? ORDER BY seq LIMIT 40',
                          (asset, start)).fetchall()
        return {'lines': [dict(row) for row in rows], 'previewLimit': 512}


def full_asset(root, fixture, asset):
    if asset not in ASSETS:
        raise ValueError('Unknown asset')
    if asset == 'output':
        return root / 'output.txt'
    with closing(connection(root, fixture)) as db:
        return '\n'.join(row[0] for row in db.execute(
            'SELECT text FROM content_lines WHERE asset=? ORDER BY seq', (asset,)))
