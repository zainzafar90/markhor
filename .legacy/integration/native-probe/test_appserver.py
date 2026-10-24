import importlib.util
import json
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from appserver_observation import Observation, ProbeStop
from appserver_wire import Connection, JsonLines


def note(method, **params):
    return {'method': method, 'params': params}


def turn_note(method, status='inProgress', thread='thread-1', turn='turn-1', **extra):
    return note(method, threadId=thread, turn={'id': turn, 'items': [], 'status': status, **extra})


def completed_observation():
    observed = Observation()
    observed.consume(note('thread/started', thread={'id': 'thread-1'}))
    observed.bind_thread({'id': 'thread-1'})
    observed.consume(turn_note('turn/started'))
    observed.bind_turn({'id': 'turn-1'})
    observed.consume(note('item/completed', threadId='thread-1', turnId='turn-1',
                          item={'id': 'item-1', 'type': 'agentMessage', 'text': 'ZENRO_OK'}))
    observed.consume(turn_note('turn/completed', 'completed'))
    return observed


class AppServerTests(unittest.TestCase):
    def test_partial_jsonl_unicode_and_eof_boundary(self):
        lines = JsonLines()
        encoded = json.dumps({'method': 'synthetic', 'params': '日'}, ensure_ascii=False).encode() + b'\n'
        values = []
        for byte in encoded:
            values.extend(lines.feed(bytes([byte])))
        self.assertEqual(values, [json.loads(encoded)])
        lines.eof()
        for invalid in [b'[]\n', b'not json\n', b'\xff\n', b'x' * 65537]:
            with self.subTest(invalid=invalid[:10]), self.assertRaises(ProbeStop):
                JsonLines().feed(invalid)
        lines.feed(b'{')
        with self.assertRaisesRegex(ProbeStop, 'truncated'):
            lines.eof()

    def test_response_ids_and_server_request_namespace(self):
        wire = Connection.__new__(Connection)
        wire.observation = Observation()
        wire.responses = []
        self.assertEqual(wire.dispatch({'id': 1, 'result': {}}, 1), {})
        for message in [{'id': 2, 'result': {}}, {'id': True, 'result': {}},
                        {'id': 1, 'result': {}, 'error': {}}, {'id': 1, 'result': []}]:
            with self.subTest(message=message), self.assertRaises(ProbeStop):
                wire.dispatch(message, 1)
        with self.assertRaisesRegex(ProbeStop, 'unexpected_server_request'):
            wire.dispatch({'id': 1, 'method': 'item/tool/requestUserInput', 'params': {}}, 1)
        self.assertEqual(wire.responses[-1]['action'], 'stopped_without_reply_or_approval')

    def test_native_error_is_redacted_and_no_success(self):
        wire = Connection.__new__(Connection)
        wire.responses = []
        with self.assertRaisesRegex(ProbeStop, 'native_rpc_error'):
            wire.dispatch({'id': 1, 'error': {'code': -32602, 'message': 'Bearer secret-value'}}, 1)
        self.assertNotIn('secret-value', str(wire.responses))

    def test_interleaved_notifications_bound_to_actual_response_ids(self):
        observed = completed_observation()
        self.assertTrue(observed.result()['terminal_reply_matches'])
        self.assertEqual(observed.result()['native_turn_id'], 'turn-1')
        for wrong in [('thread', {'id': 'other-thread'}), ('turn', {'id': 'other-turn'})]:
            with self.subTest(wrong=wrong), self.assertRaisesRegex(ProbeStop, 'mismatched'):
                getattr(observed, 'bind_' + wrong[0])(wrong[1])

    def test_wrong_terminal_duplicate_terminal_failure_and_missing_reply(self):
        for status in ['failed', 'interrupted', 'inProgress']:
            observed = completed_observation()
            observed.events[-1]['status'] = status
            self.assertFalse(observed.result()['terminal_reply_matches'])
        observed = completed_observation()
        with self.assertRaisesRegex(ProbeStop, 'mismatched'):
            observed.consume(turn_note('turn/completed', 'completed', turn='stale-turn'))
        observed = completed_observation()
        observed.consume(turn_note('turn/completed', 'completed'))
        self.assertFalse(observed.result()['terminal_reply_matches'])
        for field in ['error', 'reply']:
            observed = completed_observation()
            if field == 'error':
                observed.events[-1]['error'] = 'native failure'
            else:
                observed.events = [e for e in observed.events if e['method'] != 'item/completed']
            self.assertFalse(observed.result()['terminal_reply_matches'])

    def test_private_context_and_reasoning_not_retained_and_tools_stop(self):
        observed = Observation()
        observed.consume(note('thread/started', thread={'id': 'thread-1', 'preview': 'private-context'}))
        observed.consume(note('item/completed', threadId='thread-1', turnId='turn-1',
                              item={'type': 'reasoning', 'id': 'i', 'content': 'private-reasoning'}))
        self.assertNotIn('private', str(observed.events))
        with self.assertRaisesRegex(ProbeStop, 'unexpected_tool'):
            observed.consume(note('item/started', item={'type': 'commandExecution', 'id': 'i'}))

    def test_real_subprocess_framing_interleave_and_no_retry_on_eof(self):
        program = ('import json,sys; x=json.loads(input()); '
                   'print(json.dumps({"method":"synthetic/notice","params":{}}),flush=True); '
                   'print(json.dumps({"id":x["id"],"result":{"ok":True}}),flush=True); '
                   'x=json.loads(input()); sys.exit(0)')
        wire = Connection([sys.executable, '-c', program], '/tmp', Observation(), timeout=2)
        try:
            self.assertEqual(wire.request('initialize', {}), {'ok': True})
            self.assertEqual(wire.observation.events, [{'method': 'synthetic/notice'}])
            with self.assertRaisesRegex(ProbeStop, 'stdout_eof'):
                wire.request('thread/start', {})
            self.assertEqual([r['method'] for r in wire.requests], ['initialize', 'thread/start'])
        finally:
            result = wire.finish()
        self.assertEqual(result['exit_code'], 0)
        self.assertTrue(result['group_cleanup_verified'])

    def test_timeout_has_no_resend_and_cleans_owned_group(self):
        wire = Connection([sys.executable, '-c', 'import time; time.sleep(30)'],
                          '/tmp', Observation(), timeout=0.1)
        try:
            with self.assertRaisesRegex(ProbeStop, 'timeout'):
                wire.request('initialize', {})
            self.assertEqual(len(wire.requests), 1)
        finally:
            self.assertTrue(wire.finish()['group_cleanup_verified'])

    def test_malformed_trailing_notification_still_cleans_group(self):
        program = ('import json,sys; x=json.loads(input()); '
                   'print(json.dumps({"id":x["id"],"result":{}}),flush=True); '
                   'print(json.dumps({"method":"turn/completed","params":{"threadId":"thread-1","turn":None}}),flush=True); '
                   'sys.stdin.read()')
        wire = Connection([sys.executable, '-c', program], '/tmp', Observation(), timeout=2)
        wire.request('initialize', {})
        result = wire.finish()
        self.assertEqual(result['shutdown_stop_reason'], 'invalid_protocol_or_transport_during_shutdown')
        self.assertTrue(result['group_cleanup_verified'])

    def test_exclusive_attempt_guard_prevents_launch(self):
        spec = importlib.util.spec_from_file_location('appserver_probe', Path(__file__).with_name('appserver-probe.py'))
        probe = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(probe)
        with tempfile.TemporaryDirectory() as temporary:
            out = Path(temporary)
            (out / 'attempt.json').write_text('{}')
            with patch.object(probe, 'preflight') as preflight, patch.object(probe, 'Connection') as native:
                with self.assertRaises(FileExistsError):
                    probe.run(out)
                preflight.assert_not_called()
                native.assert_not_called()

    def test_group_probe_denial_is_unverified_not_absent(self):
        program = 'import json; x=json.loads(input()); print(json.dumps({"id":x["id"],"result":{}}),flush=True)'
        wire = Connection([sys.executable, '-c', program], '/tmp', Observation(), timeout=2)
        wire.request('initialize', {})
        with patch('appserver_wire.group_alive', side_effect=PermissionError(1, 'synthetic denial')):
            result = wire.finish()
        self.assertFalse(result['group_cleanup_verified'])
        self.assertEqual(result['cleanup_error']['errno'], 1)
        self.assertEqual(result['exit_code'], 0)


if __name__ == '__main__':
    unittest.main()
