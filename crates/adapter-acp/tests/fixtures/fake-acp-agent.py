#!/usr/bin/env python3
"""A scripted ACP agent for tests. Reads its scenario from the JSON file named by argv[1]."""
import json
import os
import subprocess
import sys
import time

cfg = json.load(open(sys.argv[1]))
log = open(cfg["log"], "a")
cancelled = False
mode = (cfg.get("modes") or {}).get("current")


def send(obj):
    sys.stdout.write(json.dumps(obj) + "\n")
    sys.stdout.flush()


def reply(msg_id, result):
    send({"jsonrpc": "2.0", "id": msg_id, "result": result})


def fail(msg_id, code, message):
    send({"jsonrpc": "2.0", "id": msg_id, "error": {"code": code, "message": message}})


def update(session, payload):
    send({"jsonrpc": "2.0", "method": "session/update",
          "params": {"sessionId": session, "update": payload}})


def read():
    line = sys.stdin.readline()
    if not line:
        return None
    log.write(line if line.endswith("\n") else line + "\n")
    log.flush()
    return json.loads(line)


def wait_for_response(msg_id):
    global cancelled
    while True:
        msg = read()
        if msg is None:
            os._exit(0)
        if msg.get("method") == "session/cancel":
            cancelled = True
        if "method" not in msg and msg.get("id") == msg_id:
            return msg


def wait_for_cancel():
    global cancelled
    while not cancelled:
        msg = read()
        if msg is None:
            os._exit(0)
        if msg.get("method") == "session/cancel":
            cancelled = True


def initialize(msg_id):
    if cfg.get("auth_required_at") == "initialize":
        return fail(msg_id, -32000, "Authentication required")
    caps = {"loadSession": cfg.get("load_session", False),
            "promptCapabilities": {"image": cfg.get("image", False)}}
    session_caps = {}
    if cfg.get("resume"):
        session_caps["resume"] = {}
    if cfg.get("close"):
        session_caps["close"] = {}
    if session_caps:
        caps["sessionCapabilities"] = session_caps
    if cfg.get("v2_shape"):
        return reply(msg_id, {"protocolVersion": cfg.get("protocol_version", 2),
                              "info": {"name": "newer", "version": "1"}, "capabilities": {}})
    reply(msg_id, {"protocolVersion": cfg.get("protocol_version", 1),
                   "agentInfo": {"name": cfg.get("agent_name", "hermes-agent"), "version": "1"},
                   "agentCapabilities": caps,
                   "authMethods": cfg.get("auth_methods", []),
                   "_meta": cfg.get("init_meta")})


def with_modes(result):
    if cfg.get("modes"):
        result["modes"] = {"currentModeId": mode,
                           "availableModes": [{"id": m, "name": m}
                                              for m in cfg["modes"]["available"]]}
    return result


def model_option(conf, current):
    choices = [{"value": m, "name": m} for m in conf["available"]]
    if conf.get("grouped"):
        choices = [{"group": "all", "name": "All", "options": choices}]
    return {"id": conf["id"], "name": "Model", "category": "model", "type": "select",
            "currentValue": current, "options": choices}


def new_session(msg_id):
    if cfg.get("auth_required_at") == "session/new":
        return fail(msg_id, -32000, "Authentication required")
    session = cfg.get("session_id", "agent-session-1")
    result = {"sessionId": session}
    if "models" in cfg:
        result["models"] = {"currentModelId": cfg["models"]["current"],
                            "availableModels": [{"modelId": m, "name": m}
                                                for m in cfg["models"]["available"]]}
    if "model_config" in cfg:
        conf = cfg["model_config"]
        result["configOptions"] = [model_option(conf, conf["current"])]
    if cfg.get("close_stdin"):
        os.close(0)
    reply(msg_id, with_modes(result))
    if cfg.get("close_stdin"):
        time.sleep(60)
    if "ask_after_new" in cfg:
        send({"jsonrpc": "2.0", "id": 902, "method": cfg["ask_after_new"], "params": {}})
        wait_for_response(902)
    if "commands" in cfg:
        update(session, {"sessionUpdate": "available_commands_update",
                         "availableCommands": cfg["commands"]})


