import * as React from "react";
import { Icon } from "@/registry/cojeev/ui/icon";
import {
  Sidebar,
  SidebarContent,
  SidebarFooter,
  SidebarGroupLabel,
  SidebarHeader,
  SidebarMenuBadge,
  SidebarMenuButton,
  SidebarMenuLabel,
  SidebarTrigger,
} from "@/registry/cojeev/ui/sidebar";

export default function Specimen() {
  const [active, setActive] = React.useState("notes");
  const row = { display: "flex", flexWrap: "wrap", alignItems: "flex-start", gap: 12, marginBottom: 12 } as const;
  const label = { margin: "0 0 4px", fontSize: "var(--fs-meta)", color: "var(--v-text-2)" } as const;
  return (
    <>
      <div style={row}>
        <div>
          <p style={label}>Default &amp; collapsed</p>
          <div style={{ display: "flex", flexWrap: "wrap", alignItems: "stretch", gap: 12 }}>
            <Sidebar id="sidebar-default">
              <SidebarHeader>
                <SidebarMenuLabel>Studio</SidebarMenuLabel>
                <SidebarTrigger id="sidebar-trigger" />
              </SidebarHeader>
              <SidebarContent>
                <SidebarGroupLabel>Workspace</SidebarGroupLabel>
                <SidebarMenuButton
                  id="nav-notes"
                  href="#notes"
                  label="Notes"
                  isActive={active === "notes"}
                  onClick={(e) => {
                    e.preventDefault();
                    setActive("notes");
                  }}
                >
                  <Icon name="file-text" />
                  <SidebarMenuLabel>Notes</SidebarMenuLabel>
                  <SidebarMenuBadge>3</SidebarMenuBadge>
                </SidebarMenuButton>
                <SidebarMenuButton
                  id="nav-inbox"
                  href="#inbox"
                  label="Inbox"
                  isActive={active === "inbox"}
                  onClick={(e) => {
                    e.preventDefault();
                    setActive("inbox");
                  }}
                >
                  <Icon name="inbox" />
                  <SidebarMenuLabel>Inbox</SidebarMenuLabel>
                </SidebarMenuButton>
                <SidebarMenuButton
                  href="#archive"
                  label="Archive"
                  isActive={active === "archive"}
                  onClick={(e) => {
                    e.preventDefault();
                    setActive("archive");
                  }}
                >
                  <Icon name="clock" />
                  <SidebarMenuLabel>Archive</SidebarMenuLabel>
                </SidebarMenuButton>
              </SidebarContent>
              <SidebarFooter>
                <SidebarGroupLabel>Synced</SidebarGroupLabel>
              </SidebarFooter>
            </Sidebar>
            <Sidebar id="sidebar-collapsed" defaultOpen={false}>
              <SidebarHeader>
                <SidebarTrigger />
              </SidebarHeader>
              <SidebarContent>
                <SidebarMenuButton href="#notes" label="Notes" isActive>
                  <Icon name="file-text" />
                  <SidebarMenuLabel>Notes</SidebarMenuLabel>
                  <SidebarMenuBadge>3</SidebarMenuBadge>
                </SidebarMenuButton>
                <SidebarMenuButton href="#inbox" label="Inbox">
                  <Icon name="inbox" />
                  <SidebarMenuLabel>Inbox</SidebarMenuLabel>
                </SidebarMenuButton>
              </SidebarContent>
            </Sidebar>
          </div>
        </div>
        <div>
          <p style={label}>Folio</p>
          <Sidebar appearance="folio">
            <SidebarHeader>
              <SidebarMenuLabel>Personal</SidebarMenuLabel>
              <SidebarTrigger />
            </SidebarHeader>
            <SidebarContent aria-label="Personal destinations">
              <SidebarGroupLabel>Library</SidebarGroupLabel>
              <SidebarMenuButton href="#folio-notes" label="Notes" isActive>
                <Icon name="file-text" />
                <SidebarMenuLabel>Notes</SidebarMenuLabel>
                <SidebarMenuBadge>4</SidebarMenuBadge>
              </SidebarMenuButton>
              <SidebarMenuButton href="#folio-ideas" label="Ideas">
                <Icon name="sparkles" />
                <SidebarMenuLabel>Ideas</SidebarMenuLabel>
              </SidebarMenuButton>
            </SidebarContent>
            <SidebarFooter>
              <p>Everything stays close.</p>
            </SidebarFooter>
          </Sidebar>
        </div>
        <div>
          <p style={label}>Index</p>
          <Sidebar appearance="index">
            <SidebarHeader>
              <SidebarMenuLabel>Index</SidebarMenuLabel>
              <SidebarTrigger />
            </SidebarHeader>
            <SidebarContent aria-label="Index destinations">
              <SidebarMenuButton href="#idx-notes" label="Notes" isActive>
                <Icon name="file-text" />
                <SidebarMenuLabel>Notes</SidebarMenuLabel>
                <SidebarMenuBadge>2</SidebarMenuBadge>
              </SidebarMenuButton>
              <SidebarMenuButton href="#idx-clock" label="History">
                <Icon name="clock" />
                <SidebarMenuLabel>History</SidebarMenuLabel>
              </SidebarMenuButton>
            </SidebarContent>
            <SidebarFooter>
              <p>Compact index.</p>
            </SidebarFooter>
          </Sidebar>
        </div>
      </div>
      <div>
        <p style={label}>Drawer</p>
        <Sidebar appearance="drawer">
          <SidebarHeader>
            <SidebarMenuLabel>Menu</SidebarMenuLabel>
            <SidebarTrigger />
          </SidebarHeader>
          <SidebarContent aria-label="Drawer destinations">
            <SidebarMenuButton href="#drawer-notes" label="Notes" isActive>
              <Icon name="file-text" />
              <SidebarMenuLabel>Notes</SidebarMenuLabel>
            </SidebarMenuButton>
            <SidebarMenuButton href="#drawer-settings" label="Settings">
              <Icon name="settings" />
              <SidebarMenuLabel>Settings</SidebarMenuLabel>
            </SidebarMenuButton>
          </SidebarContent>
        </Sidebar>
      </div>
    </>
  );
}
