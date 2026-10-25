# Message history for fake-opencode.py: placeholders, {repeat, message} runs,
# and v2 paging (order=desc first, then opaque cursor.next; never both).
import json
from urllib.parse import parse_qs, urlsplit


def fill(value, session, extra=None):
    text = json.dumps(value).replace("{{session}}", session)
    for key, said in (extra or {}).items():
        text = text.replace("{{" + key + "}}", said)
    text = text.replace("{{compaction}}", f"msg_compact_{session}")
    return json.loads(text.replace("{{user}}", f"msg_user_{session}"))


def expand(messages):
    out = []
    for item in messages:
        out.extend([item["message"]] * item["repeat"] if "repeat" in item else [item])
    return out


def page(messages, path):
    query = parse_qs(urlsplit(path).query)
    if "cursor" in query and "order" in query:
        return None
    newest = list(reversed(expand(messages)))
    limit = int(query.get("limit", ["200"])[0])
    start = int(query["cursor"][0][2:].split("&")[0]) if "cursor" in query else 0
    end = start + limit
    # The cursor needs URL encoding: it holds '=' and '&'.
    following = f"o={end}&x" if end < len(newest) else None
    return {"data": newest[start:end], "cursor": {"next": following}}
