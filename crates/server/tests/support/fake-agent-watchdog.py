import os
import select
import signal
import socket
import sys
import uuid


group = int(sys.argv[1])
parent = int(sys.argv[2])

assert os.getpgrp() == group, "fake must own its process group"

poller = select.poll()

poller.register(0, select.POLLHUP | select.POLLERR)
signal.signal(signal.SIGTERM, signal.SIG_IGN)
signal.signal(signal.SIGUSR1, signal.SIG_IGN)
control = None

if registry := os.environ.get("ZENRO_TEST_FAKE_GROUPS"):
    control = socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM)

    try:
        control.bind(os.path.join(registry, uuid.uuid4().hex))
    except OSError as error:
        print(f"cannot register fake group control: {error}", file=sys.stderr)
        os.killpg(os.getpgrp(), signal.SIGKILL)

    poller.register(control, select.POLLIN)

with open(sys.argv[3], "x"):
    pass


def parent_alive():
    try:
        os.kill(parent, 0)
    except ProcessLookupError:
        return False
    except PermissionError:
        return True

    return True


while os.getppid() == group and parent_alive():
    stopped = False

    for descriptor, event in poller.poll(100):
        if descriptor == 0:
            poller.unregister(0)
            os.killpg(os.getpgrp(), signal.SIGUSR1)
        else:
            stopped = True

    if stopped:
        break

os.killpg(os.getpgrp(), signal.SIGKILL)
