import * as React from "react";
import { AnimatedNumber } from "@/registry/cojeev/ui/animated-number";

export default function Specimen() {
  const [value, setValue] = React.useState(1240.75);
  const row = { display: "flex", flexWrap: "wrap", gap: 24, alignItems: "baseline", marginBottom: 16 } as const;
  const usd: Intl.NumberFormatOptions = { style: "currency", currency: "USD" };
  return (
    <>
      <div style={{ marginBottom: 12 }}>
        <button id="update" onClick={() => setValue(1876.25)}>Update</button>
      </div>
      <div style={row}>
        <AnimatedNumber id="count" value={value} format={usd} />
        <AnimatedNumber id="roll" value={value} from={0} treatment="roll" format={usd} />
        <AnimatedNumber id="steps" value={value} treatment="steps" locale="en-US" format={{ minimumFractionDigits: 2 }} />
      </div>
      <div style={row}>
        <AnimatedNumber value={-1250.5} treatment="roll" locale="de-DE" format={{ minimumFractionDigits: 2 }} />
        <AnimatedNumber value={12345.5} locale="ar-EG" format={{ minimumFractionDigits: 2 }} />
        <AnimatedNumber value={1234567} locale="hi-IN" format={{ useGrouping: true }} />
        <AnimatedNumber value={Number.NaN} fallback="—" />
      </div>
      <div data-flow="off" style={row}>
        <AnimatedNumber id="quiet" value={value} treatment="roll" locale="en-US" format={{ minimumFractionDigits: 2 }} />
      </div>
    </>
  );
}
