#!/usr/bin/env python3
"""Runs the GPUI spike's scripted measurements against a fresh `markhor serve --harness fake`."""

import argparse
import json
import os
import re
import secrets
import subprocess
import sys
import threading
import time
import urllib.request

OPEN_URL = re.compile(r"^http://(127\.0\.0\.1:\d+)/#token=([0-9a-zA-Z]+)$")
REQUEST_TIMEOUT_S = 15
RUN_TIMEOUT_S = 240


def uuid_v7() -> str:
    raw = bytearray(int(time.time() * 1000).to_bytes(6, "big") + secrets.token_bytes(10))
    raw[6] = (raw[6] & 0x0F) | 0x70
    raw[8] = (raw[8] & 0x3F) | 0x80
    text = raw.hex()
    return f"{text[:8]}-{text[8:12]}-{text[12:16]}-{text[16:20]}-{text[20:]}"


def start_server(markhor: str, data_dir: str, web_dir: str):
    args = [markhor, "serve", "--harness", "fake", "--bind", "127.0.0.1:0", "--data-dir", data_dir, "--web-dir", web_dir]
    env = {**os.environ, "RUST_LOG": "warn"}
    server = subprocess.Popen(args, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, env=env)
    for line in server.stdout:
        match = OPEN_URL.match(line.strip())
        if match:
            return server, f"http://{match[1]}", match[2]
    server.kill()
    raise RuntimeError("markhor exited before printing its URL")


def call(origin: str, token: str, method: str, path: str, body=None):
    data = None if body is None else json.dumps(body).encode()
    request = urllib.request.Request(f"{origin}{path}", data=data, method=method)
    request.add_header("Authorization", f"Bearer {token}")
    request.add_header("Content-Type", "application/json")
    with urllib.request.urlopen(request, timeout=REQUEST_TIMEOUT_S) as response:
        return json.loads(response.read())


def chat_status(origin: str, token: str, chat: str) -> str:
    reply = call(origin, token, "GET", "/v1/conversations")
    return next((c["status"] for c in reply["conversations"] if c["conversation_id"] == chat), "missing")


def wait_idle(origin: str, token: str, chat: str, timeout_s: float = 120) -> None:
    deadline = time.time() + timeout_s
    while chat_status(origin, token, chat) != "idle":
        if time.time() > deadline:
            raise RuntimeError(f"chat {chat} did not go idle")
        time.sleep(0.5)


def sample_rss(pid: int, out: list, stop: threading.Event) -> None:
    while not stop.is_set():
        result = subprocess.run(["ps", "-o", "rss=", "-p", str(pid)], capture_output=True, text=True)
        if result.stdout.strip():
            out.append(int(result.stdout.strip()))
        stop.wait(0.5)


def run_spike(spike: str, env: dict, on_ready=None) -> dict:
    spawned_unix_ms = time.time() * 1000
    child = subprocess.Popen([spike], stdout=subprocess.PIPE, text=True, env={**os.environ, **env})
    rss: list = []
    stop = threading.Event()
    sampler = threading.Thread(target=sample_rss, args=(child.pid, rss, stop))
    sampler.start()
    timer = threading.Timer(RUN_TIMEOUT_S, child.kill)
    timer.start()
    result = None
    try:
        for line in child.stdout:
            if line.startswith("SPIKE_READY") and on_ready:
                on_ready()
            if line.startswith("SPIKE_RESULT "):
                result = json.loads(line[len("SPIKE_RESULT "):])
        child.wait()
    finally:
        timer.cancel()
        stop.set()
        sampler.join()
        if child.poll() is None:
            child.kill()
    if result is None:
        raise RuntimeError(f"spike exited {child.returncode} without a result ({env.get('SPIKE_SCRIPT')})")
    result["spawned_unix_ms"] = spawned_unix_ms
    result["rss_kib"] = rss
    return result


def run_web(env: dict) -> list:
    script = os.path.join(os.path.dirname(os.path.abspath(__file__)), "web-compare.ts")
    output = subprocess.run(["node", script], env={**os.environ, **env}, capture_output=True, text=True, timeout=1800)
    if output.returncode:
        raise RuntimeError(f"web-compare failed: {output.stderr[-2000:]}")
    return [json.loads(line[11:]) for line in output.stdout.splitlines() if line.startswith("WEB_RESULT ")]


