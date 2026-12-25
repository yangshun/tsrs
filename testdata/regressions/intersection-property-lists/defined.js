const fixed = { plain: 1 };
Object.defineProperty(fixed, "kind", { value: "a", writable: false });
module.exports.fixed = fixed;
