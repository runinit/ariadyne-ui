import * as React from "react";
import {
  Message,
  MessageContent,
  MessageDescription,
} from "@/registry/cojeev/ui/message";

const avatarIn: React.CSSProperties = {
  width: 36,
  height: 36,
  borderRadius: "var(--r-pill)",
  background: "var(--v-pink-soft)",
  color: "var(--v-text)",
  display: "grid",
  placeItems: "center",
  fontSize: "var(--fs-caps)",
  fontWeight: "var(--fw-semibold)",
};
const avatarMe: React.CSSProperties = {
  width: 36,
  height: 36,
  borderRadius: "var(--r-pill)",
  background: "var(--v-blue-soft)",
  color: "var(--v-text)",
  display: "grid",
  placeItems: "center",
  fontSize: "var(--fs-caps)",
  fontWeight: "var(--fw-semibold)",
};
const bubbleIn: React.CSSProperties = {
  padding: "10px 14px",
  background: "var(--card)",
  border: "1px solid var(--v-border)",
  fontSize: "var(--fs-control)",
  lineHeight: 1.45,
};
const bubbleMe: React.CSSProperties = {
  padding: "10px 14px",
  background: "var(--v-pink-soft)",
  border: "1px solid var(--v-border)",
  fontSize: "var(--fs-control)",
  lineHeight: 1.45,
};
const toggleBtn: React.CSSProperties = {
  padding: "8px 14px",
  minHeight: 44,
  borderRadius: "var(--r-pill)",
  background: "var(--card)",
  color: "var(--v-text)",
  border: "1px solid var(--v-border)",
  fontSize: "var(--fs-control)",
  fontWeight: "var(--fw-semibold)",
  cursor: "pointer",
  justifySelf: "start",
};

export default function Specimen() {
  const [isMe, setIsMe] = React.useState(false);

  return (
    <div style={{ display: "grid", gap: 16, width: "100%", maxWidth: 640, minWidth: 0 }}>
      <Message id="msg-default">
        <div data-slot="avatar" style={avatarIn}>SJ</div>
        <MessageContent>
          <div className="v-bubble" style={bubbleIn}>I have grouped your notes into three themes.</div>
          <div className="v-bubble" style={bubbleIn}>Want to review the summary next?</div>
          <MessageDescription>Cojeev · 09:41</MessageDescription>
        </MessageContent>
      </Message>
      <Message id="msg-me" variant="me">
        <div data-slot="avatar" style={avatarMe}>You</div>
        <MessageContent>
          <div className="v-bubble" style={bubbleMe}>Let’s start with the reading list.</div>
          <div className="v-bubble" style={bubbleMe}>Keep the references together.</div>
          <MessageDescription>You · 09:42</MessageDescription>
        </MessageContent>
      </Message>
      <Message id="msg-article" as="article">
        <svg
          aria-hidden="true"
          width="24"
          height="24"
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          strokeWidth="2"
          strokeLinecap="round"
          strokeLinejoin="round"
          style={{ color: "var(--muted-foreground)" }}
        >
          <circle cx="12" cy="12" r="9" />
          <path d="M12 8v4l3 2" />
        </svg>
        <MessageContent>
          <div className="v-bubble" style={bubbleIn}>supercalifragilisticexpialidocious-reading-list-identifier-0123456789</div>
          <MessageDescription as="span">Archive · 09:45</MessageDescription>
        </MessageContent>
      </Message>
      <div style={{ display: "grid", gap: 10, paddingTop: 8, borderTop: "1px solid var(--v-border)", minWidth: 0 }}>
        <button
          id="msg-toggle"
          type="button"
          style={toggleBtn}
          onClick={() => setIsMe((prev) => !prev)}
        >
          {isMe ? "Switch to default" : "Switch to me"}
        </button>
        <Message id="msg-live" variant={isMe ? "me" : "default"}>
          <div data-slot="avatar" style={isMe ? avatarMe : avatarIn}>
            {isMe ? "You" : "SJ"}
          </div>
          <MessageContent>
            <div className="v-bubble" style={isMe ? bubbleMe : bubbleIn}>
              {isMe ? "Aligned to the trailing edge." : "Aligned to the leading edge."}
            </div>
            <MessageDescription>
              {isMe ? "You · 09:46" : "Cojeev · 09:46"}
            </MessageDescription>
          </MessageContent>
        </Message>
      </div>
    </div>
  );
}
