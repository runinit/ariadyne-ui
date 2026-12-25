import * as React from "react";
import {
  AsyncContent,
  AsyncRow,
  Quiet,
  Skeleton,
  SkeletonGroup,
} from "@/registry/cojeev/ui/skeleton";

export default function Specimen() {
  const [loading, setLoading] = React.useState(true);
  return (
    <div style={{ display: "grid", gap: 16, padding: 16, maxWidth: 640 }}>
      <div style={{ display: "flex", flexWrap: "wrap", gap: 12, alignItems: "center" }}>
        <Skeleton style={{ width: 56, height: 24 }} />
        <Skeleton variant="pill" style={{ width: 56, height: 24 }} />
        <Skeleton variant="card" style={{ width: 56, height: 36 }} />
        <Skeleton variant="disk" style={{ width: 32, height: 32 }} />
        <Skeleton variant="line" style={{ width: 80 }} />
        <Skeleton variant="skel-group" style={{ width: 56, height: 24 }} />
      </div>
      <div style={{ display: "grid", gridTemplateColumns: "repeat(auto-fit,minmax(76px,1fr))", gap: 10 }}>
        <Skeleton id="fx-shimmer" effect="shimmer" style={{ height: 32 }} />
        <Skeleton id="fx-pulse" effect="pulse" style={{ height: 32 }} />
        <Skeleton id="fx-ink" effect="ink" style={{ height: 32 }} />
        <Skeleton id="fx-paused" effect="shimmer" paused style={{ height: 32 }} />
      </div>
      <SkeletonGroup className="v-card">
        <Skeleton variant="line" />
        <Skeleton variant="line" />
        <Skeleton variant="line" />
      </SkeletonGroup>
      <AsyncContent>
        <AsyncRow>
          <Skeleton variant="disk" paused style={{ width: 20, height: 20, flexShrink: 0 }} />
          <Quiet>Syncing notes...</Quiet>
        </AsyncRow>
      </AsyncContent>
      <button
        id="toggle"
        type="button"
        style={{
          justifySelf: "start",
          padding: "6px 12px",
          minHeight: 44,
          border: "1px solid var(--v-border)",
          borderRadius: "var(--r-pill)",
          background: "var(--v-paper)",
          color: "var(--v-text)",
          font: "inherit",
          fontSize: "var(--fs-small)",
          cursor: "pointer",
        }}
        onClick={() => setLoading((v) => !v)}
      >
        {loading ? "Show content" : "Show placeholder"}
      </button>
      <AsyncContent id="controlled-async" loading={loading}>
        <input
          id="kept-input"
          aria-label="Draft note"
          defaultValue="Keep this edit"
          style={{
            width: "100%",
            minWidth: 0,
            padding: "8px 12px",
            border: "1px solid var(--v-border)",
            borderRadius: "var(--r-sm)",
            background: "var(--v-paper)",
            color: "var(--v-text)",
            font: "inherit",
            fontSize: "var(--fs-small)",
          }}
        />
      </AsyncContent>
    </div>
  );
}
