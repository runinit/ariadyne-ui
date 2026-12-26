import * as React from "react";
import { ActivityFeed, type ActivityEntry } from "@/registry/cojeev/ui/activity-feed";
import { Button } from "@/registry/cojeev/ui/button";

type Look = "thread" | "ledger" | "bursts";

const btnStyle: React.CSSProperties = {
  minHeight: 36,
  padding: "0 12px",
  border: "1px solid var(--v-border)",
  borderRadius: 999,
  background: "var(--v-canvas)",
  color: "var(--v-text)",
  fontSize: 13,
  cursor: "pointer",
};

function baseEntries(onUndoBrief: () => void): ActivityEntry[] {
  return [
    {
      id: "note",
      title: "Added a useful detail",
      description: "The welcome screen makes the next action obvious.",
      actor: { name: "Mira Shah" },
      timestamp: "10:42",
      dateTime: "2026-09-08T10:42:00+05:30",
      group: "8 September",
      badge: { label: "Note", variant: "yellow-soft" },
    },
    {
      id: "review",
      title: "Gave the final step more room",
      description: "The flow reads clearly to the last screen.",
      actor: { name: "Mira Shah" },
      timestamp: "10:31",
      dateTime: "2026-09-08T10:31:00+05:30",
      group: "8 September",
    },
    {
      id: "polish",
      title: "Tidied the spacing",
      actor: { name: "Mira Shah" },
      timestamp: "09:40",
      dateTime: "2026-09-08T09:40:00+05:30",
      group: "8 September",
    },
    {
      id: "draft",
      title: "Saved the opening draft",
      description: "Ready for a fresh pair of eyes.",
      actor: { name: "Arun Rao" },
      timestamp: "16:30",
      dateTime: "2026-09-07T16:30:00+05:30",
      group: "7 September",
      badge: { label: "Draft", variant: "olive-soft" },
    },
    {
      id: "brief",
      title: "Collected the starting notes",
      description: "Audience, tone, and the three goals.",
      timestamp: "16:12",
      dateTime: "2026-09-07T16:12:00+05:30",
      group: "7 September",
      content: (
        <Button
          id="undo-brief"
          variant="outline"
          size="sm"
          style={{ justifySelf: "start" }}
          onClick={onUndoBrief}
        >
          Undo
        </Button>
      ),
    },
  ];
}

export default function Specimen() {
  const [look, setLook] = React.useState<Look>("thread");
  const [prepended, setPrepended] = React.useState(false);
  const [cleared, setCleared] = React.useState(false);
  const [removedBrief, setRemovedBrief] = React.useState(false);

  const onUndoBrief = React.useCallback(() => setRemovedBrief(true), []);

  const entries = React.useMemo(() => {
    if (cleared) return [];
    let items = baseEntries(onUndoBrief);
    if (removedBrief) items = items.filter((e) => e.id !== "brief");
    if (prepended) {
      items = [
        {
          id: "fresh",
          title: "Added an example update",
          description: "Inserted ahead of existing history.",
          actor: { name: "Mira Shah" },
          timestamp: "10:50",
          dateTime: "2026-09-08T10:50:00+05:30",
          group: "8 September",
          badge: { label: "New", variant: "blue-soft" },
        },
        ...items,
      ];
    }
    return items;
  }, [cleared, prepended, removedBrief, onUndoBrief]);

  return (
    <div style={{ display: "grid", gap: 12, width: "100%", minWidth: 0 }}>
      <div style={{ display: "flex", flexWrap: "wrap", gap: 8, alignItems: "center" }}>
        <button
          id="look-thread"
          type="button"
          aria-pressed={look === "thread" ? "true" : "false"}
          style={btnStyle}
          onClick={() => setLook("thread")}
        >
          Thread
        </button>
        <button
          id="look-ledger"
          type="button"
          aria-pressed={look === "ledger" ? "true" : "false"}
          style={btnStyle}
          onClick={() => setLook("ledger")}
        >
          Ledger
        </button>
        <button
          id="look-bursts"
          type="button"
          aria-pressed={look === "bursts" ? "true" : "false"}
          style={btnStyle}
          onClick={() => setLook("bursts")}
        >
          Bursts
        </button>
        <button
          id="btn-prepend"
          type="button"
          style={btnStyle}
          onClick={() => {
            setCleared(false);
            setPrepended(true);
          }}
        >
          Prepend
        </button>
        <button
          id="btn-clear"
          type="button"
          style={btnStyle}
          onClick={() => setCleared(true)}
        >
          Clear
        </button>
        <button
          id="btn-reset"
          type="button"
          style={btnStyle}
          onClick={() => {
            setLook("thread");
            setPrepended(false);
            setCleared(false);
            setRemovedBrief(false);
          }}
        >
          Reset
        </button>
      </div>
      <ActivityFeed
        title="Project updates"
        description="Recent notes from the workspace."
        entries={entries}
        variant={look}
        initialVisible={3}
        pageSize={2}
      />
    </div>
  );
}
