import * as React from "react";
import {
  Menubar,
  MenubarCheckboxItem,
  MenubarContent,
  MenubarGroup,
  MenubarItem,
  MenubarLabel,
  MenubarMenu,
  MenubarPortal,
  MenubarRadioGroup,
  MenubarRadioItem,
  MenubarSeparator,
  MenubarShortcut,
  MenubarSub,
  MenubarSubContent,
  MenubarSubTrigger,
  MenubarTrigger,
} from "@/registry/cojeev/ui/menubar";

export default function Specimen() {
  const [status, setStatus] = React.useState("Ready");
  const [compact, setCompact] = React.useState(true);
  const [sidebar, setSidebar] = React.useState(false);
  const [density, setDensity] = React.useState("comfortable");

  return (
    <div style={{ display: "grid", gap: 16, justifyItems: "start" }}>
      <Menubar id="main-menubar">
        <MenubarMenu value="file">
          <MenubarTrigger id="trigger-file">File</MenubarTrigger>
          <MenubarPortal>
            <MenubarContent id="content-file">
              <MenubarItem
                id="item-new"
                textValue="New notebook"
                onSelect={() => setStatus("New notebook")}
              >
                New notebook
                <MenubarShortcut>⌘N</MenubarShortcut>
              </MenubarItem>
              <MenubarItem
                id="item-save"
                textValue="Save"
                onSelect={() => setStatus("Saved")}
              >
                Save
              </MenubarItem>
              <MenubarSub>
                <MenubarSubTrigger id="sub-share" textValue="Share">Share</MenubarSubTrigger>
                <MenubarSubContent id="sub-share-content">
                  <MenubarItem
                    id="item-copy-link"
                    textValue="Copy link"
                    onSelect={() => setStatus("Copied link")}
                  >
                    Copy link
                  </MenubarItem>
                  <MenubarItem
                    id="item-export"
                    textValue="Export PDF"
                    onSelect={() => setStatus("Exported PDF")}
                  >
                    Export PDF
                  </MenubarItem>
                </MenubarSubContent>
              </MenubarSub>
              <MenubarSeparator />
              <MenubarItem id="item-archive" disabled textValue="Archive">Archive</MenubarItem>
              <MenubarItem
                id="item-delete"
                variant="danger"
                inset
                textValue="Delete"
                onSelect={() => setStatus("Deleted")}
              >
                Delete
              </MenubarItem>
            </MenubarContent>
          </MenubarPortal>
        </MenubarMenu>
        <MenubarMenu value="edit">
          <MenubarTrigger id="trigger-edit">Edit</MenubarTrigger>
          <MenubarContent id="content-edit">
            <MenubarGroup>
              <MenubarLabel>Selection</MenubarLabel>
              <MenubarItem
                id="item-undo"
                textValue="Undo"
                onSelect={() => setStatus("Undo")}
              >
                Undo
              </MenubarItem>
              <MenubarItem
                id="item-duplicate"
                textValue="Duplicate"
                onSelect={() => setStatus("Duplicate")}
              >
                Duplicate
              </MenubarItem>
            </MenubarGroup>
          </MenubarContent>
        </MenubarMenu>
        <MenubarMenu value="view">
          <MenubarTrigger id="trigger-view">View</MenubarTrigger>
          <MenubarContent id="content-view">
            <MenubarCheckboxItem
              id="item-compact"
              checked={compact}
              textValue="Compact view"
              onCheckedChange={(next) => {
                const on = next === true;
                setCompact(on);
                setStatus(on ? "Compact on" : "Compact off");
              }}
            >
              Compact view
            </MenubarCheckboxItem>
            <MenubarCheckboxItem
              id="item-sidebar"
              checked={sidebar}
              textValue="Show sidebar"
              onCheckedChange={(next) => {
                const on = next === true;
                setSidebar(on);
                setStatus(on ? "Sidebar on" : "Sidebar off");
              }}
            >
              Show sidebar
            </MenubarCheckboxItem>
            <MenubarSeparator />
            <MenubarLabel>Density</MenubarLabel>
            <MenubarRadioGroup
              value={density}
              onValueChange={(next) => {
                setStatus(`Density: ${next}`);
                setDensity(next);
              }}
            >
              <MenubarRadioItem id="radio-comfortable" value="comfortable" textValue="Comfortable">Comfortable</MenubarRadioItem>
              <MenubarRadioItem id="radio-compact" value="compact" textValue="Compact">Compact</MenubarRadioItem>
            </MenubarRadioGroup>
          </MenubarContent>
        </MenubarMenu>
        <MenubarMenu value="help">
          <MenubarTrigger id="trigger-help" disabled chevron={false}>Help</MenubarTrigger>
          <MenubarContent>
            <MenubarItem textValue="Docs">Docs</MenubarItem>
          </MenubarContent>
        </MenubarMenu>
      </Menubar>
      <p
        id="menubar-status"
        role="status"
        style={{ margin: 0, fontSize: "var(--fs-meta)", color: "var(--v-text-2)" }}
      >
        {status}
      </p>
    </div>
  );
}
