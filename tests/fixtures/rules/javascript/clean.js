// A normal comment.
// --- short rule

export function load(text) {
  try {
    return JSON.parse(text);
  } catch (error) {
    console.warn("invalid JSON", error);
    return null;
  }
}

export function loadOptional(text) {
  try {
    return JSON.parse(text);
  } catch {
    // The caller treats an unparsable payload as absent.
  }
  return undefined;
}

export function reload(text, onDone) {
  try {
    return JSON.parse(text);
  } catch (error) {
    throw new Error(`cannot reload: ${error.message}`);
  }
}

export function release(lock, work) {
  try {
    return work();
  } catch (error) {
    throw error;
  } finally {
    lock.release();
  }
}

export function check(state, items) {
  const label = state.ready ? "yes" : "no";
  const hasItems = !!items.length;
  if (!items.length) {
    return label;
  }
  if (state.ready) {
    return hasItems;
  }
  return Boolean(state.done);
}

export function isAdmin(user) {
  if (user.role === "admin") {
    return true;
  } else {
    return user.isSuperuser;
  }
}
