import * as React from "react";
import { Dock, type DockItem } from "@/registry/cojeev/ui/dock";
import { Icon } from "@/registry/cojeev/ui/icon";

function useDockItems(onReceipt: (text: string) => void): DockItem[] {
  return React.useMemo(
    () => [
      {
        value: "focus",
        label: "Focus",
        icon: <Icon name="sparkles" feedback={false} aria-hidden="true" />,
        onSelect: () => onReceipt("Focus is open."),
      },
      {
        value: "work",
        label: "Work",
        icon: <Icon name="briefcase" feedback={false} aria-hidden="true" />,
        onSelect: () => onReceipt("Work is open."),
      },
      {
        value: "automations",
        label: "Automations",
        icon: <Icon name="bot" feedback={false} aria-hidden="true" />,
        disabled: true,
        onSelect: () => onReceipt("Automations is open."),
      },
      {
        value: "memory",
        label: "Memory",
        icon: <Icon name="brain" feedback={false} aria-hidden="true" />,
        badge: 4,
        onSelect: () => onReceipt("Memory is open."),
      },
      {
        value: "settings",
        label: "Settings",
        icon: <Icon name="settings-2" feedback={false} aria-hidden="true" />,
        onSelect: () => onReceipt("Settings is open."),
      },
    ],
    [onReceipt],
  );
}

export default function Specimen() {
  const [active, setActive] = React.useState("focus");
  const [receipt, setReceipt] = React.useState("Focus is open.");
  const items = useDockItems(setReceipt);

  const card: React.CSSProperties = {
    display: "grid",
    gap: 8,
    justifyItems: "center",
    alignContent: "end",
    minWidth: 0,
    padding: "8px 12px",
    borderRadius: 16,
    background: "var(--v-beige)",
  };
  const railCard: React.CSSProperties = {
    display: "grid",
    gap: 8,
    justifyItems: "start",
    alignContent: "start",
    minWidth: 0,
    padding: "8px 12px",
    borderRadius: 16,
    background: "var(--v-beige)",
  };
  const caption: React.CSSProperties = {
    fontSize: 12,
    fontWeight: 600,
    color: "var(--v-text-2)",
    margin: 0,
  };

  return (
    <div style={{ display: "grid", gap: 12, width: "100%", minWidth: 0 }}>
      <div style={{ display: "flex", flexWrap: "wrap", gap: 12, alignItems: "stretch", width: "100%", minWidth: 0 }}>
        <div style={{ ...card, flex: "0 1 326px", width: "100%" }}>
          <p style={caption}>Glass</p>
          <Dock
            id="dock-glass"
            items={items}
            variant="glass"
            value={active}
            onValueChange={setActive}
            itemSize={34}
            aria-label="Glass workspace dock"
          />
        </div>
        <div style={{ ...card, flex: "0 1 280px", width: "100%" }}>
          <p style={caption}>Shelf</p>
          <Dock
            id="dock-shelf"
            items={items}
            variant="shelf"
            value={active}
            onValueChange={setActive}
            itemSize={34}
            aria-label="Shelf workspace dock"
          />
        </div>
        <div style={{ ...railCard, flex: "0 1 248px" }}>
          <p style={caption}>Rail</p>
          <Dock
            id="dock-rail"
            items={items}
            variant="rail"
            value={active}
            onValueChange={setActive}
            itemSize={32}
            aria-label="Rail workspace dock"
          />
        </div>
      </div>
      <p
        id="dock-receipt"
        role="status"
        aria-live="polite"
        style={{ margin: 0, fontSize: 13, color: "var(--v-text-2)" }}
      >
        {receipt}
      </p>
    </div>
  );
}
