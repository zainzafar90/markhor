import argparse
import json
import shutil
import sqlite3
import time
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import parse_qs, urlparse

from history_api import ASSETS, FIXTURES, full_asset, lines, page

ROOT = Path(__file__).resolve().parents[2]


class Handler(SimpleHTTPRequestHandler):
    def __init__(self, *args, **kwargs):
        super().__init__(*args, directory=str(ROOT / 'apps/web/dist'), **kwargs)

    def do_GET(self):
        target = urlparse(self.path)
        if not target.path.startswith('/fixture/'):
            return super().do_GET()
        started = time.perf_counter()
        query = parse_qs(target.query)
        try:
            fixture = query.get('fixture', ['F2'])[0]
            if fixture not in FIXTURES:
                raise ValueError('Unknown fixture')
            if target.path == '/fixture/page':
                cursor = query.get('before', [None])[0]
                scenario = query.get('scenario', [''])[0]
                if scenario == 'error':
                    return self.send_error(503, 'Deliberate fixture error')
                if scenario == 'loading':
                    time.sleep(10)
                result = page(self.server.data, fixture, int(cursor) if cursor else None)
                if scenario == 'empty':
                    result = {**result, 'blocks': [], 'before': None, 'totalBlocks': 0}
            elif target.path == '/fixture/lines':
                result = lines(self.server.data, fixture, query['asset'][0], int(query.get('start', ['0'])[0]))
            elif target.path == '/fixture/full':
                return self.download(fixture, query['asset'][0])
            elif target.path == '/fixture/manifest':
                result = json.loads((self.server.data / 'manifest.json').read_text())
            else:
                raise ValueError('Unknown fixture route')
            body = json.dumps(result, ensure_ascii=False).encode()
            self.send_response(200)
            self.send_header('Content-Type', 'application/json; charset=utf-8')
            self.send_header('Content-Length', str(len(body)))
            self.send_header('Server-Timing', f'fixture;dur={(time.perf_counter()-started)*1000:.3f}')
            self.send_header('Cache-Control', 'no-store')
            self.end_headers()
            self.wfile.write(body)
        except (ValueError, KeyError) as error:
            self.send_error(400, str(error))
        except (OSError, RuntimeError, sqlite3.Error) as error:
            self.send_error(503, str(error))

    def download(self, fixture, asset):
        if asset not in ASSETS:
            raise ValueError('Unknown asset')
        content = full_asset(self.server.data, fixture, asset)
        size = content.stat().st_size if isinstance(content, Path) else len(content.encode())
        self.send_response(200)
        self.send_header('Content-Type', 'text/plain; charset=utf-8')
        self.send_header('Content-Length', str(size))
        self.send_header('Content-Disposition', f'attachment; filename="fixture-{asset}.txt"')
        self.end_headers()
        if isinstance(content, Path):
            with content.open('rb') as source:
                shutil.copyfileobj(source, self.wfile)
        else:
            self.wfile.write(content.encode())


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('--port', type=int, default=4173)
    parser.add_argument('--data', type=Path, default=Path(__file__).parent / 'generated')
    args = parser.parse_args()
    server = ThreadingHTTPServer(('127.0.0.1', args.port), Handler)
    server.data = args.data.resolve()
    print(f'Fixture-only loopback surface: http://127.0.0.1:{args.port}', flush=True)
    server.serve_forever()