def prewarm(origin: str, token: str, chats: list) -> None:
    """Touches every pooled reader: the newest page is slow on a cold one."""
    for _ in range(3):
        threads = [
            threading.Thread(target=call, args=(origin, token, "GET", f"/v1/conversations/{chat}/blocks?limit=100"))
            for chat in chats
            for _ in range(4)
        ]
        for thread in threads:
            thread.start()
        for thread in threads:
            thread.join()


def stop_server(server) -> None:
    server.terminate()
    try:
        server.wait(timeout=10)
    except subprocess.TimeoutExpired:
        server.kill()


def cold_on_fresh_servers(args, runs: int) -> list:
    results = []
    for _ in range(runs):
        server, origin, token = start_server(args.markhor, args.data_dir, args.web_dir)
        try:
            env = {"MARKHOR_URL": origin, "MARKHOR_TOKEN": token, "MARKHOR_CHATS": args.chats, "SPIKE_SCRIPT": "cold"}
            results.append(run_spike(args.spike, env))
        finally:
            stop_server(server)
    return results


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--markhor", required=True)
    parser.add_argument("--spike", required=True)
    parser.add_argument("--data-dir", required=True)
    parser.add_argument("--chats", required=True)
    parser.add_argument("--web-dir", required=True)
    parser.add_argument("--runs", type=int, default=5)
    parser.add_argument("--cold-runs", type=int, default=7)
    parser.add_argument("--scroll-seconds", type=int, default=30)
    parser.add_argument("--stream-seconds", type=int, default=60)
    parser.add_argument("--only", default="cold-fresh,cold,switch,scroll,stream")
    parser.add_argument("--out", required=True)
    args = parser.parse_args()

    wanted = args.only.split(",")
    runs: dict = {}
    if "cold-fresh" in wanted:
        runs["cold_fresh"] = cold_on_fresh_servers(args, args.runs)
    server, origin, token = start_server(args.markhor, args.data_dir, args.web_dir)
    chats = args.chats.split(",")
    base = {"MARKHOR_URL": origin, "MARKHOR_TOKEN": token, "MARKHOR_CHATS": args.chats}
    try:
        prewarm(origin, token, chats)
        if "cold" in wanted:
            runs["cold"] = [run_spike(args.spike, {**base, "SPIKE_SCRIPT": "cold"}) for _ in range(args.cold_runs)]
        if "web-cold" in wanted:
            runs["web_cold"] = run_web({**base, "MODE": "cold", "RUNS": str(args.cold_runs)})
        if "web-scroll" in wanted:
            env = {**base, "MODE": "scroll", "RUNS": str(args.runs), "HEADED": "1", "SCROLL_SECONDS": str(args.scroll_seconds)}
            runs["web_scroll_headed"] = run_web(env)
        if "switch" in wanted:
            runs["switch"] = [run_spike(args.spike, {**base, "SPIKE_SCRIPT": "switch"}) for _ in range(args.runs)]
        if "scroll" in wanted:
            env = {**base, "SPIKE_SCRIPT": "scroll", "SPIKE_SECONDS": str(args.scroll_seconds)}
            runs["scroll"] = [run_spike(args.spike, env) for _ in range(args.runs)]
        if "stream" in wanted:
            directive = f"[fake:stream={args.stream_seconds}@80]"
            env = {**base, "SPIKE_SCRIPT": "stream", "SPIKE_SECONDS": str(args.stream_seconds)}

            def post_stream():
                body = {"command_id": uuid_v7(), "kind": "queue_next", "text": directive, "settings": {"model": None}}
                call(origin, token, "POST", f"/v1/conversations/{chats[1]}/commands", body)

            runs["stream"] = []
            for _ in range(args.runs):
                wait_idle(origin, token, chats[1])
                runs["stream"].append(run_spike(args.spike, env, on_ready=post_stream))
            wait_idle(origin, token, chats[1])
    finally:
        stop_server(server)

    json.dump(runs, open(args.out, "w"))
    print(f"wrote {args.out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
