import * as React from "react";
import { Button } from "@/registry/cojeev/ui/button";
import {
  Drawer,
  DrawerClose,
  DrawerContent,
  DrawerDescription,
  DrawerFooter,
  DrawerHeader,
  DrawerTitle,
  DrawerTrigger,
} from "@/registry/cojeev/ui/drawer";

export default function Specimen() {
  const [saved, setSaved] = React.useState(false);
  const [openCloseBtn, setOpenCloseBtn] = React.useState(false);
  const plainTrigger: React.CSSProperties = {
    padding: "8px 14px",
    border: "1px solid var(--v-border)",
    borderRadius: "var(--r-md)",
    background: "var(--v-surface)",
    color: "var(--v-text)",
    cursor: "pointer",
  };

  return (
    <div style={{ display: "grid", gap: 12 }}>
      <div style={{ display: "flex", flexWrap: "wrap", gap: 12, alignItems: "center" }}>
        <Drawer>
          <DrawerTrigger asChild>
            <Button id="open-default">Open daily reflection</Button>
          </DrawerTrigger>
          <DrawerContent>
            <DrawerHeader>
              <DrawerTitle>A moment to reflect</DrawerTitle>
            </DrawerHeader>
            <DrawerDescription>
              What was one useful thing you learned today?
            </DrawerDescription>
            <p style={{ margin: 0, lineHeight: 1.5 }}>
              Give yourself a little room to notice.
            </p>
            <DrawerFooter>
              <DrawerClose asChild>
                <Button id="close-default" variant="secondary">
                  Done for now
                </Button>
              </DrawerClose>
            </DrawerFooter>
          </DrawerContent>
        </Drawer>

        <Drawer open={openCloseBtn} onOpenChange={setOpenCloseBtn}>
          <DrawerTrigger id="open-close-btn" style={plainTrigger}>
            With close button
          </DrawerTrigger>
          <DrawerContent showCloseButton>
            <DrawerHeader>
              <DrawerTitle>Quick check-in</DrawerTitle>
            </DrawerHeader>
            <DrawerDescription>
              Mark today as complete or close this drawer.
            </DrawerDescription>
            <DrawerFooter>
              <DrawerClose asChild>
                <Button id="cancel-close-btn" variant="ghost">
                  Later
                </Button>
              </DrawerClose>
              <Button
                id="finish-btn"
                variant="secondary"
                onClick={() => {
                  setSaved(!saved);
                  setOpenCloseBtn(false);
                }}
              >
                {saved ? "Undo check-in" : "Mark complete"}
              </Button>
            </DrawerFooter>
          </DrawerContent>
        </Drawer>
      </div>
      <p role="status" style={{ margin: 0, lineHeight: 1.5 }}>
        {saved ? "Check-in saved." : "Not yet checked in."}
      </p>
    </div>
  );
}
