import * as React from "react";
import {
  Bubble,
  BubbleContent,
  BubbleGap,
  BubbleReaction,
  BubbleRow,
  BubbleTime,
  BubbleTyping,
} from "@/registry/cojeev/ui/bubble";
import { Button } from "@/registry/cojeev/ui/button";
import { MotionPresence, MotionSurface } from "@/registry/cojeev/ui/presence";

export default function Specimen() {
  const [reacted, setReacted] = React.useState(false);
  const [typing, setTyping] = React.useState(true);

  return (
    <div style={{ display: "grid", gap: 16, width: "100%", maxWidth: 560, minWidth: 0 }}>
      <Bubble id="bubble-thread">
        <BubbleRow>
          <div
            className="v-avatar"
            style={{
              borderRadius: 999,
              background: "var(--v-pink-soft)",
              color: "var(--v-text)",
              display: "grid",
              placeItems: "center",
            }}
          >
            SJ
          </div>
          <BubbleContent>Small steps leave room for good ideas.</BubbleContent>
        </BubbleRow>
        <BubbleRow>
          <div style={{ display: "grid", minWidth: 0, gap: 4 }}>
            <BubbleContent variant="tail">
              long-reference-token-0123456789-abcdefghijklmnopqrstuvwxyz
            </BubbleContent>
            <BubbleReaction
              id="bubble-reaction"
              aria-label={reacted ? "Remove appreciation" : "Appreciate this thought"}
              aria-pressed={reacted}
              onClick={() => setReacted((value) => !value)}
            >
              <span aria-hidden="true">♥</span>
              <span>{reacted ? 1 : 0}</span>
            </BubbleReaction>
          </div>
        </BubbleRow>
        <BubbleTime>09:41</BubbleTime>
        <BubbleGap />
        <BubbleRow variant="me">
          <BubbleContent variant="me" className="-tail">
            Let’s keep the layout quiet and clear.
          </BubbleContent>
        </BubbleRow>
        <BubbleTime as="time">09:42</BubbleTime>
        <MotionPresence>
          {typing && (
            <MotionSurface key="typing" preset="rise">
              <BubbleRow>
                <BubbleContent>
                  <BubbleTyping id="bubble-typing" label="Typing preview" />
                </BubbleContent>
              </BubbleRow>
            </MotionSurface>
          )}
        </MotionPresence>
      </Bubble>
      <Button
        id="typing-toggle"
        variant="secondary"
        aria-pressed={typing}
        style={{ justifySelf: "start" }}
        onClick={() => setTyping((value) => !value)}
      >
        {typing ? "Hide typing preview" : "Show typing preview"}
      </Button>
    </div>
  );
}
