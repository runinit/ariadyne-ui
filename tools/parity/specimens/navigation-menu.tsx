import * as React from "react";
import { Icon } from "@/registry/cojeev/ui/icon";
import {
  NavigationMenu,
  NavigationMenuContent,
  NavigationMenuCount,
  NavigationMenuGroup,
  NavigationMenuIndicator,
  NavigationMenuItem,
  NavigationMenuLabel,
  NavigationMenuLink,
  NavigationMenuList,
  NavigationMenuTrigger,
  NavigationMenuViewport,
} from "@/registry/cojeev/ui/navigation-menu";

export default function Specimen() {
  const [selected, setSelected] = React.useState("Notes");

  return (
    <div style={{ display: "grid", gap: 16, minWidth: 0 }}>
      <NavigationMenu
        id="nav-shelf"
        appearance="shelf"
        orientation="horizontal"
        aria-label="Notebook navigation"
      >
        <NavigationMenuList>
          <NavigationMenuItem value="collections">
            <NavigationMenuTrigger id="trig-collections" adornment={false}>
              Collections
            </NavigationMenuTrigger>
            <NavigationMenuContent>
              <div className="v-nav__shelf-content">
                <div className="v-nav__feature">
                  <Icon name="notebook" aria-hidden="true" />
                  <div>
                    <strong>Keep a thought close</strong>
                    <p>Small observations, worth keeping.</p>
                  </div>
                </div>
                <div>
                  <NavigationMenuLink
                    id="link-notes"
                    href="#nav-status"
                    adornment={false}
                    active={selected === "Notes"}
                    onClick={() => setSelected("Notes")}
                  >
                    <span className="v-nav__destination">
                      <span>Notes</span>
                      <small>Daily observations</small>
                    </span>
                  </NavigationMenuLink>
                  <NavigationMenuLink
                    id="link-ideas"
                    href="#nav-status"
                    adornment={false}
                    active={selected === "Ideas"}
                    onClick={() => setSelected("Ideas")}
                  >
                    <span className="v-nav__destination">
                      <span>Ideas</span>
                      <small>Still taking shape</small>
                    </span>
                  </NavigationMenuLink>
                </div>
              </div>
            </NavigationMenuContent>
          </NavigationMenuItem>
          <NavigationMenuItem value="resources">
            <NavigationMenuTrigger id="trig-resources" adornment={false}>
              Resources
            </NavigationMenuTrigger>
            <NavigationMenuContent>
              <div className="v-nav__compact-content">
                <p>Useful starting points</p>
                <NavigationMenuLink
                  id="link-guides"
                  href="#nav-status"
                  adornment={false}
                  active={selected === "Guides"}
                  onClick={() => setSelected("Guides")}
                >
                  Guides
                </NavigationMenuLink>
                <NavigationMenuLink
                  id="link-templates"
                  href="#nav-status"
                  adornment={false}
                  active={selected === "Templates"}
                  onClick={() => setSelected("Templates")}
                >
                  Templates
                </NavigationMenuLink>
              </div>
            </NavigationMenuContent>
          </NavigationMenuItem>
        </NavigationMenuList>
        <NavigationMenuViewport />
        <NavigationMenuIndicator />
      </NavigationMenu>

      <NavigationMenu
        id="nav-dir"
        appearance="directory"
        orientation="vertical"
        aria-label="Directory navigation"
      >
        <NavigationMenuList>
          <NavigationMenuItem value="workspace">
            <NavigationMenuGroup>Workspace</NavigationMenuGroup>
            <NavigationMenuLink
              id="dir-notes"
              href="#nav-status"
              adornment={false}
              active={selected === "Notes"}
              onClick={() => setSelected("Notes")}
            >
              <NavigationMenuLabel>Notes</NavigationMenuLabel>
              <NavigationMenuCount>12</NavigationMenuCount>
            </NavigationMenuLink>
            <NavigationMenuLink
              id="dir-ideas"
              href="#nav-status"
              adornmentId="Ideas"
              active={selected === "Ideas"}
              onClick={() => setSelected("Ideas")}
            >
              <NavigationMenuLabel>Ideas</NavigationMenuLabel>
              <NavigationMenuCount>8</NavigationMenuCount>
            </NavigationMenuLink>
          </NavigationMenuItem>
        </NavigationMenuList>
      </NavigationMenu>

      <NavigationMenu
        id="nav-compact"
        appearance="compact"
        orientation="horizontal"
        aria-label="Compact navigation"
      >
        <NavigationMenuList>
          <NavigationMenuItem value="menu">
            <NavigationMenuTrigger id="trig-compact" adornment={false}>
              Menu
            </NavigationMenuTrigger>
            <NavigationMenuContent>
              <div className="v-nav__compact-content">
                <p>Quick jump</p>
                <NavigationMenuLink
                  id="compact-notes"
                  href="#nav-status"
                  adornment={false}
                  active={selected === "Notes"}
                  onClick={() => setSelected("Notes")}
                >
                  Notes
                </NavigationMenuLink>
              </div>
            </NavigationMenuContent>
          </NavigationMenuItem>
          <NavigationMenuItem value="locked">
            <NavigationMenuTrigger
              id="trig-disabled"
              disabled
              chevron={false}
              adornment={false}
            >
              Locked
            </NavigationMenuTrigger>
          </NavigationMenuItem>
        </NavigationMenuList>
        <NavigationMenuViewport />
      </NavigationMenu>

      <div id="nav-status" className="v-navigation-example__result" role="status">
        <strong>Collection: {selected}</strong>
      </div>
    </div>
  );
}
