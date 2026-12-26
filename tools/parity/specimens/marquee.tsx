import * as React from "react";
import { Marquee, type MarqueeSpeed } from "@/registry/cojeev/ui/marquee";

function CardMarquee() {
  const [right, setRight] = React.useState(false);
  const [speed, setSpeed] = React.useState<MarqueeSpeed>("slow");
  const cards = [
    ["Make something useful", "Ideas into everyday tools"],
    ["Leave room to explore", "Small experiments welcome"],
    ["Share what you learn", "A good idea travels"],
    ["Find your own rhythm", "Steady is a good speed"],
  ];
  return (
    <>
      <div style={{ display: "flex", flexWrap: "wrap", alignItems: "center", gap: 12 }}>
        <button id="mq-direction" type="button" onClick={() => setRight(!right)}>Reverse direction</button>
        <label htmlFor="mq-pace">Pace</label>
        <select id="mq-pace" onChange={event => setSpeed(event.target.value as MarqueeSpeed)}>
          <option value="slow">Slow</option>
          <option value="normal">Normal</option>
          <option value="fast">Fast</option>
        </select>
      </div>
      <Marquee id="mq-cards" label="Ideas to carry with you" defaultPaused speed={speed} direction={right ? "right" : "left"}>
        {cards.map(([title, note]) => (
          <div key={title} style={{ display: "grid", gap: 4, padding: "10px 16px", background: "var(--card)", borderRadius: "var(--r-card)", fontSize: 14, lineHeight: "20px" }}>
            <strong>{title}</strong>
            <span>{note}</span>
          </div>
        ))}
      </Marquee>
    </>
  );
}

function WordMarquee() {
  const [deep, setDeep] = React.useState(false);
  const words = ["A little wonder", "Room to grow", "Ideas in motion"];
  return (
    <>
      <div>
        <button id="mq-depth" type="button" onClick={() => setDeep(!deep)}>Change depth</button>
      </div>
      <Marquee id="mq-words" label="Words with a little perspective" defaultPaused pixelsPerSecond={32} presentation="depth" respondToScroll depth={deep ? 1 : .65}>
        {words.map(word => (
          <strong key={word} style={{ display: "block", fontSize: "clamp(24px,4vw,48px)", lineHeight: 1.2 }}>{word}</strong>
        ))}
      </Marquee>
    </>
  );
}

export default function Specimen() {
  return (
    <div style={{ display: "grid", gap: 16, width: "100%", minWidth: 0 }}>
      <CardMarquee />
      <WordMarquee />
    </div>
  );
}
