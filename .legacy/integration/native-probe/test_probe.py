import unittest
import sys
import tempfile
import importlib.util
from pathlib import Path
from unittest.mock import patch

from codex_process import native_once

from codex_observation import Observation, redact_text, diagnostic_error


class ProbeTests(unittest.TestCase):
    def test_exit_zero_without_native_terminal_is_unknown(self):
        observation = Observation()
        observation.consume('{"type":"thread.started","thread_id":"thread-1"}')
        self.assertEqual(observation.result(0)['disposition'], 'unknown')

    def test_only_actual_ids_and_expected_terminal_reply_pass(self):
        observation = Observation()
        for line in [
            '{"type":"thread.started","thread_id":"thread-1"}',
            '{"type":"turn.started"}',
            '{"type":"item.completed","item":{"id":"item_0","type":"agent_message","text":"ZENRO_OK"}}',
            '{"type":"turn.completed","usage":{"input_tokens":12,"output_tokens":3}}',
        ]:
            observation.consume(line)
        result = observation.result(0)
        self.assertEqual(result['disposition'], 'passed_local_cli_probe')
        self.assertEqual(result['native_thread_ids'], ['thread-1'])
        self.assertEqual(result['native_turn_ids'], [])
        self.assertEqual(result['native_item_ids'], ['item_0'])
        self.assertEqual(observation.result(0, 'timeout')['disposition'], 'unknown')

    def test_tool_events_and_malformed_output_never_pass(self):
        observation = Observation()
        observation.consume('{"type":"item.started","item":{"id":"item_0","type":"command_execution","command":"private text"}}')
        self.assertTrue(observation.unexpected_tool)
        self.assertNotIn('private text', str(observation.events))
        observation.consume('not json')
        self.assertEqual(observation.result(0)['disposition'], 'unknown')

    def test_error_fields_and_diagnostics_are_redacted(self):
        text = 'Error: Bearer secret-token-value sk-examplefixturesecret user@example.com https://example.test/?token=private'
        scrubbed = redact_text(text)
        for forbidden in ['secret-token-value', 'sk-examplefixturesecret', 'user@example.com', 'token=private']:
            self.assertNotIn(forbidden, scrubbed)
        observation = Observation()
        observation.consume('{"type":"turn.failed","error":{"message":"Bearer secret-token-value"}}')
        self.assertEqual(observation.result(1)['disposition'], 'native_failure_observed')
        self.assertNotIn('secret-token-value', str(observation.events))

    def test_terminal_before_reply_is_not_a_pass(self):
        observation = Observation()
        for event in [
            '{"type":"turn.completed"}',
            '{"type":"thread.started","thread_id":"thread-1"}',
            '{"type":"turn.started"}',
            '{"type":"item.completed","item":{"id":"i","type":"agent_message","text":"ZENRO_OK"}}',
        ]:
            observation.consume(event)
        self.assertEqual(observation.result(0)['disposition'], 'unknown')

    def test_timeout_cleans_group_after_leader_exits(self):
        grandchild = 'import signal,time; signal.signal(signal.SIGTERM,signal.SIG_IGN); print("ready",flush=True); time.sleep(30)'
        program = ('import subprocess,sys; '
                   f'child=subprocess.Popen([sys.executable,"-c",{grandchild!r}],stdout=subprocess.PIPE); '
                   'assert child.stdout.readline().strip()==b"ready"; '
                   'print("synthetic descendant ready",file=sys.stderr,flush=True)')
        result = native_once([sys.executable, '-c', program], '/tmp', timeout=0.4)
        self.assertEqual(result['disposition'], 'unknown')
        self.assertEqual(result['stop_reason'], 'timeout')
        self.assertTrue(result['group_cleanup_verified'])

    def test_incidental_account_diagnostics_are_not_retained(self):
        self.assertIsNone(diagnostic_error('INFO user.account_id=account-123 plugin catalog'))
        self.assertNotIn('00000000-0000-4000-8000-000000000001',
                         diagnostic_error('Error: account 00000000-0000-4000-8000-000000000001 denied'))

    def test_existing_attempt_guard_prevents_another_native_call(self):
        spec = importlib.util.spec_from_file_location('codex_probe', Path(__file__).parent / 'codex-probe.py')
        probe = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(probe)
        with tempfile.TemporaryDirectory() as temporary:
            out = Path(temporary)
            (out / 'attempt.json').write_text('{}')
            with patch.object(probe, 'preflight') as preflight, patch.object(probe, 'native_once') as native:
                with self.assertRaises(FileExistsError):
                    probe.run(out)
                preflight.assert_not_called()
                native.assert_not_called()


if __name__ == '__main__':
    unittest.main()
