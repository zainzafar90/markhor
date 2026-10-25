#!/usr/bin/env python3
# Fake `opencode serve` (v2 /api shapes); reads ./fake-opencode.json: log dir, scenario
# {events, messages}, start "hang", grandchild, prefix (new session ids), existing sessions' permissions, agent.
# Steps: {emit, data} | {pending, kind?} | {sleep} | {drop} | {wait} | {exit};
# pending asks: fake_asks.py. History: fake_history.py. Steers: fake_inbox.py.
import base64
import json
import os
import queue
import subprocess
import sys
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from urllib.parse import unquote

sys.dont_write_bytecode = True  # keep tests/fixtures clean
from fake_asks import held, hold, settle, signal  # noqa: E402
from fake_history import fill, page  # noqa: E402
from fake_inbox import inbox_step, steer_prompt  # noqa: E402

conf = json.load(open("fake-opencode.json"))


def note(name, text, mode="a"):
    with open(os.path.join(conf["log"], name), mode) as out:
        out.write(text)


note("args", "\n".join(sys.argv[1:]) + "\n", "w")
note("pid", f"{os.getpid()}\n", "w")
password = os.environ.get("OPENCODE_PASSWORD", "")
note("env", json.dumps({
    "set": bool(password),
    "same": password == os.environ.get("OPENCODE_SERVER_PASSWORD"),
    "client": os.environ.get("OPENCODE_CLIENT"),
}), "w")

if conf.get("start") == "hang":
    time.sleep(120)
    sys.exit(0)

if conf.get("grandchild"):
    note("grandchild", f"{subprocess.Popen(['sleep', '60']).pid}\n", "w")

scenario = json.load(open(conf["scenario"]))
expected = "Basic " + base64.b64encode(f"opencode:{password}".encode()).decode()
port = int(sys.argv[sys.argv.index("--port") + 1])
lock = threading.Lock()
subscribers = []
sessions = {}


def emit(kind, data):
    if kind == "permission.asked":
        hold("permission", data)
    elif kind == "form.created":
        hold("form", data["form"])
    frame = json.dumps({"id": f"evt_{time.time_ns()}", "type": kind, "data": data})
    with lock:
        for subscriber in subscribers:
            subscriber.put(f"data: {frame}\n\n")


def drop():
    with lock:
        for subscriber in subscribers:
            subscriber.put(None)
        subscribers.clear()


def run(session):
    for step in scenario["events"]:
        if inbox_step(step, session, emit):
            continue
        if "emit" in step:
            emit(step["emit"], fill(step.get("data", {}), session))
        elif "pending" in step:
            hold(step.get("kind", "permission"), fill(step["pending"], session))
        elif "sleep" in step:
            time.sleep(step["sleep"])
        elif "drop" in step:
            drop()
        elif step.get("wait") == "subscriber":
            deadline = time.time() + 10
            while not subscribers and time.time() < deadline:
                time.sleep(0.02)
        elif "wait" in step:
            signal(session, step["wait"]).wait(10)
        elif "exit" in step:
            time.sleep(0.1)
            os._exit(step["exit"])

