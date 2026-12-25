import { Separator } from "@/registry/cojeev/ui/separator";

export default () => (
  <>
    <Separator />
    <div style={{ display: "flex", height: "40px" }}>
      Left
      <Separator orientation="vertical" />
      Right
    </div>
    <Separator decorative />
  </>
);
