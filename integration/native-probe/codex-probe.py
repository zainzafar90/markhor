import argparse
import json
import platform
import shutil
import tempfile
from datetime import datetime, timezone
from pathlib import Path

from codex_process import native_once
from native_support import PROMPT, preflight, save


def run(out):
    out.mkdir(parents=True, exist_ok=True)
    intent = {'timestamp_utc': datetime.now(timezone.utc).isoformat(),
              'scope': 'M0-02 local Mac CLI exploration; not app-server T03 or Linux acceptance',
              'prompt': PROMPT, 'native_invocations_planned': 1, 'automatic_retry': False,
              'host': {'system': platform.system(), 'release': platform.release(), 'machine': platform.machine()}}
    save(out / 'attempt.json', intent, exclusive=True)
    binary = shutil.which('codex')
    if binary is None:
        raise RuntimeError('Installed codex not found; no native prompt started')
    status = preflight(binary)
    save(out / 'preflight.json', status, exclusive=True)
    if not status['eligible']:
        save(out / 'result.json', {'disposition': 'preflight_blocked', 'native_invocations': 0,
                                  'preflight': status}, exclusive=True)
        return 3
    probe_cwd = Path(tempfile.mkdtemp(prefix='zenro-native-probe.', dir='/tmp'))
    argv = [binary, 'exec', '--json', '--skip-git-repo-check', '--cd', str(probe_cwd), PROMPT]
    dispatch = {'timestamp_utc': datetime.now(timezone.utc).isoformat(), 'argv': argv,
                'cwd': str(probe_cwd), 'empty_before_dispatch': not any(probe_cwd.iterdir()),
                'state': 'dispatch_intent_unknown', 'native_invocations': 1}
    save(out / 'dispatch.json', dispatch, exclusive=True)
    result = native_once(argv, probe_cwd)
    result.update(native_invocations=1, automatic_retry=False, isolated_cwd=str(probe_cwd),
                  cwd_entries_after=sorted(item.name for item in probe_cwd.iterdir()),
                  completed_at_utc=datetime.now(timezone.utc).isoformat())
    events = result.pop('events_redacted')
    save(out / 'result.json', result, exclusive=True)
    (out / 'events.redacted.jsonl').write_text(''.join(json.dumps(event)+'\n' for event in events))
    print(json.dumps({key: result[key] for key in ['disposition', 'exit_code', 'native_thread_ids', 'elapsed_ms', 'stop_reason']}))
    return 0 if result['disposition'] == 'passed_local_cli_probe' else 4


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('--run-live', action='store_true')
    parser.add_argument('--out', type=Path, required=True)
    args = parser.parse_args()
    if not args.run_live:
        parser.error('Explicit --run-live required; no provider runs by default')
    raise SystemExit(run(args.out.resolve()))
