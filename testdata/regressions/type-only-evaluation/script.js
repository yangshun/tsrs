// @ts-check
/** @param {{ name: string }} options @returns {number} */
function count(options) {
  return options.name.length;
}
/** @param {any} scale */
export function update(scale) {
  const properties = {};
  const pixel = properties[scale.axis] = scale.value;
  properties.skip = count(pixel) || count({ name: 1 });
  return [count({ nam: "x" })];
}
