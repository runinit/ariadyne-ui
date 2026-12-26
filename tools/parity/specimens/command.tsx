import * as React from "react";
import { Button } from "@/registry/cojeev/ui/button";
import {
  Command,
  CommandDialog,
  CommandEmpty,
  CommandGroup,
  CommandInput,
  CommandItem,
  CommandList,
  CommandSeparator,
  CommandShortcut,
} from "@/registry/cojeev/ui/command";

export default function Specimen() {
  const [action, setAction] = React.useState("");
  const [dialogOpen, setDialogOpen] = React.useState(false);

  return (
    <div style={{ display: "grid", gap: 16, maxWidth: 520, width: "100%" }}>
      <Command id="cmd-main">
        <CommandInput placeholder="Find an action…" />
        <CommandList>
          <CommandEmpty>No matching action.</CommandEmpty>
          <CommandGroup heading="Notebook">
            <CommandItem
              id="cmd-new-note"
              value="New note"
              onSelect={() => setAction("Created a blank note")}
            >
              New note
              <CommandShortcut>⌘ N</CommandShortcut>
            </CommandItem>
            <CommandItem
              id="cmd-reading-list"
              value="Reading list"
              onSelect={() => setAction("Opened your reading list")}
            >
              Reading list
            </CommandItem>
            <CommandItem
              id="cmd-archive"
              value="Archive"
              keywords={["old", "hidden"]}
              disabled
              onSelect={() => setAction("Showing archived notes")}
            >
              Archive
            </CommandItem>
          </CommandGroup>
          <CommandSeparator />
          <CommandGroup heading="Workspace">
            <CommandItem
              id="cmd-settings"
              value="Open settings"
              keywords={["preferences"]}
              onSelect={() => setAction("Opened workspace settings")}
            >
              Open settings
              <CommandShortcut>⌘ ,</CommandShortcut>
            </CommandItem>
            <CommandItem
              id="cmd-delete"
              value="Delete workspace"
              variant="danger"
              onSelect={() => setAction("Requested workspace deletion")}
            >
              Delete workspace
            </CommandItem>
          </CommandGroup>
        </CommandList>
      </Command>
      <div
        style={{
          display: "flex",
          flexWrap: "wrap",
          alignItems: "center",
          justifyContent: "space-between",
          gap: 12,
        }}
      >
        <p
          id="cmd-status"
          role="status"
          style={{
            margin: 0,
            fontSize: "var(--fs-control)",
            color: "var(--v-text-2)",
          }}
        >
          {action || "Choose an action with the pointer or keyboard."}
        </p>
        <Button
          id="open-palette"
          variant="secondary"
          onClick={() => setDialogOpen(true)}
        >
          Open palette
        </Button>
      </div>
      <CommandDialog open={dialogOpen} onOpenChange={setDialogOpen}>
        <CommandInput placeholder="Jump to a command…" />
        <CommandList>
          <CommandEmpty>No matching command.</CommandEmpty>
          <CommandGroup heading="Quick actions">
            <CommandItem
              id="palette-note"
              value="Create note"
              onSelect={() => {
                setAction("Created note from palette");
                setDialogOpen(false);
              }}
            >
              Create note
              <CommandShortcut>⌘ N</CommandShortcut>
            </CommandItem>
            <CommandItem
              id="palette-share"
              value="Share link"
              onSelect={() => {
                setAction("Copied share link");
                setDialogOpen(false);
              }}
            >
              Share link
            </CommandItem>
          </CommandGroup>
        </CommandList>
      </CommandDialog>
    </div>
  );
}
