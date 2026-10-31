# Shared event stream of fake-opencode.py: subscriber queues and frame emission.
import json
import threading
import time

from fake_asks import hold

lock = threading.Lock()
subscribers = []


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


def stall():
    # the stream stays open but carries nothing, not even heartbeats
    with lock:
        for subscriber in subscribers:
            subscriber.put(False)
        subscribers.clear()
