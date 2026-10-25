# HTTP plumbing for fake-opencode.py: JSON replies, the event stream, verbs.
import json
import queue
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
