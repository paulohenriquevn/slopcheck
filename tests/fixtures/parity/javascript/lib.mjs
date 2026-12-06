// Small ES module.
export const pick = (items, wanted) =>
  items.filter((item) => wanted.includes(item));

export function merge(left, right) {
  const out = {};
  for (const key in left) {
    out[key] = left[key];
  }
  for (const key in right) {
    out[key] = right[key];
  }
  return out;
}

export default {
  run(input) {
    return input ? merge(input, {}) : null;
  },
  stop: () => {
    return false;
  },
};
