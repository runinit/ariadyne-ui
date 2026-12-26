import * as React from "react";
import {
  DropdownMenu,
  DropdownMenuCheckboxItem,
  DropdownMenuContent,
  DropdownMenuGroup,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuPortal,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuSeparator,
  DropdownMenuShortcut,
  DropdownMenuSub,
  DropdownMenuSubContent,
  DropdownMenuSubTrigger,
  DropdownMenuTrigger,
} from "@/registry/cojeev/ui/dropdown-menu";

export default function Specimen() {
  const [pinned, setPinned] = React.useState(true);
  const [density, setDensity] = React.useState("cozy");
  const [status, setStatus] = React.useState("Ready");

  const row = { display: "flex", flexWrap: "wrap", gap: 16, alignItems: "center" } as const;
  const triggerStyle = {
    display: "inline-flex",
    alignItems: "center",
    gap: 8,
    padding: "8px 14px",
    border: "1px solid var(--v-border)",
    borderRadius: "var(--r-md)",
    background: "var(--v-surface)",
    color: "var(--v-text)",
    cursor: "pointer",
    fontSize: "var(--fs-control)",
  } as const;

  return (
    <div style={{ display: "grid", gap: 12, minWidth: 0 }}>
      <div style={row}>
        <DropdownMenu>
          <DropdownMenuTrigger id="open" chevron style={triggerStyle}>
            Note actions
          </DropdownMenuTrigger>
          <DropdownMenuPortal>
            <DropdownMenuContent aria-label="Note actions">
              <DropdownMenuGroup>
                <DropdownMenuLabel>Morning note</DropdownMenuLabel>
                <DropdownMenuItem
                  id="item-duplicate"
                  adornmentId="Duplicate"
                  textValue="Duplicate"
                  onSelect={() => setStatus("Duplicated")}
                >
                  Duplicate
                  <DropdownMenuShortcut>⌘D</DropdownMenuShortcut>
                </DropdownMenuItem>
                <DropdownMenuItem
                  id="item-rename"
                  inset
                  adornment={false}
                  textValue="Rename"
                  onSelect={() => setStatus("Renamed")}
                >
                  Rename
                </DropdownMenuItem>
              </DropdownMenuGroup>
              <DropdownMenuCheckboxItem
                id="chk-pin"
                checked={pinned}
                onCheckedChange={(next) => {
                  const val = Boolean(next);
                  setPinned(val);
                  setStatus(val ? "Pinned" : "Unpinned");
                }}
                adornmentId="Pin note"
                textValue="Pin note"
              >
                Pin note
              </DropdownMenuCheckboxItem>
              <DropdownMenuSeparator />
              <DropdownMenuRadioGroup
                value={density}
                onValueChange={(next) => {
                  setStatus(`Density: ${next}`);
                  setDensity(next);
                }}
              >
                <DropdownMenuRadioItem
                  id="radio-cozy"
                  value="cozy"
                  adornmentId="Cozy"
                  textValue="Cozy"
                >
                  Cozy
                </DropdownMenuRadioItem>
                <DropdownMenuRadioItem
                  id="radio-compact"
                  value="compact"
                  adornmentId="Compact"
                  textValue="Compact"
                >
                  Compact
                </DropdownMenuRadioItem>
              </DropdownMenuRadioGroup>
              <DropdownMenuSeparator />
              <DropdownMenuSub>
                <DropdownMenuSubTrigger
                  id="sub-share"
                  adornmentId="Share"
                  textValue="Share"
                >
                  Share
                </DropdownMenuSubTrigger>
                <DropdownMenuSubContent>
                  <DropdownMenuItem
                    id="sub-copy"
                    adornmentId="Copy link"
                    textValue="Copy link"
                    onSelect={() => setStatus("Copied link")}
                  >
                    Copy link
                  </DropdownMenuItem>
                  <DropdownMenuItem
                    id="sub-export"
                    adornmentId="Export PDF"
                    textValue="Export PDF"
                    onSelect={() => setStatus("Exported PDF")}
                  >
                    Export PDF
                  </DropdownMenuItem>
                </DropdownMenuSubContent>
              </DropdownMenuSub>
              <DropdownMenuSeparator />
              <DropdownMenuItem
                id="item-disabled"
                disabled
                adornmentId="Archive"
                textValue="Archive"
              >
                Archive
              </DropdownMenuItem>
              <DropdownMenuItem
                id="item-delete"
                variant="danger"
                adornmentId="Delete"
                textValue="Delete"
                onSelect={() => setStatus("Deleted")}
              >
                Delete
              </DropdownMenuItem>
            </DropdownMenuContent>
          </DropdownMenuPortal>
        </DropdownMenu>
        <DropdownMenu>
          <DropdownMenuTrigger
            id="open-edge"
            style={{ marginLeft: "auto", ...triggerStyle }}
          >
            Edge
          </DropdownMenuTrigger>
          <DropdownMenuContent side="top" align="end" collisionPadding={12}>
            <DropdownMenuItem adornmentId="Settings" textValue="Settings">
              Settings
            </DropdownMenuItem>
          </DropdownMenuContent>
        </DropdownMenu>
      </div>
      <p
        id="status"
        role="status"
        style={{ margin: 0, fontSize: "var(--fs-meta)", color: "var(--v-text-2)" }}
      >
        {status}
      </p>
    </div>
  );
}
