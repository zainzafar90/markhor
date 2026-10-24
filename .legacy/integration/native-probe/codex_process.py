import os
import selectors
import signal
import subprocess
import time

from codex_observation import Observation, diagnostic_error


def group_alive(pgid):
    try:
        os.killpg(pgid, 0)
        return True
    except ProcessLookupError:
        return False


def stop_group(child):
    try:
        os.killpg(child.pid, signal.SIGTERM)
    except ProcessLookupError:
        pass
    try:
        child.wait(timeout=2)
    except subprocess.TimeoutExpired:
        pass
    if group_alive(child.pid):
        os.killpg(child.pid, signal.SIGKILL)
    exit_code = child.wait(timeout=5)
    deadline = time.monotonic() + 1
    while group_alive(child.pid) and time.monotonic() < deadline:
        time.sleep(0.02)
    return exit_code, not group_alive(child.pid)


def native_once(argv, cwd, timeout=120):
    observation = Observation()
    child = subprocess.Popen(argv, cwd=cwd, stdin=subprocess.DEVNULL,
                             stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                             start_new_session=True)
    started = time.monotonic()
    selector = selectors.DefaultSelector()
    buffers = {'stdout': b'', 'stderr': b''}
    sizes = {'stdout': 0, 'stderr': 0}
    diagnostics = []
    diagnostic_lines = 0
    reason = None
    cleanup_verified = None
    for stream, name in [(child.stdout, 'stdout'), (child.stderr, 'stderr')]:
        selector.register(stream, selectors.EVENT_READ, name)
    try:
        while selector.get_map():
            if time.monotonic() - started >= timeout:
                reason = 'timeout'
                break
            for key, _ in selector.select(timeout=0.25):
                name = key.data
                chunk = os.read(key.fd, 8192)
                if not chunk:
                    selector.unregister(key.fileobj)
                    continue
                sizes[name] += len(chunk)
                buffers[name] += chunk
                if sizes[name] > 1_048_576 or len(buffers[name]) > 65536:
                    reason = 'output_limit'
                    break
                while b'\n' in buffers[name]:
                    line, buffers[name] = buffers[name].split(b'\n', 1)
                    if name == 'stdout':
                        observation.consume(line.decode('utf-8', errors='replace'))
                    else:
                        diagnostic_lines += 1
                        error = diagnostic_error(line.decode('utf-8', errors='replace'))
                        if error and len(diagnostics) < 20:
                            diagnostics.append(error)
                if observation.unexpected_tool:
                    reason = 'unexpected_tool_event'
                    break
            if reason:
                break
        if reason:
            exit_code, cleanup_verified = stop_group(child)
        else:
            remaining = max(0.01, timeout - (time.monotonic() - started))
            try:
                exit_code = child.wait(timeout=remaining)
            except subprocess.TimeoutExpired:
                reason = 'timeout_after_pipes_closed'
                exit_code, cleanup_verified = stop_group(child)
        if cleanup_verified is None:
            cleanup_verified = not group_alive(child.pid)
            if not cleanup_verified:
                exit_code, cleanup_verified = stop_group(child)
        if not cleanup_verified:
            reason = 'owned_process_group_cleanup_unverified'
        if buffers['stdout'] and reason is None:
            observation.consume(buffers['stdout'].decode('utf-8', errors='replace'))
        if buffers['stderr']:
            diagnostic_lines += 1
            error = diagnostic_error(buffers['stderr'].decode('utf-8', errors='replace'))
            if error and len(diagnostics) < 20:
                diagnostics.append(error)
        return {**observation.result(exit_code, reason), 'elapsed_ms': round((time.monotonic()-started)*1000, 3),
                'group_cleanup_verified': cleanup_verified, 'process_pid': child.pid, 'process_group_id': child.pid, 'stdout_bytes': sizes['stdout'], 'stderr_bytes': sizes['stderr'],
                'stderr_error_lines_redacted': diagnostics, 'stderr_lines_observed': diagnostic_lines, 'events_redacted': observation.events}
    finally:
        selector.close()
        if child.poll() is None:
            stop_group(child)
        child.stdout.close()
        child.stderr.close()
