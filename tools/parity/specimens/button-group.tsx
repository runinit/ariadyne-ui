import * as React from "react";
import {
  ButtonGroup,
  ButtonGroupItem,
  ButtonGroupUtility,
  ButtonGroupUtilityItem,
} from "@/registry/cojeev/ui/button-group";
import { Icon } from "@/registry/cojeev/ui/icon";

export default function Specimen() {
  const [range, setRange] = React.useState("week");
  const label =
    range === "day"
      ? "Day view"
      : range === "month"
        ? "Month view"
        : "Week view";
  const row: React.CSSProperties = {
    display: "flex",
    flexWrap: "wrap",
    gap: 12,
    alignItems: "center",
  };
  const caption: React.CSSProperties = {
    margin: 0,
    fontSize: 12,
    fontWeight: 600,
    color: "var(--v-text-2)",
  };
  const groupBox: React.CSSProperties = {
    display: "grid",
    gap: 6,
    justifyItems: "start",
  };

  return (
    <div style={{ display: "grid", gap: 16, width: "100%", minWidth: 0 }}>
      <div style={groupBox}>
        <p style={caption}>Default group</p>
        <ButtonGroup
          id="range-group"
          value={range}
          onValueChange={setRange}
          aria-label="Schedule range"
        >
          <ButtonGroupItem id="range-day" value="day">
            <Icon name="sun" feedback={false} aria-hidden="true" />
            Day
          </ButtonGroupItem>
          <ButtonGroupItem id="range-week" value="week">
            <Icon name="calendar" feedback={false} aria-hidden="true" />
            Week
          </ButtonGroupItem>
          <ButtonGroupItem id="range-month" value="month">
            <Icon name="clock" feedback={false} aria-hidden="true" />
            Month
          </ButtonGroupItem>
          <ButtonGroupItem id="range-year" value="year" disabled>
            Year
          </ButtonGroupItem>
        </ButtonGroup>
        <p
          id="range-receipt"
          role="status"
          aria-live="polite"
          style={{ margin: 0, fontSize: 13, color: "var(--v-text-2)" }}
        >
          {label}
        </p>
      </div>
      <div style={groupBox}>
        <p style={caption}>Pink accent (uncontrolled)</p>
        <ButtonGroup
          id="pink-group"
          className="-pink"
          defaultValue="list"
          aria-label="Layout view"
        >
          <ButtonGroupItem id="view-list" value="list">
            <Icon name="list" feedback={false} aria-hidden="true" />
            List
          </ButtonGroupItem>
          <ButtonGroupItem id="view-calendar" value="calendar">
            <Icon name="calendar" feedback={false} aria-hidden="true" />
            Calendar
          </ButtonGroupItem>
        </ButtonGroup>
      </div>
      <div style={row}>
        <div style={groupBox}>
          <p style={caption}>Utility</p>
          <ButtonGroupUtility id="utility-default" aria-label="Quick actions">
            <ButtonGroupUtilityItem id="util-search" aria-label="Search">
              <Icon name="search" feedback={false} aria-hidden="true" />
            </ButtonGroupUtilityItem>
            <ButtonGroupUtilityItem id="util-plus" aria-label="Add">
              <Icon name="plus" feedback={false} aria-hidden="true" />
            </ButtonGroupUtilityItem>
            <ButtonGroupUtilityItem id="util-share" aria-label="Share">
              <Icon name="share" feedback={false} aria-hidden="true" />
            </ButtonGroupUtilityItem>
            <ButtonGroupUtilityItem
              id="util-settings"
              className="-ink"
              aria-label="Settings"
            >
              <Icon name="settings" feedback={false} aria-hidden="true" />
            </ButtonGroupUtilityItem>
          </ButtonGroupUtility>
        </div>
        <div style={groupBox}>
          <p style={caption}>Utility (shapes)</p>
          <ButtonGroupUtility
            id="utility-shapes"
            shapes
            aria-label="Shaped actions"
          >
            <ButtonGroupUtilityItem id="shape-search" aria-label="Search">
              <Icon name="search" feedback={false} aria-hidden="true" />
            </ButtonGroupUtilityItem>
            <ButtonGroupUtilityItem
              id="shape-bell"
              aria-label="Notifications"
            >
              <Icon name="bell" feedback={false} aria-hidden="true" />
            </ButtonGroupUtilityItem>
            <ButtonGroupUtilityItem id="shape-star" aria-label="Favorite">
              <Icon name="star" feedback={false} aria-hidden="true" />
            </ButtonGroupUtilityItem>
          </ButtonGroupUtility>
        </div>
      </div>
    </div>
  );
}
