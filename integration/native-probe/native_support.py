import json
import os
import subprocess

PROMPT = 'Reply with exactly ZENRO_OK. Do not use tools or read/write files.'


def save(path, value, exclusive=False):
    with path.open('x' if exclusive else 'w') as target:
        json.dump(value, target, indent=2)
        target.write('\n')
        target.flush()
        os.fsync(target.fileno())


def preflight(binary):
    version = subprocess.run([binary, '--version'], capture_output=True, text=True, timeout=15)
    if version.returncode or version.stdout.strip() != 'codex-cli 0.164.0':
        return {'eligible': False, 'reason': 'installed_version_mismatch', 'version_exit': version.returncode}
    status = subprocess.run([binary, 'login', 'status'], capture_output=True, text=True, timeout=15)
    text = status.stdout + status.stderr
    route = 'unverified'
    if 'Logged in using ChatGPT' in text:
        route = 'native_reports_chatgpt'
    elif 'API key' in text or 'api key' in text:
        route = 'native_reports_api_key'
    return {'eligible': status.returncode == 0 and route == 'native_reports_chatgpt',
            'version': version.stdout.strip(), 'login_status_exit': status.returncode,
            'login_route': route, 'raw_status_retained': False}
