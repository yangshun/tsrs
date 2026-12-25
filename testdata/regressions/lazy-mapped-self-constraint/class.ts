type Validator<T> = { [K in keyof T]: (value: T[K]) => boolean };
class Form<T extends Validator<T> & { id: (value: any) => boolean }> { rules!: T; reset() { this.rules = {}; this.rules.id(1); this.rules.nope; } }
export {};
