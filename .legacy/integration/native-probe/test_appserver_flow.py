import importlib.util
import contextlib
import io
import json
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from appserver_wire import Connection

PROGRAM = '''import json,sys
def read(): return json.loads(input())
def send(x): print(json.dumps(x),flush=True)
x=read(); assert x['method']=='initialize'
send({'id':x['id'],'result':{'userAgent':'synthetic'}})
assert read()=={'method':'initialized'}
x=read(); assert x['method']=='thread/start' and x['params']['config']=={'project_doc_max_bytes':0}
send({'method':'thread/started','params':{'thread':{'id':'thread-1'}}})
send({'id':x['id'],'result':{'thread':{'id':'thread-1'},'cwd':x['params']['cwd'],'sandbox':{}}})
x=read(); assert x['method']=='turn/start' and x['params']['threadId']=='thread-1'
assert x['params']['input'][0]['text']=='Reply with exactly ZENRO_OK. Do not use tools or read/write files.'
turn={'id':'turn-1','status':'inProgress','items':[]}
send({'method':'turn/started','params':{'threadId':'thread-1','turn':turn}})
send({'id':x['id'],'result':{'turn':turn}})
send({'method':'item/completed','params':{'threadId':'thread-1','turnId':'turn-1',
     'item':{'id':'i','type':'agentMessage','text':'ZENRO_OK'}}})
turn['status']='completed'
send({'method':'turn/completed','params':{'threadId':'thread-1','turn':turn}})
assert not sys.stdin.read()
'''


class FlowTests(unittest.TestCase):
    def test_exact_flow_uses_stdout_ids_and_saves_safe_evidence(self):
        spec = importlib.util.spec_from_file_location('appserver_probe', Path(__file__).with_name('appserver-probe.py'))
        probe = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(probe)
        import sys
        with tempfile.TemporaryDirectory() as temporary:
            out = Path(temporary)
            factory = lambda argv, cwd, observation: Connection([sys.executable, '-c', PROGRAM], cwd, observation, 3)
            with patch.object(probe, 'preflight', return_value={'eligible': True}), \
                    patch.object(probe.shutil, 'which', return_value='synthetic-not-a-provider'), \
                    patch.object(probe, 'Connection', side_effect=factory):
                self.assertEqual(probe.run(out), 0)
            result = json.loads((out / 'result.json').read_text())
            self.assertEqual(result['native_turn_id'], 'turn-1')
            self.assertEqual(result['requests_sent'], [{'id': 1, 'method': 'initialize'},
                                                      {'id': 2, 'method': 'thread/start'},
                                                      {'id': 3, 'method': 'turn/start'}])
            self.assertFalse(result['automatic_retry'])
            self.assertTrue((out / 'turn-start.intent.json').exists())

    def test_cleanup_denial_preserves_checkpoint_and_never_passes_or_resends(self):
        spec = importlib.util.spec_from_file_location('appserver_probe', Path(__file__).with_name('appserver-probe.py'))
        probe = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(probe)
        import sys
        original_finish = Connection.finish
        for terminal in [True, False]:
            program = PROGRAM if terminal else PROGRAM[:PROGRAM.index("send({'method':'item/completed'")] + 'sys.stdin.read()\n'
            with self.subTest(terminal=terminal), tempfile.TemporaryDirectory() as temporary:
                out = Path(temporary)

                def finish(wire):
                    checkpoint = json.loads((out / 'observation-before-cleanup.json').read_text())
                    self.assertEqual(checkpoint['native_turn_id'], 'turn-1')
                    self.assertEqual(checkpoint['terminal_reply_matches'], terminal)
                    with patch('appserver_wire.group_alive', side_effect=PermissionError(1, 'synthetic denial')):
                        return original_finish(wire)

                factory = lambda argv, cwd, observation: Connection([sys.executable, '-c', program], cwd, observation, 0.3)
                with patch.object(probe, 'preflight', return_value={'eligible': True}), \
                        patch.object(probe.shutil, 'which', return_value='synthetic'), \
                        patch.object(probe, 'Connection', side_effect=factory), \
                        patch.object(Connection, 'finish', finish), contextlib.redirect_stdout(io.StringIO()):
                    self.assertEqual(probe.run(out), 4)
                result = json.loads((out / 'result.json').read_text())
                self.assertEqual(result['disposition'], 'unknown')
                self.assertFalse(result['group_cleanup_verified'])
                self.assertEqual([r['method'] for r in result['requests_sent']], ['initialize', 'thread/start', 'turn/start'])


if __name__ == '__main__':
    unittest.main()
