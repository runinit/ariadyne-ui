import * as React from "react";
import { Label } from "@/registry/cojeev/ui/label";
import { Slider, SliderOutput, SliderRow, SliderWrapper } from "@/registry/cojeev/ui/slider";

export default function Specimen() {
  const [organic, setOrganic] = React.useState([45]);
  const [line, setLine] = React.useState([60]);
  const [segmented, setSegmented] = React.useState([50]);
  const [rubber, setRubber] = React.useState([30]);
  const [range, setRange] = React.useState([20, 70]);
  const [rtl, setRtl] = React.useState([35]);
  const [vertical, setVertical] = React.useState([68]);

  const stack = { display: "grid", gap: 14, width: "100%", maxWidth: 320, minWidth: 0 } as const;
  return (
    <>
      <div style={{ marginBottom: 12, display: "flex", gap: 8, flexWrap: "wrap" }}>
        <button
          id="bump"
          onClick={() => {
            setOrganic([80]);
            setRubber([90]);
            setRange([15, 85]);
          }}
        >
          Bump
        </button>
        <button
          id="reset"
          onClick={() => {
            setOrganic([45]);
            setRubber([30]);
            setRange([20, 70]);
          }}
        >
          Reset
        </button>
      </div>
      <div style={stack}>
        <SliderWrapper>
          <SliderRow>
            <Label>Organic</Label>
            <SliderOutput>{organic[0]}%</SliderOutput>
          </SliderRow>
          <Slider id="s-organic" value={organic} onValueChange={setOrganic} thumbLabel="Organic" />
        </SliderWrapper>
        <SliderWrapper>
          <SliderRow>
            <Label>Pink line</Label>
            <SliderOutput>{line[0]}%</SliderOutput>
          </SliderRow>
          <Slider
            id="s-line"
            variant="pink"
            appearance="line"
            value={line}
            onValueChange={setLine}
            thumbLabel="Pink line"
          />
        </SliderWrapper>
        <SliderWrapper>
          <SliderRow>
            <Label>Segmented</Label>
            <SliderOutput>{segmented[0]}%</SliderOutput>
          </SliderRow>
          <Slider
            id="s-segmented"
            appearance="segmented"
            step={25}
            value={segmented}
            onValueChange={setSegmented}
            thumbLabel="Segmented"
          />
        </SliderWrapper>
        <SliderWrapper>
          <SliderRow>
            <Label>Rubber</Label>
            <SliderOutput>{rubber[0]}%</SliderOutput>
          </SliderRow>
          <Slider
            id="s-rubber"
            appearance="rubber"
            value={rubber}
            onValueChange={setRubber}
            thumbLabel="Rubber"
          />
        </SliderWrapper>
        <SliderWrapper>
          <SliderRow>
            <Label>Range</Label>
            <SliderOutput>
              {range[0]}–{range[1]}
            </SliderOutput>
          </SliderRow>
          <Slider
            id="s-range"
            minStepsBetweenThumbs={5}
            value={range}
            onValueChange={setRange}
            thumbLabel={(i) => (i === 0 ? "Interval start" : "Interval end")}
          />
        </SliderWrapper>
        <SliderWrapper>
          <SliderRow>
            <Label>RTL</Label>
            <SliderOutput>{rtl[0]}%</SliderOutput>
          </SliderRow>
          <Slider id="s-rtl" dir="rtl" value={rtl} onValueChange={setRtl} thumbLabel="RTL" />
        </SliderWrapper>
        <SliderWrapper>
          <SliderRow>
            <Label>Disabled</Label>
            <SliderOutput>40%</SliderOutput>
          </SliderRow>
          <Slider id="s-disabled" defaultValue={[40]} disabled thumbLabel="Disabled" />
        </SliderWrapper>
        <div style={{ display: "flex", alignItems: "center", gap: 16 }}>
          <Slider
            id="s-vertical"
            orientation="vertical"
            value={vertical}
            onValueChange={setVertical}
            thumbLabel="Voice mix"
            style={{ "--h": "120px" } as React.CSSProperties}
          />
          <div style={{ display: "grid", gap: 4 }}>
            <Label>Voice mix</Label>
            <SliderOutput>{vertical[0]}%</SliderOutput>
          </div>
        </div>
      </div>
    </>
  );
}
