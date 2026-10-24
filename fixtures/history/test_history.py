import importlib.util
import json
import sqlite3
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).parent


class HistoryTests(unittest.TestCase):
    def test_seeded_generation_is_repeatable_and_blob_is_separate(self):
        with tempfile.TemporaryDirectory() as temp:
            manifests = []
            for name in ['one', 'two']:
                out = Path(temp) / name
                subprocess.run([sys.executable, str(ROOT / 'generate.py'), '--out',
                                str(out), '--seed', '4242', '--small'], check=True)
                manifest = json.loads((out / 'manifest.json').read_text())
                manifests.append(manifest)
                self.assertEqual(manifest['fixtures']['F2']['messages'], 100)
                self.assertEqual(manifest['fixtures']['F2']['events'], 500)
                self.assertEqual((out / 'output.txt').stat().st_size, 50_000_000)
                db = sqlite3.connect(out / 'F3.sqlite')
                self.assertGreater(db.execute('select count(*) from blocks where asset is not null').fetchone()[0], 0)
                self.assertLess(db.execute('select max(length(text)) from blocks').fetchone()[0], 4000)
            self.assertEqual(manifests[0], manifests[1])

    def test_recent_page_is_bounded_and_cursor_is_indexed(self):
        spec = importlib.util.spec_from_file_location('history_api', ROOT / 'history_api.py')
        api = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(api)
        with tempfile.TemporaryDirectory() as temp:
            out = Path(temp)
            subprocess.run([sys.executable, str(ROOT / 'generate.py'), '--out',
                            str(out), '--small'], check=True)
            page = api.page(out, 'F2', None)
            self.assertLessEqual(len(page['blocks']), 100)
            self.assertLess(len(json.dumps(page).encode()), 256 * 1024)
            older = api.page(out, 'F2', page['before'])
            self.assertLess(older['blocks'][-1]['seq'], page['blocks'][0]['seq'])
            self.assertFalse(set(b['id'] for b in older['blocks']) & set(b['id'] for b in page['blocks']))
            with self.assertRaises(ValueError):
                api.page(out, '../F2', None)
            with self.assertRaises(ValueError):
                api.page(out, 'F2', -1)
            with self.assertRaises(ValueError):
                api.page(out, 'F2', 10**100)
            with self.assertRaises(ValueError):
                api.lines(out, 'F3', 'code', 10**100)
            preview = api.lines(out, 'F3', 'code', 27)
            self.assertEqual([line['seq'] for line in preview['lines']], list(range(27,67)))
            self.assertEqual(len(api.full_asset(out, 'F3', 'code').splitlines()), 10000)


if __name__ == '__main__':
    unittest.main()
