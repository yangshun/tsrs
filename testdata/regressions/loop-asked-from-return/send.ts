type Mode = "fast" | "slow";
declare function send(text: string): boolean;
declare function report(mode: Mode): string;
declare function log(text: string): void;
export function sendAll(texts: string[]) {
  if (texts.length === 0) return "";
  let mode: Mode = "fast";
  for (const text of texts) {
    try {
      if (!send(text)) { mode = "slow"; throw new Error(text); }
    } finally {
      if (text !== "end") continue;
    }
    log(mode);
  }
  if (mode === "slow") log("was slow");
  return report(mode);
}
