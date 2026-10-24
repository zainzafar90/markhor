# Pending asks and wait signals for fake-opencode.py: permissions and forms
# stay listed (GET .../permission, .../form) until replied or cancelled.
import threading

lock = threading.Lock()
signals = {}
pending = {}


def signal(session, kind):
    with lock:
        return signals.setdefault((session, kind), threading.Event())


def hold(kind, data):
    with lock:
        pending.setdefault((data["sessionID"], kind), []).append(data)


def held(session, kind):
    with lock:
        return list(pending.get((session, kind), []))


def settle(session, kind, ask):
    with lock:
        pending[(session, kind)] = [item for item in pending.get((session, kind), []) if item["id"] != ask]
    signal(session, kind).set()
