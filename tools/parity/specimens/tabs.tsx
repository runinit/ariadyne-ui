import * as React from "react";
import { Icon } from "@/registry/cojeev/ui/icon";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/registry/cojeev/ui/tabs";

export default function Specimen() {
  const wrap = { display: "grid", gap: 16, minWidth: 0 } as const;
  const panel = { fontSize: 14, color: "var(--v-text-2)" } as const;
  const sheet = { padding: "12px 16px", fontSize: 14, color: "var(--v-text-2)" } as const;
  const railPanel = {
    padding: "12px 16px",
    border: "1px solid var(--v-border)",
    borderRadius: "var(--r-card)",
    background: "var(--v-paper)",
    fontSize: 14,
    color: "var(--v-text-2)",
  } as const;

  return (
    <div style={wrap}>
      <Tabs id="tabs-default" defaultValue="overview">
        <TabsList aria-label="Default views">
          <TabsTrigger value="overview">Overview</TabsTrigger>
          <TabsTrigger value="activity">Activity</TabsTrigger>
          <TabsTrigger value="settings">Settings</TabsTrigger>
        </TabsList>
        <TabsContent value="overview"><div style={panel}>Default overview panel.</div></TabsContent>
        <TabsContent value="activity"><div style={panel}>Default activity panel.</div></TabsContent>
        <TabsContent value="settings"><div style={panel}>Default settings panel.</div></TabsContent>
      </Tabs>

      <Tabs id="tabs-pills" defaultValue="files" variant="pills">
        <TabsList aria-label="Pills views">
          <TabsTrigger value="files">
            <Icon name="folder" aria-hidden="true" />
            <span>Files</span>
          </TabsTrigger>
          <TabsTrigger value="activity">
            <span>Activity</span>
          </TabsTrigger>
          <TabsTrigger value="locked" disabled>
            <span>Locked</span>
          </TabsTrigger>
        </TabsList>
        <TabsContent value="files"><div style={panel}>Files are ready.</div></TabsContent>
        <TabsContent value="activity"><div style={panel}>Recent activity is ready.</div></TabsContent>
        <TabsContent value="locked"><div style={panel}>Unavailable content.</div></TabsContent>
      </Tabs>

      <Tabs id="tabs-underline" defaultValue="summary" variant="underline">
        <TabsList aria-label="Underline views">
          <TabsTrigger value="summary">Summary</TabsTrigger>
          <TabsTrigger value="details">Details</TabsTrigger>
          <TabsTrigger value="history">History</TabsTrigger>
        </TabsList>
        <TabsContent value="summary"><div style={panel}>Summary notes.</div></TabsContent>
        <TabsContent value="details"><div style={panel}>Detailed notes.</div></TabsContent>
        <TabsContent value="history"><div style={panel}>History notes.</div></TabsContent>
      </Tabs>

      <Tabs id="tabs-lenses" defaultValue="day" variant="lenses">
        <TabsList aria-label="Lenses views">
          <TabsTrigger value="day">Day</TabsTrigger>
          <TabsTrigger value="week">Week</TabsTrigger>
        </TabsList>
        <TabsContent value="day"><div style={panel}>Today schedule.</div></TabsContent>
        <TabsContent value="week"><div style={panel}>Week schedule.</div></TabsContent>
      </Tabs>

      <Tabs id="tabs-notebook" defaultValue="notes" variant="notebook">
        <TabsList aria-label="Notebook sections">
          <TabsTrigger value="notes">
            <Icon name="notebook" size="sm" aria-hidden="true" />
            <span>Notes</span>
            <span className="v-tabs__count" aria-hidden="true">12</span>
          </TabsTrigger>
          <TabsTrigger value="ideas">
            <Icon name="sparkles" size="sm" aria-hidden="true" />
            <span>Ideas</span>
            <span className="v-tabs__count" aria-hidden="true">08</span>
          </TabsTrigger>
        </TabsList>
        <TabsContent value="notes"><div style={sheet}>Notebook notes sheet.</div></TabsContent>
        <TabsContent value="ideas"><div style={sheet}>Notebook ideas sheet.</div></TabsContent>
      </Tabs>

      <Tabs id="tabs-rail" defaultValue="notes" variant="rail" orientation="vertical">
        <TabsList aria-label="Rail sections">
          <TabsTrigger value="notes">
            <Icon name="notebook" size="sm" aria-hidden="true" />
            <span>Notes</span>
            <span className="v-tabs__count" aria-hidden="true">12</span>
          </TabsTrigger>
          <TabsTrigger value="ideas">
            <Icon name="sparkles" size="sm" aria-hidden="true" />
            <span>Ideas</span>
            <span className="v-tabs__count" aria-hidden="true">08</span>
          </TabsTrigger>
        </TabsList>
        <TabsContent value="notes"><div style={railPanel}>Rail notes panel.</div></TabsContent>
        <TabsContent value="ideas"><div style={railPanel}>Rail ideas panel.</div></TabsContent>
      </Tabs>
    </div>
  );
}
