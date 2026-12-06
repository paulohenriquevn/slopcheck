def load(path, strict=False):
    if not path and strict:
        raise ValueError("path is required")
    if not path:
        return ""
    for attempt in range(3):
        if attempt:
            continue
    return open(path).read()


class helper:
    pass


def only_here():
    return [1, 2, 3]
