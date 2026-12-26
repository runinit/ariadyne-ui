import * as React from "react";
import { Button } from "@/registry/cojeev/ui/button";
import { Icon } from "@/registry/cojeev/ui/icon";
import { Input } from "@/registry/cojeev/ui/input";
import { Label } from "@/registry/cojeev/ui/label";
import {
  Dialog,
  DialogBody,
  DialogClose,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
  DialogTrigger,
} from "@/registry/cojeev/ui/dialog";

const STUDY_IMAGE =
  "data:image/svg+xml,%3Csvg%20xmlns%3D%22http%3A%2F%2Fwww.w3.org%2F2000%2Fsvg%22%20viewBox%3D%220%200%20800%20600%22%3E%3Crect%20width%3D%22800%22%20height%3D%22600%22%20fill%3D%22%23aec9d1%22%2F%3E%3Cpath%20d%3D%22M0%20470Q180%20150%20370%20380T800%20290V600H0%22%20fill%3D%22%23a7b974%22%2F%3E%3Ccircle%20cx%3D%22500%22%20cy%3D%22210%22%20r%3D%22154%22%20fill%3D%22%23edacc6%22%2F%3E%3Ccircle%20cx%3D%22140%22%20cy%3D%2290%22%20r%3D%2290%22%20fill%3D%22%23f1d58d%22%2F%3E%3Cpath%20d%3D%22M50%20500Q270%2030%20710%20480M30%20550Q330%2090%20750%20530%22%20fill%3D%22none%22%20stroke%3D%22%2325332d%22%20stroke-width%3D%223%22%2F%3E%3Cpath%20d%3D%22M500%20110v200M400%20210h200%22%20stroke%3D%22%2325332d%22%20stroke-width%3D%222%22%2F%3E%3C%2Fsvg%3E";

