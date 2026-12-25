// A JavaScript function's @param tags are checked against its parameters, and the last one against `arguments` when
// the body uses it. The body's text decides whether the body is walked.

/** @param {number} wrong */
export function noArguments(x) {
  return x;
}

/** @param {number} rest */
export function usesArguments() {
  return arguments.length;
}

/** @param {number} rest */
export function escapedArguments() {
  return \u0061rguments.length;
}

/** @param {...number} rest */
export function arrayRest() {
  return arguments.length;
}

/** @param {number} rest */
export function onlyInNestedFunction() {
  return function () {
    return arguments.length;
  };
}

/** @param {number} rest */
export function onlyInText() {
  return "arguments";
}
