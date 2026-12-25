import * as React from "react";
import { Button } from "@/registry/cojeev/ui/button";

export default function Specimen() {
  const [busy, setBusy] = React.useState(false);
  const [plain, setPlain] = React.useState(false);
  const [count, setCount] = React.useState(0);
  const row = { display: "flex", flexWrap: "wrap", gap: 12, alignItems: "center", marginBottom: 16 } as const;
  return (
    <>
      <div style={row}>
        <Button>Default</Button>
        <Button variant="accent">Accent</Button>
        <Button variant="secondary">Secondary</Button>
        <Button variant="ghost">Ghost</Button>
        <Button variant="outline">Outline</Button>
        <Button variant="danger">Danger</Button>
      </div>
      <div style={row}>
        <Button size="sm">Small</Button>
        <Button size="lg">Large</Button>
        <Button shape="card" variant="outline">Card</Button>
        <Button shape="pill" radius="soft">Soft</Button>
        <Button disabled>Disabled</Button>
        <Button loading>Loading</Button>
        <Button loading disabled variant="accent">Both</Button>
        <Button loading loadingIndicator="…">Custom</Button>
        <Button variant="secondary" asChild><a href="#link">Link</a></Button>
      </div>
      <Button fullWidth>Full width</Button>
      <div style={{ ...row, marginTop: 16 }}>
        <Button id="action" variant={plain ? "ghost" : "accent"} loading={busy} onClick={() => setCount(count + 1)}>
          {count > 0 ? <b>{`Pressed ${count}`}</b> : "Press"}
        </Button>
        <button id="busy" onClick={() => setBusy(!busy)}>busy</button>
        <button id="plain" onClick={() => setPlain(!plain)}>plain</button>
        <form onSubmit={(event) => { event.preventDefault(); setCount(count + 1); }}>
          <Button id="submit" type="submit">Submit</Button>
        </form>
      </div>
    </>
  );
}