export default function Specimen() {
  const [name, setName] = React.useState("Room for good ideas");
  const [draft, setDraft] = React.useState("Room for good ideas");
  const [kept, setKept] = React.useState(false);
  const [confirmOpen, setConfirmOpen] = React.useState(false);
  const [editorOpen, setEditorOpen] = React.useState(false);

  const row = { display: "flex", flexWrap: "wrap", gap: 12, alignItems: "center" } as const;

  return (
    <div style={{ display: "grid", gap: 16 }}>
      <div className="v-dialog-example__slip">
        <span className="v-dialog-example__eyebrow">One note. Three moments.</span>
        <strong>{name}</strong>
        <p style={{ margin: 0, lineHeight: 1.6 }}>Confirm a choice, shape a draft or look a little closer.</p>
      </div>
      <div style={row}>
        <Dialog>
          <DialogTrigger asChild>
            <Button id="open-default" variant="secondary">Default</Button>
          </DialogTrigger>
          <DialogContent>
            <DialogHeader>
              <DialogTitle>Quiet reminder</DialogTitle>
            </DialogHeader>
            <DialogDescription>The unstyled layout keeps the original canvas card without an appearance surface.</DialogDescription>
            <DialogFooter>
              <DialogClose asChild>
                <Button id="close-default" variant="ghost">Close</Button>
              </DialogClose>
            </DialogFooter>
          </DialogContent>
        </Dialog>

        <Dialog open={confirmOpen} onOpenChange={setConfirmOpen}>
          <DialogTrigger asChild>
            <Button id="open-confirmation">
              <Icon name="plus" />
              Confirmation
            </Button>
          </DialogTrigger>
          <DialogContent appearance="confirmation" showCloseButton>
            <DialogHeader>
              <span className="v-dialog__stamp" aria-hidden="true">
                <Icon name="bookmark" />
              </span>
              <DialogTitle>Give this idea a home.</DialogTitle>
              <DialogDescription>Keep this note in the local sample collection. Nothing is sent anywhere.</DialogDescription>
            </DialogHeader>
            <DialogBody aria-label="Note detail">
              <p style={{ margin: 0, lineHeight: 1.7 }}>
                <strong>{name}</strong>
                <br />
                An idea can start small. Keep it nearby until the next piece arrives.
              </p>
            </DialogBody>
            <DialogFooter>
              <DialogClose asChild>
                <Button id="cancel-confirmation" variant="ghost">Cancel</Button>
              </DialogClose>
              <Button
                id="keep-note"
                onClick={() => {
                  setKept(!kept);
                  setConfirmOpen(false);
                }}
              >
                {kept ? "Remove from collection" : "Keep this note"}
                <Icon name="bookmark" />
              </Button>
            </DialogFooter>
          </DialogContent>
        </Dialog>

        <Dialog
          open={editorOpen}
          onOpenChange={(value) => {
            setEditorOpen(value);
            if (value) setDraft(name);
          }}
        >
          <DialogTrigger asChild>
            <Button id="open-editor" variant="outline">
              <Icon name="pencil" />
              Editor
            </Button>
          </DialogTrigger>
          <DialogContent appearance="editor" showCloseButton>
            <DialogHeader>
              <span className="v-dialog__stamp" aria-hidden="true">
                <Icon name="pencil" />
              </span>
              <DialogTitle>A name worth keeping.</DialogTitle>
              <DialogDescription>A small change to this sample note. Cancel leaves the original intact.</DialogDescription>
            </DialogHeader>
            <DialogBody aria-label="Note editor">
              <form
                id="dialog-note-form"
                style={{ display: "grid", gap: 12, padding: 12 }}
                onSubmit={(e) => {
                  e.preventDefault();
                  const trimmed = draft.trim();
                  if (trimmed) {
                    setName(trimmed);
                    setEditorOpen(false);
                  }
                }}
              >
                <Label htmlFor="dialog-note-name">Note name</Label>
                <Input
                  id="dialog-note-name"
                  value={draft}
                  onChange={(e) => setDraft(e.target.value)}
                  appearance="editorial"
                  autoComplete="off"
                  required
                  maxLength={80}
                />
                <small>Up to 80 characters. Saved in this example only.</small>
              </form>
            </DialogBody>
            <DialogFooter>
              <DialogClose asChild>
                <Button id="cancel-editor" variant="ghost">Cancel</Button>
              </DialogClose>
              <Button id="save-note" type="submit" form="dialog-note-form" disabled={!draft.trim()}>
                Save name
                <Icon name="arrow-right" />
              </Button>
            </DialogFooter>
          </DialogContent>
        </Dialog>

        <Dialog>
          <DialogTrigger asChild>
            <Button id="open-exhibit" variant="outline">
              <Icon name="eye" />
              Exhibit
            </Button>
          </DialogTrigger>
          <DialogContent appearance="exhibit" showCloseButton>
            <DialogHeader>
              <span className="v-dialog__stamp" aria-hidden="true">
                <Icon name="eye" />
              </span>
              <DialogTitle>{name}</DialogTitle>
              <DialogDescription>A field study in colour, contour and a little room to think.</DialogDescription>
            </DialogHeader>
            <DialogBody aria-label="Exhibit detail">
              <div className="v-dialog__exhibit">
                <img src={STUDY_IMAGE} alt="Pink sun, olive hills and two fine ink contours" />
                <div>
                  <strong>Collect. Connect. Continue.</strong>
                  <p style={{ margin: 0, lineHeight: 1.7 }}>A simple composition with a clear centre of attention. The ink line carries your eye through it.</p>
                  <dl>
                    <dt>Medium</dt>
                    <dd>Locally authored SVG</dd>
                    <dt>Collection</dt>
                    <dd>Notebook studies ·01</dd>
                  </dl>
                </div>
              </div>
            </DialogBody>
            <DialogFooter>
              <DialogClose asChild>
                <Button variant="ghost">Close</Button>
              </DialogClose>
            </DialogFooter>
          </DialogContent>
        </Dialog>
      </div>
      <p role="status" style={{ margin: 0, lineHeight: 1.6 }}>
        {kept ? "Kept in this sample collection." : "Not yet kept."} Current name: {name}.
      </p>
    </div>
  );
}
