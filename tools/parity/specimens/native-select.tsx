import * as React from "react";
import { NativeSelect, NativeSelectOptGroup, NativeSelectOption } from "@/registry/cojeev/ui/native-select";

export default function Specimen() {
  const [selected, setSelected] = React.useState("b");
  const row = { display: "flex", flexWrap: "wrap", gap: 12, alignItems: "center", marginBottom: 16 } as const;
  return (
    <>
      <div style={row}>
        <NativeSelect id="basic" aria-label="Fruit" value={selected} onChange={(e) => setSelected(e.target.value)}>
          <NativeSelectOption value="a">Apple</NativeSelectOption>
          <NativeSelectOption value="b">Berry</NativeSelectOption>
          <NativeSelectOption value="c" disabled>Citrus</NativeSelectOption>
        </NativeSelect>
        <NativeSelect variant="ink" aria-label="Theme">
          <NativeSelectOptGroup label="Paper">
            <NativeSelectOption value="warm">Warm</NativeSelectOption>
            <NativeSelectOption value="cool">Cool</NativeSelectOption>
          </NativeSelectOptGroup>
        </NativeSelect>
        <NativeSelect disabled aria-label="Locked">
          <NativeSelectOption value="x">Locked</NativeSelectOption>
        </NativeSelect>
      </div>
      <div style={row}>
        <NativeSelect appearance="contour" radius="soft" aria-label="Contour">
          <NativeSelectOption value="1">Contour soft</NativeSelectOption>
        </NativeSelect>
        <NativeSelect appearance="editorial" aria-label="Editorial">
          <NativeSelectOption value="2">Editorial</NativeSelectOption>
        </NativeSelect>
        <NativeSelect appearance="inset" aria-label="Inset">
          <NativeSelectOption value="3">Inset</NativeSelectOption>
        </NativeSelect>
      </div>
      <div style={row}>
        <NativeSelect size={3} aria-label="Listbox">
          <NativeSelectOption value="1">One</NativeSelectOption>
          <NativeSelectOption value="2">Two</NativeSelectOption>
          <NativeSelectOption value="3">Three</NativeSelectOption>
        </NativeSelect>
        <span id="value">{selected}</span>
      </div>
    </>
  );
}
