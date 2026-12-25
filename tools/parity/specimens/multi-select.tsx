import * as React from "react";
import { Button } from "@/registry/cojeev/ui/button";
import {
  MultiSelect,
  type MultiSelectOption,
} from "@/registry/cojeev/ui/multi-select";

const OPTIONS: MultiSelectOption[] = [
  { value: "writing", label: "Writing" },
  { value: "research", label: "Research" },
  { value: "design", label: "Design" },
  { value: "archive", label: "Archive", disabled: true },
  { value: "planning", label: "Planning" },
  { value: "review", label: "Review" },
  { value: "notes", label: "Notes" },
  { value: "launch", label: "Launch" },
];

export default function Specimen() {
  const [presentation, setPresentation] = React.useState<
    "tokens" | "summary" | "checklist"
  >("tokens");
  const [selected, setSelected] = React.useState<string[]>([
    "writing",
    "archive",
    "retired",
  ]);

  return (
    <div style={{ display: "grid", gap: 12, width: "100%", maxWidth: 720, minWidth: 0 }}>
      <div style={{ display: "flex", flexWrap: "wrap", gap: 8 }}>
        <Button
          id="mode-tokens"
          size="sm"
          variant={presentation === "tokens" ? "default" : "outline"}
          onClick={() => setPresentation("tokens")}
        >
          Tokens
        </Button>
        <Button
          id="mode-summary"
          size="sm"
          variant={presentation === "summary" ? "default" : "outline"}
          onClick={() => setPresentation("summary")}
        >
          Summary
        </Button>
        <Button
          id="mode-checklist"
          size="sm"
          variant={presentation === "checklist" ? "default" : "outline"}
          onClick={() => setPresentation("checklist")}
        >
          Checklist
        </Button>
      </div>
      <MultiSelect
        id="ms-main"
        label="Workspaces"
        name="workspaces"
        presentation={presentation}
        appearance="contour"
        options={OPTIONS}
        value={selected}
        onValueChange={setSelected}
        description="Choose any number. Archive is locked."
        error="Review unavailable selections."
      />
      <div
        style={{
          display: "grid",
          gridTemplateColumns: "repeat(auto-fit,minmax(240px,1fr))",
          gap: 12,
          minWidth: 0,
        }}
      >
        <MultiSelect
          id="ms-summary"
          label="Summary view"
          presentation="summary"
          appearance="inset"
          radius="soft"
          options={OPTIONS}
          defaultValue={["writing", "research", "design"]}
        />
        <MultiSelect
          id="ms-disabled"
          label="Locked team"
          presentation="summary"
          options={OPTIONS}
          defaultValue={["writing"]}
          disabled
        />
      </div>
    </div>
  );
}
