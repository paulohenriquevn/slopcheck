/* CommonJS module */
var helpers = {};

helpers.clamp = function (value, low, high) {
  if (value < low) {
    return low;
  }
  if (value > high) {
    return high;
  }
  return value;
};

function pick(items, wanted) {
  var out = [];
  for (var index = 0; index < items.length; index++) {
    if (wanted.indexOf(items[index]) !== -1) {
      out.push(items[index]);
    }
  }
  return out;
}

module.exports = { helpers: helpers, pick: pick };
