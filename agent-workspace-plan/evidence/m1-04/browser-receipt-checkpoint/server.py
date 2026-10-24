import functools
import hashlib
import http.server
import json
import os
import re
import signal
import subprocess
from pathlib import Path

repo = Path('/Users/zainzafar/projects/fun/zenro')
out = Path(__file__).parent
dist = repo / 'apps/web/dist'
assert subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=repo, text=True).strip() == '60e987577bca301fa6d16fff8599f892820e2135'
assert not subprocess.check_output(['git', 'status', '--porcelain=v1'], cwd=repo)
environment = ''

class Handler(http.server.SimpleHTTPRequestHandler):
    def do_GET(self):
        if self.path == '/__receipt_qa':
            data = (out / 'helper.html').read_text().replace('__ENVIRONMENT__', environment).encode()
            self.send_response(200)
            self.send_header('Content-Type', 'text/html; charset=utf-8')
            self.send_header('Content-Length', str(len(data)))
            self.end_headers()
            self.wfile.write(data)
        else:
            super().do_GET()

server = http.server.ThreadingHTTPServer(('127.0.0.1', 4173), functools.partial(Handler, directory=str(dist)))
env = {k: os.environ[k] for k in ['HOME', 'USER', 'LOGNAME', 'PATH', 'SHELL', 'TMPDIR', 'LANG', 'LC_ALL', 'TERM', '__CF_USER_TEXT_ENCODING'] if k in os.environ}
executable = repo / 'crates/intake/target/debug/examples/browser_fixture'
fixture = subprocess.Popen([str(executable)], cwd=repo, env=env, stdout=subprocess.PIPE, stderr=(out / 'fixture.stderr.txt').open('w'), text=True)
metadata = {'coordinator_pid': os.getpid(), 'fixture_pid': fixture.pid, 'fixture_executable': str(executable), 'fixture_sha256': hashlib.sha256(executable.read_bytes()).hexdigest(), 'source_commit': '60e987577bca301fa6d16fff8599f892820e2135', 'ui_origin': 'http://127.0.0.1:4173', 'static_dist': str(dist), 'test_namespace': 'http://localhost:7411|conv-browser', 'environment_keys': list(env), 'implementation_unchanged': True}
(out / 'invocation.json').write_text(json.dumps(metadata, indent=2) + '\n')
try:
    with (out / 'fixture.stdout.txt').open('w') as log:
        for _ in range(8):
            line = fixture.stdout.readline()
            if not line:
                raise RuntimeError('fixture stopped before startup completed')
            log.write(line)
            log.flush()
            print(line, end='', flush=True)
            match = re.search(r'env-browser-fixture-[0-9]+-[0-9]+', line)
            if match:
                environment = match.group()
    assert environment
    metadata['environment_id'] = environment
    metadata['dist_files'] = {str(p.relative_to(dist)): hashlib.sha256(p.read_bytes()).hexdigest() for p in dist.rglob('*') if p.is_file()}
    (out / 'invocation.json').write_text(json.dumps(metadata, indent=2) + '\n')
    print('QA helper http://127.0.0.1:4173/__receipt_qa; built app /#intake; Ctrl-C stops only this server/fixture', flush=True)
    server.serve_forever()
except KeyboardInterrupt:
    pass
finally:
    server.server_close()
    if fixture.poll() is None:
        fixture.send_signal(signal.SIGINT)
        try:
            fixture.wait(timeout=10)
        except subprocess.TimeoutExpired:
            print('fixture did not stop; no force-kill performed', flush=True)
            raise
    (out / 'completion.json').write_text(json.dumps({'fixture_exit_code': fixture.returncode, 'http_server_closed': True, 'fixture_pid': fixture.pid, 'coordinator_pid': os.getpid()}) + '\n')
