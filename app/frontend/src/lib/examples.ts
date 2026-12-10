// The sample diagrams (samples/): File → Open Example. Loaded only when opened.
import type { Kind } from "./backend";
import er from "../../../samples/festival.erd?raw";
import gsm from "../../../samples/festival.gsmd?raw";
import workshop from "../../../samples/workshop.erd?raw";

/** The samples: their kind, text and the file name each suggests for Save As. */
export const EXAMPLES = {
  er: { kind: "er", text: er, name: "festival.erd" },
  gsm: { kind: "gsm", text: gsm, name: "festival.gsmd" },
  /** functional dependencies to normalise */
  fd: { kind: "er", text: workshop, name: "workshop.erd" },
} satisfies Record<string, { kind: Kind; text: string; name: string }>;

export type Example = keyof typeof EXAMPLES;
