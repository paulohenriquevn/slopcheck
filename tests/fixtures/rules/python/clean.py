import contextlib
import logging

# A normal comment.
# --- short rule


def load(path):
    try:
        return open(path).read()
    except OSError as error:
        logging.warning("cannot read %s: %s", path, error)
        raise


def load_or_default(path):
    try:
        return open(path).read()
    except FileNotFoundError:
        return ""


def cleanup(path):
    with contextlib.suppress(FileNotFoundError):
        path.unlink()


def is_ready(state, items, mapping):
    if state.ready is True:
        return 1
    flag = "yes" if state.ready else "no"
    for index, item in enumerate(items):
        print(index, item)
    for step in range(len(items) - 1):
        print(step)
    value = mapping.get("key")
    fallback = mapping.get("key", 0)
    count = len(items) > 0
    if len(items) > 3:
        return flag
    if not items:
        return value
    return fallback or count


def is_admin(user):
    if user.role == "admin":
        return True
    else:
        return user.is_superuser


def describe(user):
    if user.active:
        return "active"
    else:
        return "inactive"
