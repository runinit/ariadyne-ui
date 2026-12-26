import * as React from "react";
import { CodeBlock, CopyButton } from "@/registry/cojeev/ui/code-block";

export default function Specimen() {
  const example = 'const label: string = "Save note";\nreturn <Button onClick={onSave}>{label}</Button>;';
  const settings = '{"wrap": true, "limit": 24}';
  return (
    <div style={{ display: "grid", gap: 12, width: "100%", minWidth: 0, gridTemplateColumns: "minmax(0,1fr)" }}>
      <CodeBlock id="source" title="save.tsx" language="tsx" code={example} pattern="dots" />
      <CodeBlock variant="terminal" language="sh" code={'echo "$HOME" && git status'} wrap copyLabel="Copy command" />
      <CodeBlock embedded language="json" code={settings} wrap />
      <div style={{ display: "flex", gap: 8, flexWrap: "wrap" }}>
        <CopyButton id="copy" code="echo hi" />
        <CopyButton disabled code="" variant="outline" size="default">Disabled</CopyButton>
      </div>
    </div>
  );
}
