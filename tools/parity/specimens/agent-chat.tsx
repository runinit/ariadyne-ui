import * as React from "react";
import {
  AgentChat,
  AgentChatAside,
  AgentChatComposer,
  AgentChatHeader,
  AgentChatLayout,
  AgentChatMain,
  AgentChatMessage,
  AgentChatOptions,
  AgentChatPermission,
  AgentChatProgress,
  AgentChatThread,
  type AgentChatAttachment,
  type AgentChatOption,
  type AgentChatStep,
} from "@/registry/cojeev/ui/agent-chat";
import type { AgentStatus } from "@/registry/cojeev/ui/agent-state";
import { Button } from "@/registry/cojeev/ui/button";

type DemoMode = "default" | "options" | "running" | "error";

const DEMO_ATTACHMENTS: AgentChatAttachment[] = [
  {
    id: "att-1",
    name: "working-notes.md",
    detail: "12 KB · local",
  },
];

const DEMO_OPTIONS: AgentChatOption[] = [
  {
    value: "brief",
    label: "A short brief",
    description: "Three useful points to move forward.",
  },
  {
    value: "plan",
    label: "A thoughtful plan",
    description: "Steps with extra context.",
  },
  {
    value: "full",
    label: "Full archive",
    description: "Unavailable in this preview.",
    disabled: true,
  },
];

function demoSteps(mode: DemoMode): AgentChatStep[] {
  if (mode === "default") {
    return [
      { id: "s1", label: "Understand the request", status: "complete" },
      { id: "s2", label: "Check with you", detail: "Waiting for permission", status: "current" },
      { id: "s3", label: "Prepare a sample result", status: "pending" },
    ];
  }
  if (mode === "options") {
    return [
      { id: "s1", label: "Understand the request", status: "complete" },
      { id: "s2", label: "Choose an output format", status: "current" },
    ];
  }
  if (mode === "running") {
    return [
      { id: "s1", label: "Understand the request", status: "complete" },
      { id: "s2", label: "Prepare a sample result", detail: "Shaping the summary", status: "current" },
    ];
  }
  return [
    { id: "s1", label: "Understand the request", status: "complete" },
    { id: "s2", label: "Prepare a sample result", detail: "Interrupted", status: "error" },
  ];
}

