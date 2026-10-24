import argparse
import hashlib
import json
import sqlite3
from pathlib import Path

from history_content import asset_lines, message

SCHEMA = '''
CREATE TABLE messages(seq INTEGER PRIMARY KEY, role TEXT NOT NULL);
CREATE TABLE blocks(seq INTEGER PRIMARY KEY, message_id INTEGER, kind TEXT,
                    text TEXT, asset TEXT, line_count INTEGER);
CREATE TABLE events(seq INTEGER PRIMARY KEY, message_id INTEGER, native_type TEXT);
CREATE TABLE content_lines(asset TEXT, seq INTEGER, text TEXT,
                           PRIMARY KEY(asset,seq)) WITHOUT ROWID;
'''


def add_message(db, seed, number, asset=None):
    role = 'user' if number % 4 == 0 else 'assistant'
    kind, text = message(seed, number)
    db.execute('INSERT INTO messages VALUES (?,?)', (number, role))
    db.execute('INSERT INTO blocks VALUES (?,?,?,?,?,?)',
               (number * 2, number, 'text', f'Turn {number + 1} · {role}', None, None))
    count = None
    if asset:
        kind, text = 'asset', f'Large {asset} · open a bounded preview or retrieve full content'
        count = {'code': 10000, 'diff': 20000, 'single-line': 1, 'output': 500000}[asset]
    db.execute('INSERT INTO blocks VALUES (?,?,?,?,?,?)',
               (number * 2 + 1, number, kind, text, asset, count))
    db.executemany('INSERT INTO events VALUES (?,?,?)',
                   [(number * 5 + i, number, f'fixture.{i}') for i in range(5)])


def database(path, seed, count, heavy):
    if path.exists():
        raise ValueError(f'Refusing to overwrite {path}; use a fresh output directory')
    db = sqlite3.connect(path)
    db.executescript(SCHEMA)
    for number in range(count):
        add_message(db, seed, number)
    if heavy:
        for offset, asset in enumerate(['code', 'diff', 'single-line', 'output']):
            add_message(db, seed, count + offset, asset)
            if asset != 'output':
                db.executemany('INSERT INTO content_lines VALUES (?,?,?)',
                               [(asset, n, line) for n, line in enumerate(asset_lines(asset))])
    db.commit()
    totals = {table: db.execute(f'SELECT count(*) FROM {table}').fetchone()[0]
              for table in ['messages', 'blocks', 'events']}
    db.close()
    return totals


def blob(path, seed):
    chunk = (f'Synthetic tool output · seed {seed} · no private transcript\n'.encode() * 20000)
    remaining = 50_000_000
    with path.open('xb') as target:
        while remaining:
            part = chunk[:min(remaining, len(chunk))]
            target.write(part)
            remaining -= len(part)


def digest(path):
    with path.open('rb') as source:
        return hashlib.file_digest(source, 'sha256').hexdigest()


def generate(out, seed, small):
    out.mkdir(parents=True, exist_ok=True)
    manifest = {'version': 1, 'seed': seed, 'sqlite_version': sqlite3.sqlite_version,
                'mode': 'test-small' if small else 'F1-F3', 'fixtures': {}}
    for name, count in [('F1', 40 if small else 1000), ('F2', 100 if small else 50000),
                        ('F3', 100 if small else 50000)]:
        path = out / f'{name}.sqlite'
        totals = database(path, seed, count, name == 'F3')
        manifest['fixtures'][name] = {**totals, 'bytes': path.stat().st_size,
                                      'sha256': digest(path)}
    blob(out / 'output.txt', seed)
    manifest['blob'] = {'bytes': 50_000_000, 'unit': 'decimal MB',
                        'sha256': digest(out / 'output.txt')}
    (out / 'manifest.json').write_text(json.dumps(manifest, indent=2) + '\n')
    print(json.dumps(manifest))


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('--out', type=Path, default=Path(__file__).parent / 'generated')
    parser.add_argument('--seed', type=int, default=4242)
    parser.add_argument('--small', action='store_true')
    args = parser.parse_args()
    generate(args.out, args.seed, args.small)
