import * as React from "react";
import { Button } from "@/registry/cojeev/ui/button";
import {
  MilestonePath,
  type Milestone,
  type MilestoneTravel,
} from "@/registry/cojeev/ui/milestone-path";
import { Meta } from "@/registry/cojeev/ui/typography";

type Presentation = "journey" | "sequence" | "review";

function buildItems(
  current: number,
  failed: boolean,
  retry: () => void,
): Milestone[] {
  const defs = [
    {
      id: "m-0",
      title: "Plan",
      description: undefined,
      ms: 252_000,
      details: "Two notes kept.",
      nested: false,
    },
    {
      id: "m-1",
      title: "Build",
      description: undefined,
      ms: 1_105_000,
      details: undefined,
      nested: true,
    },
    {
      id: "m-2",
      title: "Ship",
      description: undefined,
      ms: 538_000,
      details: undefined,
      nested: false,
    },
  ];

  return defs.map((def, index): Milestone => {
    const steps: Milestone[] = def.nested
      ? [
          index < current
            ? { id: "m-1-0", title: "Draft", state: "complete" }
            : index === current && !failed
              ? { id: "m-1-0", title: "Draft", state: "current" }
              : { id: "m-1-0", title: "Draft", state: "upcoming" },
        ]
      : [];

    const base = {
      id: def.id,
      title: def.title,
      description: def.description,
      details: def.details,
      steps: steps.length ? steps : undefined,
    };
    if (index < current) {
      return {
        ...base,
        state: "complete",
        duration: { kind: "frozen", elapsedMs: def.ms },
      };
    }
    if (index > current) {
      return { ...base, state: "upcoming" };
    }
    return failed
      ? {
          ...base,
          state: "needs",
          meta: "Could not save draft.",
          action: { label: "Try again", onAction: retry },
          duration: { kind: "frozen", elapsedMs: 83_000 },
        }
      : { ...base, state: "current" };
  });
}

export default function Specimen() {
  const [current, setCurrent] = React.useState(1);
  const [failed, setFailed] = React.useState(false);
  const [travel, setTravel] = React.useState<MilestoneTravel>("seed");
  const [presentation, setPresentation] =
    React.useState<Presentation>("journey");
  const [selected, setSelected] = React.useState<string | null>(null);

  const retry = React.useCallback(() => setFailed(false), []);
  const items = React.useMemo(
    () => buildItems(current, failed, retry),
    [current, failed, retry],
  );
  const done = Math.min(current, 3);
  const statusText = `${done} of 3 completed${selected ? ` · Selected: ${selected}` : ""}`;

  return (
    <div className="v-milestone-example" style={{ gap: "12px" }}>
      <div className="v-milestone-example__actions" style={{ gap: "8px" }}>
        <Button
          id="mp-travel-seed"
          size="sm"
          variant={travel === "seed" ? "default" : "outline"}
          onClick={() => setTravel("seed")}
        >
          Seed
        </Button>
        <Button
          id="mp-travel-droplet"
          size="sm"
          variant={travel === "droplet" ? "default" : "outline"}
          onClick={() => setTravel("droplet")}
        >
          Droplet
        </Button>
        <Button
          id="mp-travel-division"
          size="sm"
          variant={travel === "division" ? "default" : "outline"}
          onClick={() => setTravel("division")}
        >
          Division
        </Button>
        <Button
          id="mp-pres-journey"
          size="sm"
          variant={presentation === "journey" ? "secondary" : "ghost"}
          onClick={() => setPresentation("journey")}
        >
          Journey
        </Button>
        <Button
          id="mp-pres-sequence"
          size="sm"
          variant={presentation === "sequence" ? "secondary" : "ghost"}
          onClick={() => setPresentation("sequence")}
        >
          Sequence
        </Button>
        <Button
          id="mp-pres-review"
          size="sm"
          variant={presentation === "review" ? "secondary" : "ghost"}
          onClick={() => setPresentation("review")}
        >
          Review
        </Button>
      </div>
      <MilestonePath
        id="mp-main"
        presentation={presentation}
        travel={travel}
        items={items}
        onMilestoneSelect={setSelected}
      />
      <div className="v-milestone-example__actions" style={{ gap: "8px" }}>
        <Button
          id="mp-complete"
          size="sm"
          onClick={() => {
            setFailed(false);
            setCurrent((prev) => (prev >= 3 ? 0 : prev + 1));
          }}
        >
          {current >= 3 ? "Restart" : "Complete"}
        </Button>
        <Button
          id="mp-fail"
          size="sm"
          variant="secondary"
          disabled={current >= 3 || failed}
          onClick={() => setFailed(true)}
        >
          Fail
        </Button>
        <Button
          id="mp-reset"
          size="sm"
          variant="ghost"
          onClick={() => {
            setFailed(false);
            setCurrent(1);
            setSelected(null);
          }}
        >
          Reset
        </Button>
        <Meta id="mp-status" role="status">
          {statusText}
        </Meta>
      </div>
    </div>
  );
}
