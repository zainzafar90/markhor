import os
import select
import signal
import socket
import sys
import uuid


group = int(sys.argv[1])
owner = int(sys.argv[2])

assert os.getpgrp() == group, "fake must own its process group"

poller = select.poll()

signal.signal(signal.SIGTERM, signal.SIG_IGN)

if registry := os.environ.get("MARKHOR_TEST_FAKE_GROUPS"):
    control = socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM)

    try:
        control.bind(os.path.join(registry, uuid.uuid4().hex))
    except OSError as error:
        print(f"cannot register fake group control: {error}", file=sys.stderr)
        os.killpg(os.getpgrp(), signal.SIGKILL)

    poller.register(control, select.POLLIN)

with open(sys.argv[3], "x"):
    pass


def owner_alive():
    try:
        os.kill(owner, 0)
    except ProcessLookupError:
        return False
    except PermissionError:
        return True

    return True


while os.getppid() == group and owner_alive():
    if poller.poll(100):
        break

os.killpg(os.getpgrp(), signal.SIGKILL)
