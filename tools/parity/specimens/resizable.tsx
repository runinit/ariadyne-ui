import {
  ResizableHandle,
  ResizablePanel,
  ResizablePanelGroup,
} from "@/registry/cojeev/ui/resizable";
import { Body, Title } from "@/registry/cojeev/ui/typography";

export default function Specimen() {
  return (
    <div style={{ display: "grid", gap: 16, width: "100%", minWidth: 0 }}>
      <ResizablePanelGroup id="h-group" style={{ height: 170, minWidth: 0 }}>
        <ResizablePanel
          id="h-left"
          defaultSize="35%"
          minSize="20%"
          aria-label="Notes panel"
        >
          <div style={{ padding: 16 }}>
            <Title>Notes</Title>
            <Body>Morning pages</Body>
            <Body>Reading list</Body>
          </div>
        </ResizablePanel>
        <ResizableHandle
          id="h-handle"
          withHandle
          aria-label="Resize notebook panels"
        />
        <ResizablePanel
          id="h-right"
          defaultSize="65%"
          minSize="25%"
          aria-label="Editor panel"
        >
          <div style={{ padding: 16 }}>
            <Title>Room to think</Title>
            <Body>Drag the handle or use arrow keys to adjust your space.</Body>
          </div>
        </ResizablePanel>
      </ResizablePanelGroup>
      <ResizablePanelGroup
        id="v-group"
        orientation="vertical"
        style={{ height: 160, minWidth: 0 }}
      >
        <ResizablePanel
          id="v-top"
          defaultSize="45%"
          minSize="25%"
          aria-label="Outline panel"
        >
          <div style={{ padding: "12px 16px" }}>
            <Title>Outline</Title>
            <Body>Chapter one</Body>
          </div>
        </ResizablePanel>
        <ResizableHandle
          id="v-handle"
          withHandle
          aria-label="Resize vertical panels"
        />
        <ResizablePanel
          id="v-bottom"
          defaultSize="55%"
          minSize="25%"
          aria-label="Preview panel"
        >
          <div style={{ padding: "12px 16px" }}>
            <Title>Preview</Title>
            <Body>Stacked layout with row-resize handle.</Body>
          </div>
        </ResizablePanel>
      </ResizablePanelGroup>
      <ResizablePanelGroup
        id="three-group"
        style={{ height: 110, minWidth: 0 }}
      >
        <ResizablePanel
          id="t-left"
          defaultSize="25%"
          minSize="15%"
          aria-label="Left pane"
        >
          <div style={{ padding: 12 }}>
            <Body>Nav</Body>
          </div>
        </ResizablePanel>
        <ResizableHandle
          id="t-h1"
          withHandle={false}
          aria-label="Resize left pane"
        />
        <ResizablePanel
          id="t-mid"
          defaultSize="50%"
          minSize="20%"
          aria-label="Center pane"
        >
          <div style={{ padding: 12 }}>
            <Body>Main</Body>
          </div>
        </ResizablePanel>
        <ResizableHandle
          id="t-h2"
          disabled
          withHandle
          aria-label="Locked right pane"
        />
        <ResizablePanel
          id="t-right"
          defaultSize="25%"
          minSize="15%"
          aria-label="Right pane"
        >
          <div style={{ padding: 12 }}>
            <Body>Info</Body>
          </div>
        </ResizablePanel>
      </ResizablePanelGroup>
    </div>
  );
}
