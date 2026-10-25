# HTTP plumbing for fake-opencode.py: JSON replies, chunked frames, verbs.
import json
import os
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
    handler.reply(200, {"data": {**item, "sessionID": session, "delivery": "queue"}})
    if not delay:
        threading.Thread(target=run, args=(session,), daemon=True).start()


def interrupt_reply(handler, conf, session, signal):
    time.sleep(conf.get("interrupt_delay", 0))
    interrupted = conf.get("interrupt_result", True)
    if interrupted:
        signal(session, "interrupt").set()
    with open(os.path.join(conf["log"], "interrupt-result"), "w") as out:
        out.write(json.dumps(interrupted))
    handler.reply(200, {"interrupted": interrupted})
