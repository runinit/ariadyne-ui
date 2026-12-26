import * as React from "react";
import {
  ContextMenu,
  ContextMenuCheckboxItem,
  ContextMenuContent,
  ContextMenuGroup,
  ContextMenuItem,
  ContextMenuLabel,
  ContextMenuPortal,
  ContextMenuRadioGroup,
  ContextMenuRadioItem,
  ContextMenuSeparator,
  ContextMenuShortcut,
  ContextMenuSub,
  ContextMenuSubContent,
  ContextMenuSubTrigger,
  ContextMenuTrigger,
} from "@/registry/cojeev/ui/context-menu";

export default function Specimen() {
  const [status, setStatus] = React.useState("Ready");
  const [pinned, setPinned] = React.useState(true);
  const [density, setDensity] = React.useState("comfortable");

  const zoneStyle: React.CSSProperties = {
    display: "grid",
    gap: 4,
    maxWidth: 340,
    width: "100%",
    padding: "28px 24px",
    border: "1px dashed var(--v-border)",
    borderRadius: "var(--r-card)",
    background: "var(--v-surface)",
    color: "var(--v-text)",
    cursor: "context-menu",
    userSelect: "none",
  };
  const disabledStyle: React.CSSProperties = {
    display: "grid",
    gap: 4,
    maxWidth: 220,
    width: "100%",
    padding: "20px 18px",
    border: "1px dashed var(--v-border)",
    borderRadius: "var(--r-card)",
    background: "var(--v-surface)",
    color: "var(--v-text-2)",
    opacity: 0.65,
    cursor: "not-allowed",
    userSelect: "none",
  };

  return (
    <div style={{ display: "grid", gap: 16 }}>
      <div style={{ display: "flex", flexWrap: "wrap", gap: 16, alignItems: "stretch" }}>
        <ContextMenu>
          <ContextMenuTrigger asChild>
            <div id="ctx-trigger" aria-label="Example note context menu" style={zoneStyle}>
              <strong style={{ fontSize: 15, fontWeight: 600 }}>Morning note</strong>
              <span style={{ fontSize: 13, color: "var(--v-text-2)" }}>
                Right click or press Shift + F10 for actions.
              </span>
            </div>
          </ContextMenuTrigger>
          <ContextMenuPortal>
            <ContextMenuContent aria-label="Note actions">
              <ContextMenuLabel>Note actions</ContextMenuLabel>
              <ContextMenuGroup>
                <ContextMenuItem textValue="Duplicate" onSelect={() => setStatus("Duplicated")}>
                  Duplicate
                  <ContextMenuShortcut>⌘D</ContextMenuShortcut>
                </ContextMenuItem>
                <ContextMenuItem textValue="Save" onSelect={() => setStatus("Saved")}>
                  Save
                  <ContextMenuShortcut>⌘S</ContextMenuShortcut>
                </ContextMenuItem>
                <ContextMenuItem disabled textValue="Archive">
                  Archive
                </ContextMenuItem>
              </ContextMenuGroup>
              <ContextMenuSeparator />
              <ContextMenuSub>
                <ContextMenuSubTrigger id="ctx-sub-trigger" textValue="Share">
                  Share
                </ContextMenuSubTrigger>
                <ContextMenuSubContent aria-label="Share options">
                  <ContextMenuItem textValue="Copy link" onSelect={() => setStatus("Link copied")}>
                    Copy link
                  </ContextMenuItem>
                  <ContextMenuItem textValue="Export" onSelect={() => setStatus("Exported")}>
                    Export
                  </ContextMenuItem>
                </ContextMenuSubContent>
              </ContextMenuSub>
              <ContextMenuSeparator />
              <ContextMenuCheckboxItem
                checked={pinned}
                onCheckedChange={(next) => {
                  const isChecked = next === true;
                  setPinned(isChecked);
                  setStatus(isChecked ? "Pinned" : "Unpinned");
                }}
                textValue="Pin note"
              >
                Pin note
              </ContextMenuCheckboxItem>
              <ContextMenuSeparator />
              <ContextMenuLabel>Density</ContextMenuLabel>
              <ContextMenuRadioGroup
                value={density}
                onValueChange={(next) => {
                  setStatus(`Density: ${next}`);
                  setDensity(next);
                }}
              >
                <ContextMenuRadioItem value="comfortable" textValue="Comfortable">
                  Comfortable
                </ContextMenuRadioItem>
                <ContextMenuRadioItem value="compact" textValue="Compact">
                  Compact
                </ContextMenuRadioItem>
              </ContextMenuRadioGroup>
              <ContextMenuSeparator />
              <ContextMenuItem variant="danger" textValue="Delete" onSelect={() => setStatus("Deleted")}>
                Delete
              </ContextMenuItem>
            </ContextMenuContent>
          </ContextMenuPortal>
        </ContextMenu>
        <ContextMenu>
          <ContextMenuTrigger disabled asChild>
            <div id="ctx-disabled" style={disabledStyle}>
              <strong style={{ fontSize: 14, fontWeight: 600 }}>Read-only</strong>
              <span style={{ fontSize: 13 }}>Context menu disabled.</span>
            </div>
          </ContextMenuTrigger>
          <ContextMenuContent>
            <ContextMenuItem>Hidden</ContextMenuItem>
          </ContextMenuContent>
        </ContextMenu>
      </div>
      <p id="ctx-status" role="status" style={{ margin: 0, fontSize: 13, color: "var(--v-text-2)" }}>
        {status}
      </p>
    </div>
  );
}
