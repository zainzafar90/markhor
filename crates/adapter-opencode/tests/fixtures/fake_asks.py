# Pending asks and wait signals for fake-opencode.py: permissions and forms
# stay listed (GET .../permission, .../form) until replied or cancelled; conf "reply_delay"
# slows a reply; "reply_fail" (a kind) answers it 500, settling the ids in "reply_landed" first
# (announced after "reply_event_delay" seconds, never when "reply_quiet"); "reply_fail_ids" narrows
# the failing replies to those ids; "reply_fail_once" ids fail only their first reply.
import os
import threading
import time

lock = threading.Lock()
signals = {}
pending = {}
tried = set()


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


def answer_ask(handler, conf, session, tail, emit):
    time.sleep(conf.get("reply_delay", 0))
    first = tail[1] not in tried
    tried.add(tail[1])
    once = first and tail[1] in conf.get("reply_fail_once", [])
    if once or (conf.get("reply_fail") == tail[0] and tail[1] in conf.get("reply_fail_ids", [tail[1]])):
        if tail[1] in conf.get("reply_landed", []):
            settle(session, tail[0], tail[1])
            if not conf.get("reply_quiet"):
                data = {"sessionID": session, "requestID": tail[1]}
                threading.Timer(conf.get("reply_event_delay", 0), emit, ("permission.replied", data)).start()
        return handler.reply(500, {"name": "UnknownError", "message": "database is locked"})
    settle(session, tail[0], tail[1])
    with open(os.path.join(conf["log"], "order"), "a") as out:
        out.write(f"{tail[0]}\n")
    handler.reply(204, None)
