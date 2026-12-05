// ================================================================ expect: section-banner-comment
// Loading
// ---------------------------------------------------------------- expect: section-banner-comment

export function load(text) {
  try {
    return JSON.parse(text);
  } catch (error) {} // expect: empty-catch
  try {
    return JSON.parse(text.trim());
    // expect-next: empty-catch
  } catch {
  }
  return null;
}

export function reload(text) {
  try { // expect: rethrow-only-catch
    return JSON.parse(text);
  } catch (error) {
    throw error;
  }
}

export function check(state, items) {
  const ready = state.ready ? true : false; // expect: redundant-bool-ternary
  const idle = state.busy ? false : true; // expect: redundant-bool-ternary
  if (!!items.length) { // expect: double-negation-condition
    return ready;
  }
  while (!!state.pending) { // expect: double-negation-condition
    state.pending -= 1;
  }
  if (state.ready === true) { // expect: bool-literal-comparison
    return idle;
  }
  return state.done !== false; // expect: bool-literal-comparison
}

export function isAdmin(user) {
  // expect-next: if-else-returns-bool
  if (user.role === "admin") {
    return true;
  } else {
    return false;
  }
}

export function isGuest(user) {
  if (user.role === "guest") return false; else return true; // expect: if-else-returns-bool
}