def restore(msg_id, params):
    if cfg.get("restore_error"):
        return fail(msg_id, cfg["restore_error"]["code"], cfg["restore_error"]["message"])
    for payload in cfg.get("load_replay", []):
        update(params["sessionId"], payload)
    time.sleep(cfg.get("restore_sleep", 0))
    if cfg.get("load_never_answers"):
        # like Antigravity: replays, then answers only after the next request
        following = read()
        if following and following.get("method") == "session/prompt":
            prompt(following["id"], following["params"])
        return reply(msg_id, with_modes({}))
    reply(msg_id, with_modes({}))


def prompt(msg_id, params):
    session = params["sessionId"]
    text = params["prompt"][0].get("text", "")
    for step in cfg.get("prompt", []):
        if "update" in step:
            update(session, step["update"])
        elif "echo" in step:
            update(session, {"sessionUpdate": "agent_message_chunk",
                             "content": {"type": "text", "text": "you said: " + text}})
        elif "request" in step:
            send({"jsonrpc": "2.0", "id": 900, "method": step["request"]["method"],
                  "params": step["request"].get("params", {})})
            wait_for_response(900)
        elif "permission" in step:
            body = dict(step["permission"])
            body.setdefault("sessionId", session)
            send({"jsonrpc": "2.0", "id": 901, "method": "session/request_permission",
                  "params": body})
            wait_for_response(901)
        elif "sleep" in step:
            time.sleep(step["sleep"])
        elif "foreign" in step:
            update("someone-elses", step["foreign"])
        elif "mode_update" in step:
            update(session, {"sessionUpdate": "current_mode_update",
                             "currentModeId": step["mode_update"]})
        elif "orphan" in step:
            child = subprocess.Popen(["sleep", "60"], stdin=subprocess.DEVNULL,
                                     stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            open(step["orphan"], "w").write(str(child.pid))
        elif "die" in step:
            os._exit(step["die"])
        elif "wait_cancel" in step:
            wait_for_cancel()
        elif "error" in step:
            return fail(msg_id, step["error"]["code"], step["error"]["message"])
        elif "stop" in step:
            return reply(msg_id, {"stopReason": step["stop"]})
    reply(msg_id, {"stopReason": "cancelled" if cancelled else "end_turn"})


if "info" in cfg:
    with open(cfg["info"], "w") as info:
        json.dump({"argv": sys.argv, "cwd": os.getcwd(), "pgid": os.getpgrp(), "pid": os.getpid(),
                   "env": dict(os.environ)}, info)

while True:
    msg = read()
    if msg is None:
        if "saved" in cfg:
            open(cfg["saved"], "w").write("saved")
        time.sleep(cfg.get("linger_on_eof", 0))
        break
    method, msg_id = msg.get("method"), msg.get("id")
    if method == "initialize":
        initialize(msg_id)
    elif method == "session/new":
        new_session(msg_id)
    elif method in ("session/load", "session/resume"):
        restore(msg_id, msg["params"])
    elif method == "session/close":
        if cfg.get("close_error"):
            fail(msg_id, -32000, "cannot close")
        else:
            reply(msg_id, {})
    elif method == "session/set_model":
        time.sleep(cfg.get("set_model_sleep", 0))
        if cfg.get("mode_on_set_model"):
            update(cfg.get("mode_session", msg["params"]["sessionId"]), {"sessionUpdate": "current_mode_update",
                                                "currentModeId": cfg["mode_on_set_model"]})
        if cfg.get("config_mode_on_set_model"):
            update(msg["params"]["sessionId"], {
                "sessionUpdate": "config_option_update",
                "configOptions": [{"id": "mode", "name": "Mode", "category": "mode",
                                   "type": "select", "currentValue": cfg["config_mode_on_set_model"],
                                   "options": []}]})
        reply(msg_id, {})
    elif method == "session/set_config_option":
        conf = cfg["model_config"]
        reply(msg_id, {"configOptions": [model_option(conf, msg["params"]["value"])]})
    elif method == "session/set_mode":
        if cfg.get("set_mode_error"):
            fail(msg_id, -32000, "no such mode")
        else:
            mode = msg["params"]["modeId"]
            reply(msg_id, {})
    elif method == "session/prompt":
        prompt(msg_id, msg["params"])
    elif method == "session/cancel":
        cancelled = True