class Handler(BaseHTTPRequestHandler):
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

    def route(self, method):
        length = int(self.headers.get("Content-Length") or 0)
        raw = self.rfile.read(length) if length else b""
        body = json.loads(raw) if raw else None
        note("requests.jsonl", json.dumps({
            "method": method, "path": self.path, "body": body,
            "directory": self.headers.get("x-opencode-directory"),
        }) + "\n")
        if self.headers.get("Authorization") != expected:
            return self.reply(401, {"name": "UnauthorizedError"})
        parts = self.path.split("?")[0].strip("/").split("/")
        if parts == ["api", "info"]:
            return self.reply(200, {"version": "2.0.32", "pid": os.getpid(), "urls": [], "paths": {"tmp": "/tmp"}})
        if parts == ["api", "model", "default"]:
            # like OpenCode: no directory means the server's own folder
            folder = unquote(self.headers.get("x-opencode-directory") or os.getcwd())
            return self.reply(200, {"data": {"providerID": "opencode", "id": conf.get("defaults", {}).get(folder, "base")}})
        if parts == ["api", "event"]:
            return self.stream()
        if parts == ["api", "session"] and method == "POST":
            with lock:
                session = f"{conf.get('prefix', 'ses_fake')}{len(sessions) + 1}"
                sessions[session] = body
            return self.reply(200, {"data": {"id": session, "model": (body or {}).get("model")}})
        if len(parts) < 3 or parts[:2] != ["api", "session"]:
            return self.reply(404, {"name": "NotFound"})
        session, tail = parts[2], parts[3:]
        known = session in sessions or session.startswith("ses_existing")
        if not known:
            return self.reply(404, {"_tag": "SessionNotFoundError", "sessionID": session, "message": "no session"})
        if not tail and method == "PATCH":
            sessions[session] = {**(sessions.get(session) or {}), **body}
            return self.reply(204, None)
        if not tail:
            saved = sessions.get(session) or {}
            rules = saved.get("permissions", conf.get("permissions", []))
            model = saved.get("model") or {"providerID": "opencode", "id": "muse"}
            return self.reply(200, {"data": {"id": session, "model": model, "permissions": rules, "agent": saved.get("agent", conf.get("agent"))}})
        if tail in (["model"], ["agent"]):
            sessions[session] = {**(sessions.get(session) or {}), tail[0]: body[tail[0]]}
            return self.reply(204 if tail == ["agent"] else 200, {"data": {"id": session}})
        if tail == ["message"]:
            listed = page(fill(scenario.get("messages", []), session), self.path)
            return self.reply(200, listed) if listed else self.reply(400, {"_tag": "InvalidCursorError"})
        if tail == ["interrupt"]:
            signal(session, "interrupt").set()
            return self.reply(200, {"interrupted": True})
        asks = tail and tail[0] in ("permission", "form")
        if asks and len(tail) == 1 and method == "GET":
            return self.reply(200, {"data": held(session, tail[0])})
        if asks and len(tail) in (2, 3) and method != "GET":
            settle(session, tail[0], tail[1])
            return self.reply(204, None)
        if tail == ["prompt"] and (body or {}).get("delivery") == "steer":
            return steer_prompt(self, session, body, emit, conf)
        if tail[:1] == ["inbox"] and method == "DELETE":
            return self.reply(204, None)
        if tail in (["prompt"], ["compact"]):
            item = {"id": f"msg_user_{session}", "type": "user"} if tail == ["prompt"] else {"id": f"msg_compact_{session}"}
            self.reply(200, {"data": {**item, "sessionID": session, "delivery": "queue"}})
            threading.Thread(target=run, args=(session,), daemon=True).start()
            return None
        return self.reply(404, {"name": "NotFound"})

    def stream(self):
        mine = queue.Queue()
        # Subscribe before the head: the adapter treats the head as subscribed.
        with lock:
            subscribers.append(mine)
        self.send_response(200)
        self.send_header("Content-Type", "text/event-stream")
        self.send_header("Transfer-Encoding", "chunked")
        self.end_headers()
        self.chunk(b'data: {"id":"evt_0","type":"server.connected","data":{}}\n\n')
        while (frame := mine.get()) is not None:
            self.chunk(frame.encode())
        self.wfile.write(b"0\r\n\r\n")
        self.close_connection = True

    def chunk(self, data):
        self.wfile.write(f"{len(data):x}\r\n".encode() + data + b"\r\n")
        self.wfile.flush()


for verb in ("GET", "POST", "DELETE", "PATCH"):
    setattr(Handler, f"do_{verb}", lambda self, verb=verb: self.route(verb))
ThreadingHTTPServer.daemon_threads = True
server = ThreadingHTTPServer(("127.0.0.1", port), Handler)
print(f"server listening on http://127.0.0.1:{server.server_address[1]}", flush=True)
server.serve_forever()
