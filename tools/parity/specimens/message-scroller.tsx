import * as React from "react";
import { Button } from "@/registry/cojeev/ui/button";
import {
  Message,
  MessageContent,
  MessageDescription,
} from "@/registry/cojeev/ui/message";
import {
  MessageScroller,
  MessageScrollerJump,
} from "@/registry/cojeev/ui/message-scroller";

const bubbleIn: React.CSSProperties = {
  padding: "10px 14px",
  background: "var(--card)",
  fontSize: "var(--fs-control)",
  lineHeight: 1.45,
  color: "var(--v-text)",
};
const bubbleMe: React.CSSProperties = {
  padding: "10px 14px",
  background: "var(--v-pink-soft)",
  fontSize: "var(--fs-control)",
  lineHeight: 1.45,
  color: "var(--v-text)",
};
const statusStyle: React.CSSProperties = {
  fontSize: "var(--fs-meta)",
  color: "var(--muted-foreground)",
};

export default function Specimen() {
  const [messages, setMessages] = React.useState([
    "A place to gather ideas.",
    "Follow the thread that feels useful.",
    "Small steps are still steps.",
    "Keep the context close at hand.",
    "Let’s make a little room to think.",
  ]);
  const [atBottom, setAtBottom] = React.useState(true);

  return (
    <div style={{ display: "grid", gap: 14, width: "100%", maxWidth: 560, minWidth: 0 }}>
      <MessageScroller
        id="ms-primary"
        aria-label="Conversation thread"
        style={{ height: 260 }}
        onAtBottomChange={setAtBottom}
      >
        {messages.map((message, i) => (
          <Message key={i} variant={i % 2 === 1 ? "me" : "default"}>
            <MessageContent>
              <div
                className="v-bubble"
                style={i % 2 === 1 ? bubbleMe : bubbleIn}
              >
                {message}
              </div>
              <MessageDescription>
                {i % 2 === 1 ? `You · note ${i + 1}` : `Cojeev · note ${i + 1}`}
              </MessageDescription>
            </MessageContent>
          </Message>
        ))}
        <MessageScrollerJump id="ms-jump" />
      </MessageScroller>
      <div
        style={{
          display: "flex",
          flexWrap: "wrap",
          alignItems: "center",
          justifyContent: "space-between",
          gap: 12,
        }}
      >
        <Button
          id="ms-add"
          onClick={() =>
            setMessages((items) => [
              ...items,
              `New thought ${items.length + 1}: keep what matters.`,
            ])
          }
        >
          Add a message
        </Button>
        <span id="ms-status" style={statusStyle}>
          {atBottom ? "Following latest" : "Paused — scrolled up"}
        </span>
      </div>
      <MessageScroller
        id="ms-auto"
        aria-label="Short notes"
        scrollbarType="auto"
        style={{ height: 124 }}
      >
        <Message>
          <MessageContent>
            <div className="v-bubble" style={bubbleIn}>
              Auto rail stays quiet when notes fit.
            </div>
            <MessageDescription>Cojeev · auto scrollbar</MessageDescription>
          </MessageContent>
        </Message>
        <MessageScrollerJump id="ms-auto-jump">Latest</MessageScrollerJump>
      </MessageScroller>
    </div>
  );
}
