import os

# ============================================================ expect: section-banner-comment
# Loading
# ------------------------------------------------------------ expect: section-banner-comment


def load(path):
    try:
        return open(path).read()
    except OSError:  # expect: swallowed-exception
        pass


def load_quietly(path):
    try:
        return open(path).read()
    except (OSError, ValueError) as error:  # expect: swallowed-exception
        # nothing to do here
        pass


def is_ready(state, items, mapping):
    if state.ready == True:  # expect: bool-literal-comparison
        return 1
    if state.done != False:  # expect: bool-literal-comparison
        return 2
    flag = True if state.ready else False  # expect: redundant-bool-ternary
    other = False if state.ready else True  # expect: redundant-bool-ternary
    for index in range(len(items)):  # expect: range-len-loop
        print(items[index])
    value = mapping.get("key", None)  # expect: dict-get-none-default
    if len(items) > 0:  # expect: len-truthiness
        return flag
    while len(items) != 0:  # expect: len-truthiness
        items.pop()
    if value:
        return other
    elif len(mapping) == 0:  # expect: len-truthiness
        return None
    return os.sep


def is_admin(user):
    if user.role == "admin":  # expect: if-else-returns-bool
        return True
    else:
        return False
