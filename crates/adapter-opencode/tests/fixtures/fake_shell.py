# GET /api/shell/:id/output for fake-opencode.py, conf "shell": {id, lines, step, delay}.
# Line k shows `step` seconds after the first poll; ?cursor=N skips N bytes; 404 for other ids.
# Reply shape recorded from opencode 2.2.1: {location, data: {output, cursor, size, truncated}}.
import time
from urllib.parse import parse_qs, urlparse

started = {}


def shell_output(conf, shell_id, path):
    spec = conf.get("shell") or {}
    if spec.get("id") != shell_id:
        return 404, {"name": "NotFound"}
    time.sleep(spec.get("delay", 0))
    first = started.setdefault(shell_id, time.time())
    shown = int((time.time() - first) / spec.get("step", 0.3)) + 1
    text = "".join(f"{line}\n" for line in spec["lines"][:shown]).encode()
    cursor = int(parse_qs(urlparse(path).query).get("cursor", ["0"])[0])
    return 200, {
        "location": {"directory": "/work"},
        "data": {
            "output": text[cursor:].decode(),
            "cursor": len(text),
            "size": len(text),
            "truncated": False,
        },
    }
