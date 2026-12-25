import * as React from "react";
import { NumberInput } from "@/registry/cojeev/ui/number-input";

export default function Specimen() {
  const [amount, setAmount] = React.useState<number | null>(24.5);
  const usd: Intl.NumberFormatOptions = { style: "currency", currency: "USD" };
  const deFrac: Intl.NumberFormatOptions = { minimumFractionDigits: 2 };
  const grid = {
    display: "grid",
    gridTemplateColumns: "repeat(auto-fit,minmax(260px,1fr))",
    gap: 12,
    maxWidth: 760,
  } as const;
  const field = { display: "grid", gap: 4, minWidth: 0 } as const;
  const lbl = { fontSize: 12, color: "var(--v-text-2)" } as const;
  const controls = {
    display: "flex",
    flexWrap: "wrap",
    gap: 8,
    marginBottom: 12,
  } as const;

  return (
    <>
      <div style={controls}>
        <button
          id="add-five"
          type="button"
          onClick={() => setAmount((prev) => Math.min(500, (prev ?? 0) + 5))}
        >
          +5
        </button>
        <button id="reset-val" type="button" onClick={() => setAmount(24.5)}>
          Reset
        </button>
        <button id="clear-val" type="button" onClick={() => setAmount(null)}>
          Clear
        </button>
      </div>
      <div style={grid}>
        <div style={field}>
          <label style={lbl} htmlFor="stepper">
            Stepper
          </label>
          <NumberInput
            id="stepper"
            appearance="contour"
            value={amount}
            onValueChange={setAmount}
            min={0}
            max={500}
            step={0.5}
            format={usd}
          />
        </div>
        <div style={field}>
          <label style={lbl} htmlFor="quantity">
            Quantity
          </label>
          <NumberInput
            id="quantity"
            presentation="quantity"
            appearance="inset"
            radius="round"
            defaultValue={12}
            min={0}
            max={20}
            step={1}
          />
        </div>
        <div style={field}>
          <label style={lbl} htmlFor="scrub">
            Scrub
          </label>
          <NumberInput
            id="scrub"
            presentation="scrub"
            appearance="contour"
            value={amount}
            onValueChange={setAmount}
            min={0}
            max={500}
            step={0.5}
            format={usd}
          />
        </div>
        <div style={field}>
          <label style={lbl} htmlFor="de-input">
            Editorial (de-DE)
          </label>
          <NumberInput
            id="de-input"
            appearance="editorial"
            defaultValue={1250.5}
            locale="de-DE"
            step={0.5}
            format={deFrac}
          />
        </div>
        <div style={field}>
          <label style={lbl} htmlFor="disabled-input">
            Disabled
          </label>
          <NumberInput id="disabled-input" value={0.2} disabled />
        </div>
        <div style={field}>
          <label style={lbl} htmlFor="readonly-input">
            Readonly
          </label>
          <NumberInput id="readonly-input" value={8} readOnly />
        </div>
        <div style={field}>
          <label style={lbl} htmlFor="invalid-input">
            Invalid
          </label>
          <NumberInput
            id="invalid-input"
            defaultValue={5}
            min={0}
            max={10}
            aria-invalid="true"
          />
        </div>
      </div>
    </>
  );
}
