import * as React from "react";
import { AgentState, type AgentStatus } from "@/registry/cojeev/ui/agent-state";
import { Button } from "@/registry/cojeev/ui/button";

const STATES: AgentStatus[] = ["idle", "thinking", "working", "needs-input", "complete", "error"];

const DESCRIPTIONS: Record<AgentStatus, string> = {
  idle: "A little space for your next idea.",
  thinking: "Connecting the useful pieces.",
  working: "Taking the next step, with you in control.",
  "needs-input": "One choice before we continue.",
  complete: "Everything is ready to review.",
  error: "Something interrupted this step. You can try again.",
};

const LABELS: Record<AgentStatus, string> = {
  idle: "Idle",
  thinking: "Thinking",
  working: "Working",
  "needs-input": "Your decision",
  complete: "Complete",
  error: "Error",
};

export default function Specimen() {
  const [status, setStatus] = React.useState<AgentStatus>("idle");

  return (
    <div style={{ display: "grid", gap: 14, width: "100%", minWidth: 0 }}>
      <div style={{ display: "grid", gap: 10, justifyItems: "center", minWidth: 0 }}>
        <AgentState
          id="agent-state-hero"
          status={status}
          size="lg"
          description={DESCRIPTIONS[status]}
        />
        <div
          role="group"
          aria-label="Preview agent state"
          style={{ display: "flex", flexWrap: "wrap", justifyContent: "center", gap: 6, minWidth: 0 }}
        >
          {STATES.map((state) => (
            <Button
              key={state}
              id={`agent-btn-${state}`}
              size="sm"
              variant={state === status ? "default" : "secondary"}
              aria-pressed={state === status}
              onClick={() => setStatus(state)}
            >
              {LABELS[state]}
            </Button>
          ))}
        </div>
      </div>
      <div
        style={{
          display: "grid",
          gridTemplateColumns: "repeat(auto-fit, minmax(160px, 1fr))",
          gap: 10,
          minWidth: 0,
        }}
      >
        {STATES.map((state) => (
          <AgentState
            key={`sm-${state}`}
            id={`agent-sm-${state}`}
            status={state}
            size="sm"
          />
        ))}
      </div>
      <div style={{ display: "flex", flexWrap: "wrap", gap: 12, minWidth: 0 }}>
        <AgentState
          id="agent-md-custom"
          status="complete"
          size="md"
          label="Draft ready"
          description="Two notes added for review."
        />
      </div>
    </div>
  );
}
