interface Theme extends Partial<Pick<Theme, "dark">> { light: string }
interface Theme { dark: string }
export const t: Partial<Pick<Theme, "dark">> = { dark: "x" };
export const u: Theme = { light: "", dark: "" };
