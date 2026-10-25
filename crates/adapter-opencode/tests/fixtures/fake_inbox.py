# Steer inbox for fake-opencode.py: a `delivery: "steer"` prompt is enqueued
# (conf "steer": "reject" refuses it); step {steers: n} waits for n steer POSTs,
# {inbox: delivered|cancelled} settles the oldest enqueued steer.
import threading

cond = threading.Condition()
posted = {}
queued = {}


def steer_prompt(handler, session, body, emit, conf):
    if conf.get("steer") == "reject":
        handler.reply(409, {"_tag": "SessionBusyError", "message": "steer refused"})
    else:
        item = {"type": "user", "payload": {"text": body["text"]}, "delivery": "steer"}
        with cond:
            queued.setdefault(session, []).append(body["id"])
        handler.reply(200, {"data": {**item, "id": body["id"], "sessionID": session}})
        emit("session.inbox.enqueued", {"sessionID": session, "inboxID": body["id"], "item": item})
    with cond:
        posted[session] = posted.get(session, 0) + 1
        cond.notify_all()


def inbox_step(step, session, emit):
    if "steers" in step:
        with cond:
            cond.wait_for(lambda: posted.get(session, 0) >= step["steers"], 10)
    elif "inbox" in step:
        with cond:
            inbox = queued.get(session, []).pop(0)
        emit(f"session.inbox.{step['inbox']}", {"sessionID": session, "inboxID": inbox})
    else:
        return False
    return True
