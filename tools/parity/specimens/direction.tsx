import * as React from "react";
import { useDirection } from "@radix-ui/react-direction";
import { Button } from "@/registry/cojeev/ui/button";
import {
  Card,
  CardContent,
  CardDescription,
  CardFooter,
  CardHeader,
  CardTitle,
} from "@/registry/cojeev/ui/card";
import { Direction, DirectionProvider } from "@/registry/cojeev/ui/direction";
import { Icon } from "@/registry/cojeev/ui/icon";

function DirectionBadge({ id }: { id: string }) {
  const dir = useDirection();
  return (
    <span id={id} className="v-meta" data-dir={dir}>
      {dir}
    </span>
  );
}

export default function Specimen() {
  const [rtl, setRtl] = React.useState(true);
  const current = rtl ? "rtl" : "ltr";

  return (
    <div style={{ display: "grid", gap: 16, width: "100%", minWidth: 0, maxWidth: 460 }}>
      <div style={{ display: "flex", flexWrap: "wrap", alignItems: "center", gap: 10 }}>
        <Button id="dir-toggle" variant="secondary" onClick={() => setRtl(!rtl)}>
          {rtl ? "Direction: right to left" : "Direction: left to right"}
        </Button>
        <span className="v-meta">
          Root: <DirectionBadge id="ctx-root" />
        </span>
      </div>
      <Direction id="dir-interactive" dir={current}>
        <Card size="sm">
          <CardHeader style={{ marginBottom: 6 }}>
            <CardTitle>{rtl ? "مساحة للأفكار" : "Room for ideas"}</CardTitle>
            <DirectionBadge id="ctx-interactive" />
          </CardHeader>
          <CardContent>
            <CardDescription>
              {rtl ? "كل خطوة صغيرة تصنع فرقاً." : "Every small step makes a difference."}
            </CardDescription>
          </CardContent>
          <CardFooter style={{ marginTop: 12 }}>
            <Button id="dir-action">
              <Icon name={rtl ? "arrow-left" : "arrow-right"} />
              {rtl ? "متابعة" : "Continue"}
            </Button>
          </CardFooter>
        </Card>
      </Direction>
      <Direction id="dir-default">
        <Card variant="cream" size="sm">
          <CardHeader style={{ marginBottom: 4 }}>
            <CardTitle>Default RTL</CardTitle>
            <DirectionBadge id="ctx-default" />
          </CardHeader>
          <CardContent>
            <CardDescription>
              Omitting dir applies right-to-left alignment and context.
            </CardDescription>
          </CardContent>
        </Card>
      </Direction>
      <DirectionProvider dir="rtl">
        <div style={{ display: "flex", flexWrap: "wrap", gap: 12, alignItems: "center" }}>
          <span className="v-meta">
            Provider: <DirectionBadge id="ctx-outer" />
          </span>
          <DirectionProvider dir="ltr">
            <span className="v-meta">
              Nested: <DirectionBadge id="ctx-nested" />
            </span>
          </DirectionProvider>
        </div>
      </DirectionProvider>
    </div>
  );
}
