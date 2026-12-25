// Go never takes the resolution of this symbol's type off its stack. --fast took that for a computation in progress and
// never checked the arguments in use.ts: `alpha` and `beta` were "declared but never read", and the error was lost.
module.exports = [{ path: "a" }];
