import * as React from "react";
import { Button } from "@/registry/cojeev/ui/button";
import { DirectionProvider } from "@/registry/cojeev/ui/direction";
import { Switch } from "@/registry/cojeev/ui/switch";
import {
  Sheet,
  SheetClose,
  SheetContent,
  SheetDescription,
  SheetFooter,
  SheetHeader,
  SheetTitle,
  SheetTrigger,
} from "@/registry/cojeev/ui/sheet";

export default function Specimen() {
  const [checked, setChecked] = React.useState(true);
  const row = { display: "flex", flexWrap: "wrap", gap: 12, alignItems: "center" } as const;
  const switchRow = {
    display: "flex",
    alignItems: "center",
    justifyContent: "space-between",
    gap: 16,
  } as const;
  const plainTrigger = {
    padding: "8px 14px",
    border: "1px solid var(--v-border)",
    borderRadius: "var(--r-md)",
    background: "var(--v-surface)",
    color: "var(--v-text)",
    cursor: "pointer",
  } as const;

  return (
    <div style={{ display: "grid", gap: 16 }}>
      <div style={row}>
        <Sheet>
          <SheetTrigger asChild>
            <Button id="open-end">Workspace preferences</Button>
          </SheetTrigger>
          <SheetContent>
            <SheetHeader>
              <SheetTitle>Make yourself at home</SheetTitle>
            </SheetHeader>
            <SheetDescription>A few preferences for this example workspace.</SheetDescription>
            <div style={switchRow}>
              <span>Daily reflection</span>
              <Switch
                id="sheet-switch"
                checked={checked}
                onCheckedChange={setChecked}
                aria-label="Daily reflection"
              />
            </div>
            <p style={{ margin: 0, color: "var(--v-text-2)", fontSize: "var(--fs-meta)" }}>
              {checked ? "A daily reflection is enabled." : "Daily reflections are off."}
            </p>
            <SheetFooter>
              <SheetClose asChild>
                <Button id="done-end">Done</Button>
              </SheetClose>
            </SheetFooter>
          </SheetContent>
        </Sheet>

        <Sheet>
          <SheetTrigger id="open-plain-end" style={plainTrigger}>End (plain)</SheetTrigger>
          <SheetContent>
            <SheetHeader>
              <SheetTitle>End surface</SheetTitle>
            </SheetHeader>
            <SheetDescription>Opened from a plain trigger to isolate slide-inline motion.</SheetDescription>
            <SheetFooter>
              <SheetClose asChild>
                <Button variant="ghost">Close</Button>
              </SheetClose>
            </SheetFooter>
          </SheetContent>
        </Sheet>

        <Sheet>
          <SheetTrigger id="open-start" style={plainTrigger}>Start side</SheetTrigger>
          <SheetContent side="start" showCloseButton>
            <SheetHeader>
              <SheetTitle>Quick notes</SheetTitle>
            </SheetHeader>
            <SheetDescription>Anchored to the inline start edge with a close button.</SheetDescription>
            <p style={{ margin: 0, lineHeight: 1.6 }}>
              In left-to-right reading order, this sheet enters from the left edge.
            </p>
            <SheetFooter>
              <SheetClose asChild>
                <Button id="done-start" variant="ghost">Close</Button>
              </SheetClose>
            </SheetFooter>
          </SheetContent>
        </Sheet>

        <DirectionProvider dir="rtl">
          <Sheet>
            <SheetTrigger asChild>
              <Button id="open-rtl-start" variant="outline">RTL start</Button>
            </SheetTrigger>
            <SheetContent side="start" showCloseButton>
              <SheetHeader>
                <SheetTitle>ملاحظات سريعة</SheetTitle>
              </SheetHeader>
              <SheetDescription>تفتح هذه اللوحة من حافة البداية في اتجاه اليمين إلى اليسار.</SheetDescription>
              <SheetFooter>
                <SheetClose asChild>
                  <Button variant="ghost">إغلاق</Button>
                </SheetClose>
              </SheetFooter>
            </SheetContent>
          </Sheet>

          <Sheet>
            <SheetTrigger asChild>
              <Button id="open-rtl-override" variant="outline">Explicit LTR</Button>
            </SheetTrigger>
            <SheetContent side="end" dir="ltr">
              <SheetHeader>
                <SheetTitle>Explicit direction</SheetTitle>
              </SheetHeader>
              <SheetDescription>Explicit dir overrides the surrounding RTL DirectionProvider.</SheetDescription>
              <SheetFooter>
                <SheetClose asChild>
                  <Button variant="ghost">Done</Button>
                </SheetClose>
              </SheetFooter>
            </SheetContent>
          </Sheet>
        </DirectionProvider>
      </div>
      <p role="status" style={{ margin: 0, lineHeight: 1.6 }}>
        {checked ? "Daily reflection: on." : "Daily reflection: off."}
      </p>
    </div>
  );
}
