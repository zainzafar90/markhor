import argparse
import json
import platform
import shutil
import subprocess
import tempfile
from datetime import datetime, timezone
from pathlib import Path

from appserver_observation import Observation, ProbeStop
from appserver_wire import Connection
from native_support import PROMPT, preflight, save


def run(out):
    out.mkdir(parents=True, exist_ok=True)
    save(out / 'attempt.json', {
        'timestamp_utc': datetime.now(timezone.utc).isoformat(),
        'scope': 'M0-02 Mac app-server initialize/thread/turn only; not full T03/Linux',
        'prompt': PROMPT, 'automatic_retry': False,
        'host': {'system': platform.system(), 'release': platform.release(), 'machine': platform.machine()},
    }, exclusive=True)
    binary = shutil.which('codex')
    if binary is None:
        raise RuntimeError('Installed codex not found; no native process started')
    status = preflight(binary)
    save(out / 'preflight.json', status, exclusive=True)
    if not status['eligible']:
        save(out / 'result.json', {'disposition': 'preflight_blocked', 'native_invocations': 0}, exclusive=True)
        return 3
    cwd = Path(tempfile.mkdtemp(prefix='zenro-appserver-probe.', dir='/tmp'))
    argv = [binary, 'app-server', '--stdio']
    save(out / 'dispatch.json', {'argv': argv, 'cwd': str(cwd), 'empty_before_dispatch': not any(cwd.iterdir()),
                                'state': 'dispatch_intent_unknown', 'native_invocations': 1}, exclusive=True)
    observation = Observation()
    connection = Connection(argv, cwd, observation)
    reason = None
    context = {}

    def request(method, params):
        save(out / (method.replace('/', '-') + '.intent.json'),
             {'method': method, 'params': params, 'state': 'outcome_unknown_until_response'}, exclusive=True)
        return connection.request(method, params)

    try:
        initialize = request('initialize', {'clientInfo': {'name': 'zenro_m0_probe', 'version': '0.1.0'},
                                            'capabilities': {'experimentalApi': False}})
        if not isinstance(initialize.get('userAgent'), str):
            raise ProbeStop('missing_initialize_user_agent')
        context['initialize'] = {k: initialize.get(k) for k in ['userAgent', 'platformOs', 'platformFamily']}
        connection.send({'method': 'initialized'})
        thread = request('thread/start', {'cwd': str(cwd), 'config': {'project_doc_max_bytes': 0}})
        observation.bind_thread(thread['thread'])
        if thread.get('cwd') != str(cwd):
            raise ProbeStop('native_cwd_mismatch')
        context.update(model=thread.get('model'), model_provider=thread.get('modelProvider'),
                       approval_policy=thread.get('approvalPolicy'), sandbox=thread.get('sandbox', {}).get('type'),
                       instruction_source_count=len(thread.get('instructionSources', [])),
                       project_doc_max_bytes=0, global_context_filtered=False)
        turn = request('turn/start', {'threadId': observation.thread_id,
                                     'input': [{'type': 'text', 'text': PROMPT, 'text_elements': []}]})
        observation.bind_turn(turn['turn'])
        while not observation.terminal():
            connection.dispatch(connection.next_message())
    except (ProbeStop, KeyError, TypeError, AttributeError, OSError) as error:
        reason = str(error) if isinstance(error, ProbeStop) else 'invalid_protocol_shape'
    finally:
        save(out / 'observation-before-cleanup.json', {
            **observation.result(), 'disposition': 'unknown', 'stop_reason': reason,
            'cleanup': 'pending', 'events_redacted': observation.events,
            'responses': connection.responses,
        }, exclusive=True)
        try:
            process = connection.finish()
        except (OSError, subprocess.TimeoutExpired) as error:
            process = {'exit_code': connection.child.poll(), 'group_cleanup_verified': False,
                       'shutdown_stop_reason': 'cleanup_exception', 'elapsed_ms': None,
                       'process_pid': connection.child.pid, 'process_group_id': connection.child.pid,
                       'cleanup_error': {'type': type(error).__name__, 'errno': getattr(error, 'errno', None),
                                         'disposition': 'unverified_no_retry'}}
    result = observation.result()
    success = (result['terminal_reply_matches'] and reason is None and process['exit_code'] == 0
               and process['shutdown_stop_reason'] is None and process['group_cleanup_verified'])
    result.update(process, disposition='passed_local_appserver_probe' if success else 'unknown',
                  stop_reason=reason, native_invocations=1, automatic_retry=False, context=context,
                  requests_sent=[{'id': x['id'], 'method': x['method']} for x in connection.requests],
                  responses=connection.responses, isolated_cwd=str(cwd),
                  cwd_entries_after=sorted(item.name for item in cwd.iterdir()),
                  completed_at_utc=datetime.now(timezone.utc).isoformat())
    save(out / 'result.json', result, exclusive=True)
    (out / 'events.redacted.jsonl').write_text(''.join(json.dumps(event) + '\n' for event in observation.events))
    print(json.dumps({k: result[k] for k in ['disposition', 'native_thread_id', 'native_turn_id',
                                           'exit_code', 'stop_reason', 'elapsed_ms']}))
    return 0 if success else 4


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('--run-live', action='store_true')
    parser.add_argument('--out', type=Path, required=True)
    args = parser.parse_args()
    if not args.run_live:
        parser.error('Explicit --run-live required; no provider runs by default')
    raise SystemExit(run(args.out.resolve()))
