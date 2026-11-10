#!/usr/bin/env python3
# Fake `opencode serve` (v2 /api shapes); reads ./fake-opencode.json: log dir, scenario
# {events, messages}, start "hang", grandchild, prefix (new session ids), existing sessions' permissions, agent,
# error (fills an "{{error}}" field), fill ({{key}} values for messages), prompt_failure (taken|lost: 500; gone: existing sessions 404).
# mcp_delay (seconds before /api/mcp replies), mcp_data, shell (fake_shell.py), command_list (GET /api/command verbatim), models_by_dir (GET /api/model per location[directory]).
# busy ({session, polls} for /api/session/active, or "active_data" verbatim; active "fail": 500), reply_delay (ask replies).
# Steps: {emit, data} | {pending, kind?} | {sleep} | {drop} | {wait} | {stop} | {exit};
# pending asks: fake_asks.py. History: fake_history.py. Steers: fake_inbox.py. Event stream: fake_stream.py.
import base64
import json
import os
import signal as sig
import subprocess
import sys
import time
from http.server import ThreadingHTTPServer
from urllib.parse import parse_qs, unquote, urlsplit

sys.dont_write_bytecode = True  # keep tests/fixtures clean
from fake_asks import answer_ask, held, hold, signal  # noqa: E402
from fake_history import fill, page  # noqa: E402
from fake_http import JsonHandler, fork_session, interrupt_reply, prompt_reply  # noqa: E402
from fake_shell import shell_output, shell_step  # noqa: E402
from fake_inbox import cancel_steer, inbox_step, steer_prompt  # noqa: E402
from fake_stream import drop, emit, lock, stall, subscribers  # noqa: E402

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

if conf.get("start") == "fail":
    sys.stderr.buffer.write(b"Error: \xffopencode.json is invalid\n")
    sys.stderr.flush()
    time.sleep(0.2)
    sys.exit(2)

if conf.get("start") == "hang":
    time.sleep(120)
    sys.exit(0)

if conf.get("grandchild"):
    note("grandchild", f"{subprocess.Popen(['sleep', '60']).pid}\n", "w")

scenario = json.load(open(conf["scenario"]))
expected = "Basic " + base64.b64encode(f"opencode:{password}".encode()).decode()
port = int(sys.argv[sys.argv.index("--port") + 1])
sessions = {}
prompted = {}


def busy(spec):
    # {session, polls}: listed as busy for the first `polls` checks
    if not spec or spec["polls"] <= 0:
        return {}
    spec["polls"] -= 1
    for event in conf.get("busy_events", []):
        emit(event["type"], event["data"])
    return {spec["session"]: {"type": "busy"}}


def run(session):
    for step in scenario["events"]:
        if inbox_step(step, session, emit) or shell_step(step):
            continue
        if "emit" in step:
            data = fill(step.get("data", {}), session)
            if data.get("error") == "{{error}}":
                data["error"] = conf["error"]
            emit(step["emit"], data)
        elif "pending" in step:
            hold(step.get("kind", "permission"), fill(step["pending"], session))
        elif "sleep" in step:
            time.sleep(step["sleep"])
        elif "drop" in step:
            drop()
        elif "stall" in step:
            stall()
        elif step.get("wait") == "subscriber":
            deadline = time.time() + 10
            while not subscribers and time.time() < deadline:
                time.sleep(0.02)
        elif "wait" in step:
            signal(session, step["wait"]).wait(10)
        elif "stderr" in step:
            sys.stderr.buffer.write(step["stderr"].encode("utf-8", "surrogateescape") + b"\xff\n")
            sys.stderr.flush()
        elif "stop" in step:
            os.kill(os.getpid(), sig.SIGSTOP)
        elif "exit" in step:
            time.sleep(0.1)
            os._exit(step["exit"])

