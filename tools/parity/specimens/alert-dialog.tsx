import * as React from "react";
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
  AlertDialogTrigger,
} from "@/registry/cojeev/ui/alert-dialog";
import { Button } from "@/registry/cojeev/ui/button";

export default function Specimen() {
  const [archived, setArchived] = React.useState(false);
  const [deleted, setDeleted] = React.useState(false);
  const row = { display: "flex", flexWrap: "wrap", gap: 16, alignItems: "center" } as const;
  const stack = { display: "grid", gap: 12, justifyItems: "start", minWidth: 0 } as const;
  const status = { fontSize: 13, color: "var(--v-text-2)" } as const;
  const plainTrigger = {
    padding: "8px 14px",
    border: "1px solid var(--v-border)",
    borderRadius: "var(--r-md)",
    background: "var(--v-surface)",
    color: "var(--v-text)",
    cursor: "pointer",
  } as const;
  return (
    <div style={row}>
      <div style={stack}>
        <AlertDialog>
          <AlertDialogTrigger asChild>
            <Button id="open" variant="danger">Archive example note</Button>
          </AlertDialogTrigger>
          <AlertDialogContent>
            <AlertDialogHeader>
              <AlertDialogTitle>Archive this note?</AlertDialogTitle>
            </AlertDialogHeader>
            <AlertDialogDescription>
              The note will move to the archive in this example. You can restore it below.
            </AlertDialogDescription>
            <AlertDialogFooter>
              <AlertDialogCancel>Keep note</AlertDialogCancel>
              <AlertDialogAction onClick={() => setArchived(true)}>
                Archive note
              </AlertDialogAction>
            </AlertDialogFooter>
          </AlertDialogContent>
        </AlertDialog>
        <p id="status" role="status" style={status}>
          {archived ? "Example note archived." : "Example note is in your notebook."}
        </p>
        {archived && (
          <Button id="restore" size="sm" variant="ghost" onClick={() => setArchived(false)}>
            Restore note
          </Button>
        )}
      </div>
      <div style={stack}>
        <AlertDialog>
          <AlertDialogTrigger id="open-close-btn" style={plainTrigger}>
            Delete project
          </AlertDialogTrigger>
          <AlertDialogContent showCloseButton>
            <AlertDialogHeader>
              <AlertDialogTitle>Delete project?</AlertDialogTitle>
            </AlertDialogHeader>
            <AlertDialogDescription>
              This permanently removes the project and its local snapshots.
            </AlertDialogDescription>
            <AlertDialogFooter>
              <AlertDialogAction onClick={() => setDeleted(true)}>
                Delete project
              </AlertDialogAction>
            </AlertDialogFooter>
          </AlertDialogContent>
        </AlertDialog>
        <p id="delete-status" role="status" style={status}>
          {deleted ? "Project deleted." : "Project is active."}
        </p>
      </div>
    </div>
  );
}
