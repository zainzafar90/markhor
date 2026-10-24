import json
import os
import selectors
import subprocess
import time
from collections import deque

from appserver_observation import ProbeStop
from codex_observation import redact_text
from codex_process import group_alive, stop_group


class JsonLines:
    def __init__(self):
        self.buffer = b''

    def feed(self, chunk):
        self.buffer += chunk
        result = []
        while b'\n' in self.buffer:
            line, self.buffer = self.buffer.split(b'\n', 1)
            if len(line) > 65536:
                raise ProbeStop('record_limit')
            try:
                value = json.loads(line.decode('utf-8'))
            except (ValueError, UnicodeError) as error:
                raise ProbeStop('invalid_jsonl') from error
            if not isinstance(value, dict):
                raise ProbeStop('invalid_json_object')
            result.append(value)
        if len(self.buffer) > 65536:
            raise ProbeStop('record_limit')
        return result

    def eof(self):
        if self.buffer:
            raise ProbeStop('truncated_jsonl')


class Connection:
    def __init__(self, argv, cwd, observation, timeout=120):
        self.started = time.monotonic()
        self.deadline = self.started + timeout
        self.observation = observation
        self.requests = []
        self.responses = []
        self.messages = deque()
        self.lines = JsonLines()
        self.sizes = {'stdout': 0, 'stderr': 0}
        self.child = subprocess.Popen(argv, cwd=cwd, stdin=subprocess.PIPE,
                                      stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                                      start_new_session=True)
        self.selector = selectors.DefaultSelector()
        self.selector.register(self.child.stdout, selectors.EVENT_READ, 'stdout')
        self.selector.register(self.child.stderr, selectors.EVENT_READ, 'stderr')

    def send(self, value):
        try:
            self.child.stdin.write((json.dumps(value) + '\n').encode())
            self.child.stdin.flush()
        except (OSError, ValueError) as error:
            raise ProbeStop('write_outcome_unknown') from error

    def next_message(self):
        while not self.messages:
            if time.monotonic() >= self.deadline:
                raise ProbeStop('timeout')
            if not self.selector.get_map():
                raise ProbeStop('eof_before_expected_evidence')
            for key, _ in self.selector.select(timeout=0.2):
                chunk = os.read(key.fd, 8192)
                name = key.data
                if not chunk:
                    self.selector.unregister(key.fileobj)
                    if name == 'stdout':
                        self.lines.eof()
                        raise ProbeStop('stdout_eof')
                    continue
                self.sizes[name] += len(chunk)
                if self.sizes[name] > 1_048_576:
                    raise ProbeStop('stream_limit')
                if name == 'stdout':
                    self.messages.extend(self.lines.feed(chunk))
        return self.messages.popleft()

    def dispatch(self, message, expected_id=None):
        if 'method' in message:
            if not isinstance(message['method'], str):
                raise ProbeStop('invalid_method')
            if 'id' in message:
                self.responses.append({'server_request': redact_text(message['method']),
                                       'action': 'stopped_without_reply_or_approval'})
                raise ProbeStop('unexpected_server_request')
            self.observation.consume(message)
            return None
        if type(message.get('id')) is not int or message['id'] != expected_id:
            raise ProbeStop('uncorrelated_or_duplicate_response')
        if ('result' in message) == ('error' in message):
            raise ProbeStop('invalid_response_shape')
        if 'error' in message:
            error = message['error']
            self.responses.append({'id': expected_id, 'error': {
                'code': error.get('code'), 'message': redact_text(str(error.get('message', '')))}})
            raise ProbeStop('native_rpc_error')
        if not isinstance(message['result'], dict):
            raise ProbeStop('invalid_result')
        self.responses.append({'id': expected_id, 'result_received': True})
        return message['result']

    def request(self, method, params):
        value = {'id': len(self.requests) + 1, 'method': method, 'params': params}
        self.requests.append(value)
        self.send(value)
        while True:
            result = self.dispatch(self.next_message(), value['id'])
            if result is not None:
                return result

    def finish(self):
        reason = None
        try:
            self.child.stdin.close()
        except BrokenPipeError:
            pass
        self.deadline = min(self.deadline, time.monotonic() + 3)
        try:
            while self.messages or self.selector.get_map():
                self.dispatch(self.next_message())
        except ProbeStop as error:
            if str(error) != 'stdout_eof':
                reason = str(error)
        except (KeyError, TypeError, AttributeError, OSError):
            reason = 'invalid_protocol_or_transport_during_shutdown'
        clean = False
        cleanup_error = None
        try:
            try:
                exit_code = self.child.wait(timeout=3)
            except subprocess.TimeoutExpired:
                exit_code, clean = stop_group(self.child)
            if not clean:
                clean = not group_alive(self.child.pid)
                if not clean:
                    exit_code, clean = stop_group(self.child)
        except OSError as error:
            exit_code = self.child.poll()
            cleanup_error = {'operation': 'owned_group_signal_or_probe', 'errno': error.errno,
                             'disposition': 'unverified_no_retry'}
            reason = reason or 'owned_process_group_cleanup_unverified'
        finally:
            self.selector.close()
            self.child.stdout.close()
            self.child.stderr.close()
        return {'exit_code': exit_code, 'group_cleanup_verified': clean,
                'cleanup_error': cleanup_error,
                'shutdown_stop_reason': reason,
                'process_pid': self.child.pid, 'process_group_id': self.child.pid,
                'elapsed_ms': round((time.monotonic() - self.started) * 1000, 3),
                'stream_bytes_observed': self.sizes, 'stderr_text_retained': False}
