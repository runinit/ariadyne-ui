import {
  Card,
  CardAction,
  CardContent,
  CardCover,
  CardDescription,
  CardFooter,
  CardHeader,
  CardTitle,
  CardWatermark,
} from "@/registry/cojeev/ui/card";

export default function Specimen() {
  const swatch = { padding: "10px 12px" } as const;
  return (
    <div style={{ display: "grid", gap: 12, width: "100%", minWidth: 0 }}>
      <Card
        id="depth-card"
        variant="lift"
        size="sm"
        lift
        style={{ width: "100%", maxWidth: 420 }}
      >
        <CardWatermark className="-cross" />
        <CardHeader style={{ marginBottom: 8 }}>
          <CardTitle>Depth card</CardTitle>
          <CardAction id="depth-action">Open</CardAction>
        </CardHeader>
        <CardContent>
          <CardDescription>Moves gently toward the pointer.</CardDescription>
        </CardContent>
        <CardFooter style={{ marginTop: 10 }}>
          <span className="v-meta">12 notes</span>
          <span className="v-meta">Updated today</span>
        </CardFooter>
      </Card>
      <div style={{ display: "grid", gridTemplateColumns: "repeat(auto-fit,minmax(92px,1fr))", gap: 8, width: "100%", minWidth: 0 }}>
        <Card size="sm" style={swatch}><CardTitle>Default</CardTitle></Card>
        <Card variant="pink" size="sm" style={swatch}><CardTitle>Pink</CardTitle></Card>
        <Card variant="yellow" size="sm" style={swatch}><CardTitle>Yellow</CardTitle></Card>
        <Card variant="olive" size="sm" style={swatch}><CardTitle>Olive</CardTitle></Card>
        <Card variant="blue" size="sm" style={swatch}><CardTitle>Blue</CardTitle></Card>
        <Card variant="ink" size="sm" style={swatch}><CardTitle>Ink</CardTitle></Card>
        <Card variant="cream" size="sm" style={swatch}><CardTitle>Cream</CardTitle></Card>
        <Card variant="featured" size="sm" style={swatch}><CardTitle>Featured</CardTitle></Card>
        <Card variant="panel" size="sm" style={swatch}><CardTitle>Panel</CardTitle></Card>
      </div>
      <div style={{ display: "grid", gridTemplateColumns: "repeat(auto-fit,minmax(240px,1fr))", gap: 10, width: "100%", minWidth: 0, alignItems: "start" }}>
        <Card appearance="editorial" size="sm">
          <CardCover style={{ minHeight: 64 }}>
            <span className="v-card__cover-orbit" />
            <span className="v-card__cover-label">01</span>
          </CardCover>
          <CardContent>
            <span className="v-card__eyebrow">Editorial</span>
            <CardTitle>Quiet notes</CardTitle>
            <CardDescription>Clear framing for reading.</CardDescription>
          </CardContent>
        </Card>
        <Card appearance="project" size="sm">
          <div className="v-card__project-head">
            <CardTitle>Field study</CardTitle>
            <span className="v-card__project-number">3</span>
          </div>
          <CardDescription>Grouped progress and next step.</CardDescription>
        </Card>
        <Card appearance="collection" size="sm">
          <CardCover style={{ minHeight: 64 }}>
            <span className="v-card__stack-page" style={{ width: 110, height: 44, padding: 8 }}>Archive</span>
          </CardCover>
          <CardTitle>Reading list</CardTitle>
          <CardDescription>A browsable stack of references.</CardDescription>
        </Card>
      </div>
    </div>
  );
}