export default function Specimen() {
  const [mode, setMode] = React.useState<DemoMode>("default");
  const [draft, setDraft] = React.useState("");
  const [attachments, setAttachments] = React.useState<AgentChatAttachment[]>([]);
  const [permission, setPermission] = React.useState<"pending" | "allowed" | "denied">("pending");
  const [selectedOption, setSelectedOption] = React.useState<string | undefined>(undefined);
  const [messages, setMessages] = React.useState<Array<{ id: number; from: "agent" | "user"; text: string }>>([]);
  const [nextId, setNextId] = React.useState(1);
  const [log, setLog] = React.useState("Ready");

  const status: AgentStatus =
    mode === "running" ? "working" : mode === "error" ? "error" : "needs-input";

  return (
    <AgentChatLayout style={{ maxWidth: 980 }}>
      <AgentChatMain style={{ display: "grid", gap: 10 }}>
        <div style={{ display: "grid", gap: 4 }}>
          <h3
            style={{
              margin: 0,
              font: "var(--fw-semibold) var(--fs-lead)/1.3 var(--font-display)",
              color: "var(--v-text)",
            }}
          >
            Conversation controls
          </h3>
          <p style={{ margin: 0, fontSize: "var(--fs-small)", color: "var(--v-text-2)" }}>
            Switch workflow states to inspect progress, permissions, choices, attachments, and stop.
          </p>
        </div>
        <div
          role="group"
          aria-label="Chat demo controls"
          style={{ display: "flex", flexWrap: "wrap", gap: 6 }}
        >
          <Button
            id="ac-mode-default"
            size="sm"
            variant={mode === "default" ? "default" : "secondary"}
            onClick={() => {
              setMode("default");
              setPermission("pending");
              setLog("Mode: default");
            }}
          >
            Default
          </Button>
          <Button
            id="ac-mode-options"
            size="sm"
            variant={mode === "options" ? "default" : "secondary"}
            onClick={() => {
              setMode("options");
              setSelectedOption(undefined);
              setLog("Mode: options");
            }}
          >
            Options
          </Button>
          <Button
            id="ac-mode-running"
            size="sm"
            variant={mode === "running" ? "default" : "secondary"}
            onClick={() => {
              setMode("running");
              setLog("Mode: running");
            }}
          >
            Running
          </Button>
          <Button
            id="ac-mode-error"
            size="sm"
            variant={mode === "error" ? "default" : "secondary"}
            onClick={() => {
              setMode("error");
              setLog("Mode: error");
            }}
          >
            Error
          </Button>
          <Button
            id="ac-attach-toggle"
            size="sm"
            variant="secondary"
            onClick={() => {
              if (attachments.length === 0) {
                setAttachments(DEMO_ATTACHMENTS);
                setLog("Attached working-notes.md");
              } else {
                setAttachments([]);
                setLog("Cleared attachments");
              }
            }}
          >
            {attachments.length > 0 ? "Clear files" : "Add file"}
          </Button>
        </div>
        <p id="ac-log" role="status" style={{ margin: 0, fontSize: "var(--fs-meta)", color: "var(--v-text-2)" }}>
          {log}
        </p>
      </AgentChatMain>
      <AgentChatAside>
        <AgentChat style={{ height: 620, minHeight: 440 }}>
          <AgentChatHeader
            title="A little room to think"
            description="Cojeev · your working companion"
            status={status}
          />
          <AgentChatThread>
            <AgentChatMessage from="user" author="You" meta="09:41">
              <p>Turn my notes into a clear next step.</p>
            </AgentChatMessage>
            <AgentChatMessage author="Cojeev" meta="09:41">
              <p>I put a small workflow together. Review the step below before I continue.</p>
              <AgentChatProgress steps={demoSteps(mode)} />
              {(mode === "default" || mode === "running") && (
                <AgentChatPermission
                  title="Use the selected context?"
                  description="Only the listed file is included."
                  scope="working-notes.md"
                  decision={permission}
                  onDecision={(choice) => {
                    setPermission(choice);
                    setLog(`Decision: ${choice}`);
                  }}
                />
              )}
              {mode === "options" && (
                <AgentChatOptions
                  title="Choose a format"
                  options={DEMO_OPTIONS}
                  value={selectedOption}
                  onValueChange={(next) => {
                    setSelectedOption(next);
                    setLog(`Selected: ${next}`);
                  }}
                  onConfirm={(confirmed) => {
                    setLog(`Confirmed: ${confirmed}`);
                    setMode("running");
                  }}
                />
              )}
            </AgentChatMessage>
            {messages.map((entry) => (
              <AgentChatMessage
                key={entry.id}
                from={entry.from}
                author={entry.from === "user" ? "You" : "Cojeev"}
              >
                <p>{entry.text}</p>
              </AgentChatMessage>
            ))}
          </AgentChatThread>
          <AgentChatComposer
            value={draft}
            onValueChange={setDraft}
            onSend={() => {
              const text = draft.trim();
              const body = text.length > 0 ? text : `Sent ${attachments.length} attachment(s)`;
              setMessages((prev) => [...prev, { id: nextId, from: "user", text: body }]);
              setNextId((n) => n + 1);
              setDraft("");
              setAttachments([]);
              setLog(`Sent: ${body}`);
            }}
            status={status}
            onStop={() => {
              setMode("default");
              setLog("Stopped");
            }}
            attachments={attachments}
            onAttach={(files) => {
              setAttachments((current) => [
                ...current,
                ...files.map((file, index) => ({
                  id: `upload-${current.length}-${index}`,
                  name: file.name,
                  detail: `${Math.max(1, Math.ceil(file.size / 1024))} KB · local`,
                })),
              ]);
              setLog("Files attached");
            }}
            onRemoveAttachment={(removeId) => {
              setAttachments((current) => current.filter((item) => item.id !== removeId));
              setLog("Removed attachment");
            }}
            error={mode === "error" ? "Demo interruption. Retry to continue." : undefined}
            onRetry={() => {
              setMode("running");
              setLog("Retried");
            }}
          />
        </AgentChat>
      </AgentChatAside>
    </AgentChatLayout>
  );
}
