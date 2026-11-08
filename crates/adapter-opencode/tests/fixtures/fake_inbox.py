# Steer inbox for fake-opencode.py: a `delivery: "steer"` prompt is enqueued
# (conf "steer": "reject" refuses it, "hang" never answers, "fail" stores it then answers 500;
# "steer_delay" holds the reply);
# step {steers: n} waits for n steer POSTs, {inbox: delivered|cancelled} settles the oldest
# enqueued steer. DELETE takes back an enqueued steer (404 if absent, conf "cancel": "fail" 500)
# and logs "deleted|missing <id>" to log/inbox.
import os
import threading
import time

cond = threading.Condition()
posted = {}
queued = {}


def log(conf, name, text):
    with open(os.path.join(conf["log"], name), "a") as out:
        out.write(text)


def count(session):
    with cond:
        posted[session] = posted.get(session, 0) + 1
        cond.notify_all()


def steer_prompt(handler, session, body, emit, conf):
    log(conf, "order", "steer\n")
    late = conf.get("steer") == "hang" or conf.get("steer_delay")
    if late:
        # the scenario may end while this POST runs
        count(session)
        time.sleep(30 if conf.get("steer") == "hang" else conf["steer_delay"])
        if conf.get("steer") == "hang":
            return
    if conf.get("steer") == "reject":
        handler.reply(409, {"_tag": "SessionBusyError", "message": "steer refused"})
    else:
        item = {"type": "user", "payload": {"text": body["text"]}, "delivery": "steer"}
        with cond:
            queued.setdefault(session, []).append(body["id"])
        if conf.get("steer") == "fail":
            handler.reply(500, {"name": "UnknownError", "message": "reply lost"})
        else:
            handler.reply(200, {"data": {**item, "id": body["id"], "sessionID": session}})
        emit("session.inbox.enqueued", {"sessionID": session, "inboxID": body["id"], "item": item})
    if not late:
        count(session)


def cancel_steer(handler, session, inbox, conf):
    time.sleep(conf.get("cancel_delay", 0))
    if conf.get("cancel") == "fail":
        return handler.reply(500, {"name": "UnknownError", "message": "database is locked"})
    with cond:
        found = inbox in queued.get(session, [])
        if found:
            queued[session].remove(inbox)
    log(conf, "inbox", f"{'deleted' if found else 'missing'} {inbox}\n")
    handler.reply(204 if found else 404, {"name": "NotFound"})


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
