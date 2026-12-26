import * as React from "react";
import { Button } from "@/registry/cojeev/ui/button";
import {
  Toast,
  ToastAction,
  ToastClose,
  ToastDescription,
  ToastIndicator,
  ToastProvider,
  ToastTitle,
  ToastViewport,
} from "@/registry/cojeev/ui/toast";

export default function Specimen() {
  const [actionableOpen, setActionableOpen] = React.useState(true);
  const [plainOpen, setPlainOpen] = React.useState(false);
  const [status, setStatus] = React.useState("Example note saved on this page.");

  return (
    <ToastProvider>
      <div className="v-toast-demo">
        <div style={{ display: "flex", flexWrap: "wrap", gap: "var(--s-2)", alignItems: "center" }}>
          <Button
            id="toast-save"
            onClick={() => {
              setStatus("Example note saved on this page.");
              setActionableOpen(true);
            }}
          >
            Save example note
          </Button>
          <Button
            id="toast-plain-trigger"
            variant="outline"
            onClick={() => setPlainOpen((open) => !open)}
          >
            Toggle plain toast
          </Button>
          <span id="toast-status" className="v-toast-demo__status" role="status">
            {status}
          </span>
        </div>
        <Toast id="toast-compact" appearance="compact" variant="cream" durable>
          <ToastIndicator />
          <ToastTitle>Note kept</ToastTitle>
          <ToastClose id="toast-compact-close" aria-label="Dismiss notification" />
        </Toast>
        <Toast
          id="toast-actionable"
          appearance="actionable"
          durable
          open={actionableOpen}
          onOpenChange={setActionableOpen}
        >
          <ToastIndicator />
          <ToastTitle>Note saved</ToastTitle>
          <ToastDescription>One small thought is ready for you to return to.</ToastDescription>
          <ToastAction
            id="toast-action-undo"
            altText="Undo saving this example note"
            onClick={() => setStatus("Save undone. Your example note is not saved.")}
          >
            Undo
          </ToastAction>
          <ToastClose id="toast-action-close" aria-label="Dismiss notification" />
        </Toast>
        <Toast id="toast-receipt" appearance="receipt" variant="danger" durable>
          <ToastIndicator />
          <ToastTitle>Sync interrupted</ToastTitle>
          <ToastDescription>Field notes.md</ToastDescription>
          <div className="v-toast__receipt">
            <span>
              Destination<strong>Personal notebook</strong>
            </span>
            <span>
              Storage<strong>Local example only</strong>
            </span>
          </div>
          <ToastClose id="toast-receipt-close" aria-label="Dismiss notification" />
        </Toast>
        <Toast id="toast-plain" durable open={plainOpen} onOpenChange={setPlainOpen}>
          <ToastTitle>Saved</ToastTitle>
          <ToastDescription>Default bar layout.</ToastDescription>
          <ToastClose id="toast-plain-close" aria-label="Dismiss notification" />
        </Toast>
        <ToastViewport className="v-toast-demo__viewport" />
      </div>
    </ToastProvider>
  );
}
