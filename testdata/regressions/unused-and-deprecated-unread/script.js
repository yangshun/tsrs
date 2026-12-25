// In JavaScript the same check of `@param` names reports errors.
/** @param {string} missing */
export function documented(present) { return present; }
/** @param {string} present */
export function right(present) { const n = 1; return present * n; }
