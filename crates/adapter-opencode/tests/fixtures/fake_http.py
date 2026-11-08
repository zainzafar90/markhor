# HTTP plumbing for fake-opencode.py: JSON replies, the event stream, verbs.
import json
import os
import queue
import threading
import time
from http.server import BaseHTTPRequestHandler


class JsonHandler(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def log_message(self, *args):
        pass

    def reply(self, status, body):
        data = b"" if status == 204 else json.dumps(body).encode()
        self.send_response(status)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def chunk(self, data):
        self.wfile.write(f"{len(data):x}\r\n".encode() + data + b"\r\n")
        self.wfile.flush()

    def stream(self, subscribers, lock):
        mine = queue.Queue()
        # Subscribe before the head: the adapter treats the head as subscribed.
        with lock:
            subscribers.append(mine)
        self.send_response(200)
        self.send_header("Content-Type", "text/event-stream")
        self.send_header("Transfer-Encoding", "chunked")
        self.end_headers()
        self.chunk(b'data: {"id":"evt_0","type":"server.connected","data":{}}\n\n')
        while True:
            try:
                frame = mine.get(timeout=0.2)
            except queue.Empty:
                # OpenCode 2.x keeps idle streams alive with comments
                self.chunk(b": heartbeat\n\n")
                continue
            if frame is False:
                time.sleep(30)
                break
            if frame is None:
                break
            self.chunk(frame.encode())
        self.wfile.write(b"0\r\n\r\n")
        self.close_connection = True

    def do_GET(self):
        self.route("GET")

    def do_POST(self):
        self.route("POST")

    def do_DELETE(self):
        self.route("DELETE")

    def do_PATCH(self):
        self.route("PATCH")


def prompt_reply(handler, conf, session, user, tail, run):
    delay = conf.get("prompt_reply_delay", 0)
    if delay:
        threading.Thread(target=run, args=(session,), daemon=True).start()
        time.sleep(delay)
    item = {"id": user, "type": "user"} if tail == ["prompt"] else {"id": f"msg_compact_{session}"}
    status = 500 if conf.get("prompt_failure") in ("taken", "lost") else 200
    handler.reply(status, {"data": {**item, "sessionID": session, "delivery": "queue"}})
    if not delay:
        threading.Thread(target=run, args=(session,), daemon=True).start()


def interrupt_reply(handler, conf, session, signal):
    time.sleep(conf.get("interrupt_delay", 0))
    interrupted = conf.get("interrupt_result", True)
    if session.endswith(("_child", "_grand")):
        interrupted = conf.get("child_interrupt_result", interrupted)
    if interrupted:
        signal(session, "interrupt").set()
    with open(os.path.join(conf["log"], "interrupt-result"), "w") as out:
        out.write(json.dumps(interrupted))
    handler.reply(200, {"interrupted": interrupted})


def fork_session(sessions, lock, session, body, conf):
    # a new session that remembers where it came from and the cut
    with lock:
        forked = f"{conf.get('fork_prefix', 'ses_fork')}{len(sessions) + 1}"
        source = sessions.get(session) or {}
        sessions[forked] = {**source, "forked_from": session, "before": (body or {}).get("before")}
    data = {"id": forked, "model": source.get("model"), "permissions": conf.get("permissions", [])}
    if "fork_directory" in conf:
        data["location"] = {"directory": conf["fork_directory"]}
    return {"data": data}
