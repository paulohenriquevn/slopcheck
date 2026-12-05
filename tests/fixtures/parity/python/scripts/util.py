def load(path):
    if not path:
        return None
    return open(path).read()


def helper(value):
    return value or 0
