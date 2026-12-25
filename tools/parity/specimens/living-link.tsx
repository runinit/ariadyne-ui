import * as React from "react";
import { LivingLink, type LivingLinkProps } from "@/registry/cojeev/ui/living-link";

const treatments: Array<[NonNullable<LivingLinkProps["treatment"]>, string]> = [
  ["contour", "Contour"],
  ["underline-start", "Underline start"],
  ["underline-end", "Underline end"],
  ["underline-center", "Underline center"],
  ["wash-up", "Wash up"],
  ["wash-across", "Wash across"],
];
const tones: Array<NonNullable<LivingLinkProps["tone"]>> = ["blue", "pink", "olive", "yellow"];

export default function Specimen() {
  const row = { display: "flex", flexWrap: "wrap", gap: 20, alignItems: "baseline", marginBottom: 16 } as const;
  return (
    <>
      <div style={row}>
        <LivingLink id="contour" href="#contour">Read the essay</LivingLink>
        <LivingLink id="forward" href="#forward" direction="forward">Next chapter</LivingLink>
        <LivingLink href="#disabled" disabled>Archived draft</LivingLink>
      </div>
      <div style={row}>
        {treatments.map(([treatment, label], i) => (
          <LivingLink
            key={treatment}
            id={i === 4 ? "wash" : undefined}
            href="#t"
            treatment={treatment}
            tone={tones[i % 4]}
          >
            {label}
          </LivingLink>
        ))}
      </div>
    </>
  );
}
