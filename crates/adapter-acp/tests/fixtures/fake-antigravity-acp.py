#!/usr/bin/env python3
"""A scripted Antigravity-like ACP server. argv[1] names a JSON scenario file.

Scenario keys: marker (file whose presence means signed in), log, methods,
authenticate_error, authenticate_sleep, env_log, auth_url
(handed to the BROWSER command, as Python webbrowser does), stdout_url
(printed on stdout as agy does).
"""
import json
import os
import shlex
import subprocess
import sys
import time

cfg = json.load(open(sys.argv[1]))
log = open(cfg["log"], "a")
METHODS = cfg.get("methods", [
    {"id": "oauth-personal", "name": "Log in with Google"},
    {"id": "gemini-api-key", "name": "Gemini API key"},
])


def send(obj):
    sys.stdout.write(json.dumps(obj) + "\n")
    sys.stdout.flush()


def reply(msg_id, result):
    send({"jsonrpc": "2.0", "id": msg_id, "result": result})


def fail(msg_id, code, message):
    send({"jsonrpc": "2.0", "id": msg_id, "error": {"code": code, "message": message}})


def signed_in():
    return os.path.exists(cfg["marker"])


def authenticate(msg_id, params):
    if cfg.get("authenticate_error"):
        return fail(msg_id, -32603, cfg["authenticate_error"])
    if cfg.get("stdout_url"):
        sys.stdout.write("Open the following link to authenticate the ACP server: " + cfg["stdout_url"] + "\n")
        sys.stdout.flush()
    if cfg.get("auth_url"):
        browser = [a.replace("%s", cfg["auth_url"]) for a in shlex.split(os.environ["BROWSER"])]
        subprocess.run(browser, check=True)
    time.sleep(cfg.get("authenticate_sleep", 0))
    open(cfg["marker"], "w").write(params.get("methodId", ""))
    reply(msg_id, {})


def handle(method, msg_id, params):
    if method == "initialize":
        reply(msg_id, {"protocolVersion": 1, "authMethods": METHODS,
                       "agentInfo": {"name": "antigravity-acp"}})
    elif method == "session/new" and not signed_in():
        fail(msg_id, -32000, "Authentication required")
    elif method == "session/new":
        reply(msg_id, {"sessionId": "agy-1"})
    elif method == "authenticate":
        authenticate(msg_id, params)


with open(cfg["env_log"], "w") as env_log:
    json.dump({"cwd": os.getcwd(), "gemini_home": os.environ.get("GEMINI_HOME")}, env_log)

for line in sys.stdin:
    log.write(line)
    log.flush()
    message = json.loads(line)
    handle(message.get("method"), message.get("id"), message.get("params") or {})