class Handler(JsonHandler):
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
            return self.reply(200, {"version": conf.get("version", "2.0.32"), "pid": os.getpid(), "urls": [], "paths": {"tmp": "/tmp"}})
        if parts == ["api", "model", "default"]:
            # like OpenCode: no directory means the server's own folder
            folder = unquote(self.headers.get("x-opencode-directory") or os.getcwd())
            return self.reply(200, {"data": {"providerID": "opencode", "id": conf.get("defaults", {}).get(folder, "base")}})
        if parts == ["api", "model"]:
            # like OpenCode: the folder is the location query, else the server's own
            asked = parse_qs(urlsplit(self.path).query).get("location[directory]", [os.getcwd()])[0]
            return self.reply(200, {"location": {"directory": asked}, "data": conf.get("models_by_dir", {}).get(asked, [])})
        if parts == ["api", "command"]:
            return self.reply(200, conf.get("command_list", {"data": []}))
        if parts == ["api", "mcp"]:
            if "mcp_data" not in conf:
                return self.reply(404, {})
            time.sleep(conf.get("mcp_delay", 0))
            return self.reply(200, {"data": conf["mcp_data"]})
        if parts[:2] == ["api", "shell"] and parts[3:] == ["output"]:
            return self.reply(*shell_output(conf, parts[2], self.path))
        if parts == ["api", "event"]:
            return self.stream(subscribers, lock)
        if parts == ["api", "session"] and method == "POST":
            with lock:
                session = f"{conf.get('prefix', 'ses_fake')}{len(sessions) + 1}"
                sessions[session] = body
            return self.reply(200, {"data": {"id": session, "model": (body or {}).get("model")}})
        if parts == ["api", "session", "active"]:
            failed = conf.get("active") == "fail"
            status = 500 if failed else conf.get("busy_status", 200)
            return self.reply(status, {"data": conf.get("active_data", busy(conf.get("busy")))})
        if len(parts) < 3 or parts[:2] != ["api", "session"]:
            return self.reply(404, {"name": "NotFound"})
        session, tail = parts[2], parts[3:]
        if session.startswith("ses_broken"):
            return self.reply(500, {"name": "UnknownError", "message": "database is locked"})
        known = session in sessions or session.startswith(("ses_existing", *(f"{s}_" for s in sessions)))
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
        if tail == ["fork"] and method == "POST": return self.reply(200, fork_session(sessions, lock, session, body, conf))
        if tail == ["move"] and method == "POST":
            return self.reply(204, None)
        if tail in (["model"], ["agent"]):
            sessions[session] = {**(sessions.get(session) or {}), tail[0]: body[tail[0]]}
            return self.reply(204 if tail == ["agent"] else 200, {"data": {"id": session}})
        if tail == ["message"]:
            time.sleep(conf.get("message_delay", 0))
            extra = {**conf.get("fill", {}), **({"user": prompted[session]} if session in prompted else {})}
            shown = scenario.get("messages", []) if session in prompted else scenario.get("messages_before", scenario.get("messages", []))
            listed = page(fill(shown, session, extra), self.path)
            return self.reply(200, listed) if listed else self.reply(400, {"_tag": "InvalidCursorError"})
        if tail == ["interrupt"]:
            return interrupt_reply(self, conf, session, signal)
        asks = tail and tail[0] in ("permission", "form")
        if asks and len(tail) == 1 and method == "GET":
            return self.reply(200, {"data": held(session, tail[0])})
        if asks and len(tail) in (2, 3) and method != "GET":
            return answer_ask(self, conf, session, tail, emit)
        if tail == ["prompt"] and (body or {}).get("delivery") == "steer":
            return steer_prompt(self, session, body, emit, conf)
        if tail[:1] == ["inbox"] and method == "DELETE":
            return cancel_steer(self, session, unquote(tail[1]), conf)
        if tail in (["prompt"], ["compact"], ["command"]):
            user, failure = (body or {}).get("id") or f"msg_user_{session}", conf.get("prompt_failure")
            if failure == "lost":
                return self.reply(500, {"name": "UnknownError"})
            if failure == "gone" and session.startswith("ses_existing"):
                return self.reply(404, {"_tag": "SessionNotFoundError", "sessionID": session, "message": "no session"})
            prompted[session] = user
            return prompt_reply(self, conf, session, user, tail, run)
        return self.reply(404, {"name": "NotFound"})

ThreadingHTTPServer.daemon_threads = True
server = ThreadingHTTPServer(("127.0.0.1", port), Handler)
print(f"server listening on http://127.0.0.1:{server.server_address[1]}", flush=True)
server.serve_forever()
