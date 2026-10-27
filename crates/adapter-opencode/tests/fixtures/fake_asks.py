# Pending asks and wait signals for fake-opencode.py: permissions and forms
# stay listed (GET .../permission, .../form) until replied or cancelled; conf "reply_delay"
# slows a reply; "reply_fail" (a kind) answers it 500, settling it first when "reply_landed".
import os
import threading
import time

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


def answer_ask(handler, conf, session, tail, emit):
    time.sleep(conf.get("reply_delay", 0))
    if conf.get("reply_fail") == tail[0]:
        if conf.get("reply_landed"):
            settle(session, tail[0], tail[1])
            emit("permission.replied", {"sessionID": session, "requestID": tail[1]})
        return handler.reply(500, {"name": "UnknownError", "message": "database is locked"})
    settle(session, tail[0], tail[1])
    with open(os.path.join(conf["log"], "order"), "a") as out:
        out.write(f"{tail[0]}\n")
    handler.reply(204, None)
