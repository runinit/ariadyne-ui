import { useState } from "react";
import { Button } from "@/registry/cojeev/ui/button";
import {
  OrganismComposition,
  type OrganismKind,
} from "@/registry/cojeev/ui/organism-composition";

const KINDS: Array<[OrganismKind, string]> = [
  ["profile", "Profile"],
  ["side-panel", "Panel"],
  ["dock", "Dock"],
  ["chat", "Chat"],
  ["focus", "Focus"],
  ["invite", "Invite"],
  ["dashboard", "Board"],
];

export default function Specimen() {
  const [kind, setKind] = useState<OrganismKind>("profile");
  const [assembled, setAssembled] = useState(true);
  const [particles, setParticles] = useState(0);

  return (
    <div
      style={{
        display: "grid",
        gap: 12,
        width: "100%",
        maxWidth: 440,
        minWidth: 0,
        marginInline: "auto",
      }}
    >
      <div style={{ display: "flex", alignItems: "center", gap: 6, flexWrap: "wrap" }}>
        {KINDS.map(([itemKind, label]) => {
          const isActive = kind === itemKind;
          return (
            <Button
              key={itemKind}
              id={`kind-${itemKind}`}
              variant={isActive ? "accent" : "secondary"}
              size="sm"
              aria-pressed={isActive}
              onClick={() => setKind(itemKind)}
            >
              {label}
            </Button>
          );
        })}
        <Button
          id="toggle-assembled"
          variant="outline"
          size="sm"
          style={{ minWidth: 96 }}
          aria-pressed={!assembled}
          onClick={() => setAssembled((value) => !value)}
        >
          {assembled ? "Scatter" : "Assemble"}
        </Button>
        <Button
          id="toggle-particles"
          variant={particles > 0 ? "accent" : "ghost"}
          size="sm"
          aria-pressed={particles > 0}
          onClick={() => setParticles((value) => (value > 0 ? 0 : 64))}
        >
          Particles
        </Button>
      </div>

      <OrganismComposition
        kind={kind}
        assembled={assembled}
        particleCount={particles}
        durationSeconds={300}
        defaultState={{ focusRemainingSeconds: 123 }}
      />
    </div>
  );
}
