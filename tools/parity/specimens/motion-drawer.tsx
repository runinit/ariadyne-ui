import * as React from "react";
import { Button } from "@/registry/cojeev/ui/button";
import { DirectionProvider } from "@/registry/cojeev/ui/direction";
import { Icon } from "@/registry/cojeev/ui/icon";
import { MotionDrawer } from "@/registry/cojeev/ui/motion-drawer";

const CHAPTERS: Array<[string, string]> = [
  ["Overview", "A quiet starting point for the things you collect, connect and make."],
  ["Shapes", "A small family of shapes gives familiar tools a little character."],
  ["Motion", "Movement shows what changed and helps your attention follow along."],
];

export default function Specimen() {
  const [defaultOpen, setDefaultOpen] = React.useState(false);
  const [selectedChapter, setSelectedChapter] = React.useState(0);
  const [floatingOpen, setFloatingOpen] = React.useState(false);
  const [pinned, setPinned] = React.useState(false);
  const [notifications, setNotifications] = React.useState(false);
  const [stackOpen, setStackOpen] = React.useState(false);
  const [stackTab, setStackTab] = React.useState("0");
  const [stackLegacyOpen, setStackLegacyOpen] = React.useState(false);
  const [bottomOpen, setBottomOpen] = React.useState(false);
  const [layout, setLayout] = React.useState("Notebook");
  const [rtlOpen, setRtlOpen] = React.useState(false);
  const [plainOpen, setPlainOpen] = React.useState(false);
  const [outerOpen, setOuterOpen] = React.useState(false);
  const [innerOpen, setInnerOpen] = React.useState(false);

  const row = { display: "flex", flexWrap: "wrap", gap: 12, alignItems: "center" } as const;
  const plainTrigger = {
    padding: "8px 14px",
    border: "1px solid var(--v-border)",
    borderRadius: "var(--r-md)",
    background: "var(--v-surface)",
    color: "var(--v-text)",
    cursor: "pointer",
  } as const;
  const surface = {
    display: "grid",
    alignContent: "start",
    gap: 8,
    width: "100%",
    minWidth: 0,
    padding: "16px 20px",
    border: "1px solid var(--v-border)",
    borderRadius: "var(--r-card-sm)",
    background: "var(--v-paper)",
  } as const;

  const stackLabel = stackTab === "1" ? "Shapes" : stackTab === "2" ? "Archive" : "Overview";
  const receipt = `Chapter: ${CHAPTERS[selectedChapter][0]} · Note ${pinned ? "pinned" : "unpinned"} · Layout: ${layout} · Stack: ${stackLabel}`;

  const panels = [
    {
      value: "0",
      label: "Overview",
      children: (
        <div style={{ display: "grid", gap: 12 }}>
          <p style={{ margin: 0, lineHeight: 1.5, color: "var(--v-text-2)" }}>
            A quiet starting point for the things you collect, connect and make.
          </p>
          <Button
            variant="secondary"
            size="sm"
            onClick={() => {
              setSelectedChapter(0);
              setStackOpen(false);
            }}
          >
            Open overview
          </Button>
        </div>
      ),
    },
    {
      value: "1",
      label: "Shapes",
      icon: <Icon name="book-open" size="sm" aria-hidden="true" />,
      children: (
        <div style={{ display: "grid", gap: 12 }}>
          <p style={{ margin: 0, lineHeight: 1.5, color: "var(--v-text-2)" }}>
            A small family of shapes gives familiar tools a little character.
          </p>
          <Button
            variant="secondary"
            size="sm"
            onClick={() => {
              setSelectedChapter(1);
              setStackOpen(false);
            }}
          >
            Open shapes
          </Button>
        </div>
      ),
    },
    {
      value: "2",
      label: "Archive",
      disabled: true,
      children: <p style={{ margin: 0 }}>Archived panel remains mounted.</p>,
    },
  ];

  return (
    <div style={{ display: "grid", gap: 16, width: "100%", minWidth: 0 }}>
      <div style={row}>
        <MotionDrawer
          id="drawer-default"
          open={defaultOpen}
          onOpenChange={setDefaultOpen}
          variant="default"
          title="Chapters"
          triggerLabel="Explore chapters"
          width={300}
        >
          <nav aria-label="Example chapters" style={{ display: "grid", gap: 8, paddingBlock: 8 }}>
            {CHAPTERS.map(([name], index) => (
              <a
                key={name}
                href={`#chapter-${index}`}
                aria-current={selectedChapter === index ? "page" : undefined}
                style={{ fontWeight: selectedChapter === index ? 600 : 400 }}
                onClick={(event) => {
                  event.preventDefault();
                  setSelectedChapter(index);
                  setDefaultOpen(false);
                }}
              >
                {name}
              </a>
            ))}
          </nav>
        </MotionDrawer>

        <MotionDrawer
          id="drawer-floating"
          open={floatingOpen}
          onOpenChange={setFloatingOpen}
          variant="floating"
          width={360}
          title="A small thought"
          description="Keep this note close. Changes appear in the summary."
          triggerLabel="Open quick actions"
          buttonOpeningVariants="stay"
        >
          <div style={{ display: "grid", gap: 10 }}>
            <Button
              variant="ghost"
              shape="card"
              aria-pressed={pinned}
              onClick={() => setPinned((value) => !value)}
            >
              <Icon name="bookmark" size="sm" aria-hidden="true" />
              {pinned ? "Unpin note" : "Pin note"}
            </Button>
            <Button
              variant="ghost"
              shape="card"
              aria-pressed={notifications}
              onClick={() => setNotifications((value) => !value)}
            >
              <Icon name="bell" size="sm" aria-hidden="true" />
              {notifications ? "Notifications on" : "Notifications off"}
            </Button>
            <Button variant="secondary" onClick={() => setFloatingOpen(false)}>
              Done
            </Button>
          </div>
        </MotionDrawer>

        <MotionDrawer
          id="drawer-stack"
          open={stackOpen}
          onOpenChange={setStackOpen}
          variant="stack"
          width={540}
          title="The field guide"
          description="Each chapter has its own card. Choose one to bring it forward."
          triggerLabel="Choose a chapter"
          buttonOpeningVariants="push"
          value={stackTab}
          onValueChange={setStackTab}
          panels={panels}
        />

        <MotionDrawer
          id="drawer-stack-legacy"
          open={stackLegacyOpen}
          onOpenChange={setStackLegacyOpen}
          variant="stack"
          width={480}
          title="Layered sheets"
          description="Classic decorative stack backplates."
          triggerLabel="Open sheets"
          buttonOpeningVariants="stay"
        >
          <p style={{ margin: 0, lineHeight: 1.5, color: "var(--v-text-2)" }}>
            Two decorative sheets rest behind this surface.
          </p>
        </MotionDrawer>

        <MotionDrawer
          id="drawer-bottom"
          open={bottomOpen}
          onOpenChange={setBottomOpen}
          variant="bottom"
          width={640}
          title="Make room for your ideas"
          description="Choose how these notes sit together."
          triggerLabel="Change layout"
          buttonOpeningVariants="stay"
        >
          <div
            role="group"
            aria-label="Note layout"
            style={{ display: "grid", gridTemplateColumns: "repeat(3,minmax(0,1fr))", gap: 10 }}
          >
            {["Notebook", "Cards", "Focus"].map((choice) => (
              <Button
                key={choice}
                shape="card"
                variant={layout === choice ? "secondary" : "ghost"}
                aria-pressed={layout === choice}
                onClick={() => {
                  setLayout(choice);
                  setBottomOpen(false);
                }}
              >
                {choice}
              </Button>
            ))}
          </div>
        </MotionDrawer>

        <DirectionProvider dir="rtl">
          <MotionDrawer
            id="drawer-rtl"
            open={rtlOpen}
            onOpenChange={setRtlOpen}
            side="start"
            title="القائمة"
            description="تفتح من الحافة اليمنى في اتجاه اليمين إلى اليسار."
            triggerLabel="RTL start"
          >
            <p style={{ margin: 0, lineHeight: 1.6 }}>محتوى اللوحة.</p>
          </MotionDrawer>
        </DirectionProvider>

        <MotionDrawer
          id="drawer-plain"
          open={plainOpen}
          onOpenChange={setPlainOpen}
          variant="default"
          title="Chapters"
          description="Opened from a plain trigger to isolate drawer spring motion."
          width={300}
          trigger={<button style={plainTrigger}>Plain trigger</button>}
        >
          <p style={{ margin: 0, lineHeight: 1.5, color: "var(--v-text-2)" }}>
            Plain trigger drawer body.
          </p>
        </MotionDrawer>

        <MotionDrawer
          id="drawer-nested"
          open={outerOpen}
          onOpenChange={setOuterOpen}
          title="Outer drawer"
          description="Press Escape inside the inner drawer to close only one layer."
          triggerLabel="Nested drawers"
          buttonOpeningVariants="stay"
        >
          <div style={{ display: "grid", gap: 12 }}>
            <p style={{ margin: 0, color: "var(--v-text-2)", lineHeight: 1.5 }}>
              Open the second drawer from inside this panel.
            </p>
            <MotionDrawer
              id="drawer-nested-inner"
              open={innerOpen}
              onOpenChange={setInnerOpen}
              variant="floating"
              side="end"
              title="Inner drawer"
              description="Only this layer should close on Escape."
              triggerLabel="Open inner"
              buttonOpeningVariants="stay"
            >
              <Button variant="secondary" onClick={() => setInnerOpen(false)}>
                Close inner
              </Button>
            </MotionDrawer>
          </div>
        </MotionDrawer>
      </div>

      <section aria-label="Drawer status" style={surface}>
        <span style={{ fontSize: "var(--fs-meta)", color: "var(--v-text-3)", letterSpacing: "0.06em" }}>
          MOTION DRAWER
        </span>
        <p role="status" style={{ margin: 0, lineHeight: 1.5, color: "var(--v-text-2)" }}>
          {receipt}
        </p>
      </section>
    </div>
  );
}
