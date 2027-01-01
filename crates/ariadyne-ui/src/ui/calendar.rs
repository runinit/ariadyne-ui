//! Month grid for choosing a single day, a continuous range, or multiple separate days.
//!
//! Exports [`Calendar`], [`CalendarCaption`], [`CalendarDayButton`], [`CalendarGrid`], and
//! [`CalendarWeekNumber`], along with [`CalendarDate`], [`CalendarMark`], [`CalendarMode`],
//! [`DateMatcher`], [`DateRange`], [`CalendarMonth`], [`CalendarWeek`], [`CalendarDay`], and
//! [`CalendarModifiers`].
//!
//! The Gregorian grid supports the calendar's native markup and motion. A
//! [`CalendarSelection`] replaces the separate mode, selected date, range and dates props.
//! Omit `selection` for local state, or pass a value or signal to control it.

use super::{Icon, IconButton, IconButtonSize, icons};
use crate::{
    Controlled,
    attributes::{merge, style},
    controlled::use_controlled_state,
    motion::{
        MorphCategory,
        choreography::{duration, ease},
        use_choreography, use_morph,
    },
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use std::{collections::BTreeMap, fmt};
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

#[cfg(target_arch = "wasm32")]
use crate::motion::{animation::Transition, browser::lane::LiveLane};

/// Organic contour silhouettes for selected days. The native button and focus target stay fixed.
const SELECTION_CONTOURS: [&str; 4] = [
    "43% 57% 48% 52% / 55% 44% 56% 45%",
    "55% 45% 58% 42% / 44% 54% 46% 56%",
    "48% 52% 41% 59% / 59% 45% 55% 41%",
    "58% 42% 53% 47% / 47% 59% 41% 53%",
];

#[cfg(target_arch = "wasm32")]
const SELECTION_CONTOUR_VALUES: [[f64; 8]; 4] = [
    [43.0, 57.0, 48.0, 52.0, 55.0, 44.0, 56.0, 45.0],
    [55.0, 45.0, 58.0, 42.0, 44.0, 54.0, 46.0, 56.0],
    [48.0, 52.0, 41.0, 59.0, 59.0, 45.0, 55.0, 41.0],
    [58.0, 42.0, 53.0, 47.0, 47.0, 59.0, 41.0, 53.0],
];

const WEEKDAY_SHORT: [&str; 7] = ["SU", "MO", "TU", "WE", "TH", "FR", "SA"];
const WEEKDAY_NAMES: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];
const MONTH_NAMES: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

fn selection_contour(day: u8) -> &'static str {
    SELECTION_CONTOURS[(day as usize) % SELECTION_CONTOURS.len()]
}

#[cfg(target_arch = "wasm32")]
fn format_contour(values: [f64; 8]) -> String {
    format!(
        "{:.2}% {:.2}% {:.2}% {:.2}% / {:.2}% {:.2}% {:.2}% {:.2}%",
        values[0], values[1], values[2], values[3], values[4], values[5], values[6], values[7]
    )
}

#[cfg(target_arch = "wasm32")]
fn lerp_contour(from: [f64; 8], to: [f64; 8], t: f64) -> String {
    let mut out = [0.0; 8];
    for i in 0..8 {
        out[i] = from[i] + (to[i] - from[i]) * t;
    }
    format_contour(out)
}

/// Proleptic Gregorian calendar date without time-of-day or timezone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CalendarDate {
    /// Full Gregorian year (e.g. `2026`).
    pub year: i32,
    /// Month in `1..=12`.
    pub month: u8,
    /// Day of month in `1..=31`.
    pub day: u8,
}

impl CalendarDate {
    /// Creates a validated calendar date, returning `None` if month or day is out of range.
    pub const fn new(year: i32, month: u8, day: u8) -> Option<Self> {
        if month < 1 || month > 12 || day < 1 {
            return None;
        }
        if day > Self::days_in_month(year, month) {
            return None;
        }
        Some(Self { year, month, day })
    }

    /// Parses an ISO-8601 `YYYY-MM-DD` date string.
    pub fn from_iso(iso: &str) -> Option<Self> {
        let mut parts = iso.split('-');
        let year = parts.next()?.parse::<i32>().ok()?;
        let month = parts.next()?.parse::<u8>().ok()?;
        let day = parts.next()?.parse::<u8>().ok()?;
        if parts.next().is_some() {
            return None;
        }
        Self::new(year, month, day)
    }

    /// Formats the date as `YYYY-MM-DD`.
    pub fn to_iso(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }

    /// Formats the year and month as `YYYY-MM`.
    pub fn month_id(self) -> String {
        format!("{:04}-{:02}", self.year, self.month)
    }

    /// Returns whether `year` is a Gregorian leap year.
    pub const fn is_leap_year(year: i32) -> bool {
        (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
    }

    /// Returns the number of days in the given month and year.
    pub const fn days_in_month(year: i32, month: u8) -> u8 {
        match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 if Self::is_leap_year(year) => 29,
            2 => 28,
            _ => 0,
        }
    }

    /// Converts the date to days since `1970-01-01` (Howard Hinnant's civil algorithm).
    pub const fn to_days(self) -> i64 {
        let y = self.year as i64 - if self.month <= 2 { 1 } else { 0 };
        let era = if y >= 0 { y } else { y - 399 } / 400;
        let yoe = y - era * 400;
        let m = self.month as i64;
        let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + self.day as i64 - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    /// Converts days since `1970-01-01` back into a Gregorian date.
    pub const fn from_days(days: i64) -> Self {
        let z = days + 719_468;
        let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
        let y = yoe + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = doy - (153 * mp + 2) / 5 + 1;
        let m = if mp < 10 { mp + 3 } else { mp - 9 };
        let year = y + if m <= 2 { 1 } else { 0 };
        Self {
            year: year as i32,
            month: m as u8,
            day: d as u8,
        }
    }

    /// Day of week where `0` is Sunday and `6` is Saturday.
    pub const fn weekday_from_sunday(self) -> u8 {
        // 1970-01-01 was a Thursday (4).
        (self.to_days() + 4).rem_euclid(7) as u8
    }

    /// Day of week where `0` is Monday and `6` is Sunday.
    pub const fn weekday_from_monday(self) -> u8 {
        (self.weekday_from_sunday() + 6) % 7
    }

    /// Two-letter uppercase weekday label (`MO`, `TU`, `WE`, `TH`, `FR`, `SA`, `SU`).
    pub const fn weekday_short(self) -> &'static str {
        WEEKDAY_SHORT[self.weekday_from_sunday() as usize]
    }

    /// Full English weekday name (`Monday`, ..., `Sunday`).
    pub const fn weekday_name(self) -> &'static str {
        WEEKDAY_NAMES[self.weekday_from_sunday() as usize]
    }

    /// Full English month name (`January`, ..., `December`).
    pub const fn month_name(self) -> &'static str {
        MONTH_NAMES[(self.month.saturating_sub(1) as usize) % 12]
    }

    /// Returns `true` for Saturday and Sunday.
    pub const fn is_weekend(self) -> bool {
        let wd = self.weekday_from_sunday();
        wd == 0 || wd == 6
    }

    /// Shifts the date by `delta` days.
    pub const fn add_days(self, delta: i64) -> Self {
        Self::from_days(self.to_days() + delta)
    }

    /// Returns the signed calendar day difference `self - other`.
    pub const fn diff_days(self, other: Self) -> i64 {
        self.to_days() - other.to_days()
    }

    /// First day of this date's month.
    pub const fn start_of_month(self) -> Self {
        Self {
            year: self.year,
            month: self.month,
            day: 1,
        }
    }

    /// Last day of this date's month.
    pub const fn end_of_month(self) -> Self {
        Self {
            year: self.year,
            month: self.month,
            day: Self::days_in_month(self.year, self.month),
        }
    }

    /// First day of the week containing this date (`week_starts_on`: `0` = Sun, `1` = Mon).
    pub const fn start_of_week(self, week_starts_on: u8) -> Self {
        let diff = (self.weekday_from_sunday() + 7 - (week_starts_on % 7)) % 7;
        self.add_days(-(diff as i64))
    }

    /// Last day of the week containing this date (`week_starts_on`: `0` = Sun, `1` = Mon).
    pub const fn end_of_week(self, week_starts_on: u8) -> Self {
        self.start_of_week(week_starts_on).add_days(6)
    }

    /// Shifts the date by `delta` months, clamping the day to the target month's length.
    pub const fn add_months(self, delta: i32) -> Self {
        let total = self.year as i64 * 12 + (self.month as i64 - 1) + delta as i64;
        let year = total.div_euclid(12) as i32;
        let month = (total.rem_euclid(12) + 1) as u8;
        let max_day = Self::days_in_month(year, month);
        let day = if self.day > max_day {
            max_day
        } else {
            self.day
        };
        Self { year, month, day }
    }

    /// Shifts the date by `delta` years, clamping Feb 29 to Feb 28 in non-leap years.
    pub const fn add_years(self, delta: i32) -> Self {
        let year = self.year + delta;
        let max_day = Self::days_in_month(year, self.month);
        let day = if self.day > max_day {
            max_day
        } else {
            self.day
        };
        Self {
            year,
            month: self.month,
            day,
        }
    }

    /// Returns whether two dates fall in the same year and month.
    pub const fn is_same_month(self, other: Self) -> bool {
        self.year == other.year && self.month == other.month
    }

    /// Returns the ISO-8601 week number (`1..=53`).
    pub const fn iso_week(self) -> u32 {
        let dow = self.weekday_from_monday() as i64;
        let thursday = self.add_days(3 - dow);
        let jan4 = Self {
            year: thursday.year,
            month: 1,
            day: 4,
        };
        let jan4_dow = jan4.weekday_from_monday() as i64;
        let week1_mon = jan4.add_days(-jan4_dow);
        ((thursday.diff_days(week1_mon)) / 7 + 1) as u32
    }

    /// Formats the month and year as `September 2026`.
    pub fn format_month_year(self) -> String {
        format!("{} {}", self.month_name(), self.year)
    }

    /// Formats the date like `date-fns` `PPPP` (`Saturday, September 12th, 2026`).
    pub fn format_full(self) -> String {
        let suffix = match self.day {
            11..=13 => "th",
            d if d % 10 == 1 => "st",
            d if d % 10 == 2 => "nd",
            d if d % 10 == 3 => "rd",
            _ => "th",
        };
        format!(
            "{}, {} {}{}, {}",
            self.weekday_name(),
            self.month_name(),
            self.day,
            suffix,
            self.year
        )
    }

    /// Formats the date without an ordinal suffix for accessible day labels
    /// (`Saturday, September 12, 2026`).
    pub fn format_accessible_label(self) -> String {
        format!(
            "{}, {} {}, {}",
            self.weekday_name(),
            self.month_name(),
            self.day,
            self.year
        )
    }

    /// Today's local calendar date on wasm, or a fixed fallback (`2026-01-01`) during SSR.
    pub fn today_local() -> Self {
        #[cfg(target_arch = "wasm32")]
        {
            let now = js_sys::Date::new_0();
            Self::new(
                now.get_full_year() as i32,
                (now.get_month() + 1) as u8,
                now.get_date() as u8,
            )
            .unwrap_or(Self {
                year: 2026,
                month: 1,
                day: 1,
            })
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            Self {
                year: 2026,
                month: 1,
                day: 1,
            }
        }
    }
}

impl fmt::Display for CalendarDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// Colour tone for a dot indicator on a calendar day.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CalendarMark {
    /// Pink mark dot.
    #[default]
    Pink,
    /// Blue mark dot.
    Blue,
    /// Olive mark dot.
    Olive,
    /// Yellow mark dot.
    Yellow,
    /// Ink (foreground) mark dot.
    Ink,
}

impl CalendarMark {
    /// Returns the CSS modifier class for this mark tone.
    pub const fn modifier_class(self) -> &'static str {
        match self {
            Self::Pink => "-pink",
            Self::Blue => "-blue",
            Self::Olive => "-olive",
            Self::Yellow => "-yellow",
            Self::Ink => "-ink",
        }
    }
}

/// Selection mode for [`Calendar`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CalendarMode {
    /// Choose one day.
    #[default]
    Single,
    /// Choose a continuous start-to-end date range.
    Range,
    /// Choose any number of separate days.
    Multiple,
}

impl CalendarMode {
    /// Returns the `data-mode` / `data-selection-mode` string.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Single => "single",
            Self::Range => "range",
            Self::Multiple => "multiple",
        }
    }
}

/// Inclusive range between two optional calendar dates.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DateRange {
    /// Start date of the range.
    pub from: Option<CalendarDate>,
    /// End date of the range.
    pub to: Option<CalendarDate>,
}

impl DateRange {
    /// Creates a range with the given start and optional end date.
    pub const fn new(from: Option<CalendarDate>, to: Option<CalendarDate>) -> Self {
        Self { from, to }
    }

    /// Returns whether `date` lies inside this range.
    ///
    /// When `exclude_start_end` is `true`, only strictly interior days return `true`.
    pub fn includes(self, date: CalendarDate, exclude_start_end: bool) -> bool {
        let Some(from) = self.from else {
            return false;
        };
        let Some(to) = self.to else {
            return !exclude_start_end && date == from;
        };
        let (start, end) = if from <= to { (from, to) } else { (to, from) };
        if exclude_start_end {
            date > start && date < end
        } else {
            date >= start && date <= end
        }
    }
}

/// Selection and mode of a calendar, including an empty selection in each mode.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CalendarSelection {
    /// One optional date.
    Single(Option<CalendarDate>),
    /// An optional range, possibly awaiting an end date.
    Range(Option<DateRange>),
    /// Separate dates in selection order.
    Multiple(Vec<CalendarDate>),
}

impl Default for CalendarSelection {
    fn default() -> Self {
        Self::Single(None)
    }
}

impl CalendarSelection {
    /// Selects one day or starts in empty single-date mode.
    #[must_use]
    pub const fn single(date: Option<CalendarDate>) -> Self {
        Self::Single(date)
    }

    /// Selects a range or starts in empty range mode.
    #[must_use]
    pub const fn range(range: Option<DateRange>) -> Self {
        Self::Range(range)
    }

    /// Selects zero or more separate days.
    #[must_use]
    pub fn multiple(dates: Vec<CalendarDate>) -> Self {
        Self::Multiple(dates)
    }

    /// Returns the selection mode even when no day is selected.
    #[must_use]
    pub const fn mode(&self) -> CalendarMode {
        match self {
            Self::Single(_) => CalendarMode::Single,
            Self::Range(_) => CalendarMode::Range,
            Self::Multiple(_) => CalendarMode::Multiple,
        }
    }

    /// Returns whether there is no selected day or range start.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.first().is_none()
    }

    /// Returns the selected day in single-date mode.
    #[must_use]
    pub const fn as_single(&self) -> Option<CalendarDate> {
        if let Self::Single(date) = self {
            *date
        } else {
            None
        }
    }

    /// Returns the current range in range mode.
    #[must_use]
    pub const fn as_range(&self) -> Option<DateRange> {
        if let Self::Range(range) = self {
            *range
        } else {
            None
        }
    }

    /// Borrows the selected days in multiple mode, or an empty slice in other modes.
    #[must_use]
    pub fn as_multiple(&self) -> &[CalendarDate] {
        if let Self::Multiple(dates) = self {
            dates
        } else {
            &[]
        }
    }

    fn first(&self) -> Option<CalendarDate> {
        match self {
            Self::Single(date) => *date,
            Self::Range(range) => range.and_then(|r| r.from),
            Self::Multiple(dates) => dates.first().copied(),
        }
    }

    fn contains(&self, date: CalendarDate) -> bool {
        match self {
            Self::Single(selected) => *selected == Some(date),
            Self::Range(range) => range.is_some_and(|r| r.includes(date, false)),
            Self::Multiple(dates) => dates.contains(&date),
        }
    }
}

impl From<CalendarDate> for CalendarSelection {
    fn from(date: CalendarDate) -> Self {
        Self::Single(Some(date))
    }
}

impl From<Option<CalendarDate>> for CalendarSelection {
    fn from(date: Option<CalendarDate>) -> Self {
        Self::Single(date)
    }
}

impl From<DateRange> for CalendarSelection {
    fn from(range: DateRange) -> Self {
        Self::Range(Some(range))
    }
}

impl From<Option<DateRange>> for CalendarSelection {
    fn from(range: Option<DateRange>) -> Self {
        Self::Range(range)
    }
}

impl From<Vec<CalendarDate>> for CalendarSelection {
    fn from(dates: Vec<CalendarDate>) -> Self {
        Self::Multiple(dates)
    }
}

/// Matcher describing dates that should be disabled.
#[derive(Clone, PartialEq)]
pub enum DateMatcher {
    /// Matches one exact date.
    Date(CalendarDate),
    /// Matches any date in the list.
    Dates(Vec<CalendarDate>),
    /// Matches all dates inside an inclusive range.
    Range {
        /// First disabled date.
        from: CalendarDate,
        /// Last disabled date.
        to: CalendarDate,
    },
    /// Matches dates strictly before the given date.
    Before(CalendarDate),
    /// Matches dates strictly after the given date.
    After(CalendarDate),
    /// Matches dates falling on any listed weekday (`0` = Sunday .. `6` = Saturday).
    DaysOfWeek(Vec<u8>),
    /// Matches dates for which the callback returns `true`.
    Predicate(Callback<CalendarDate, bool>),
}

impl DateMatcher {
    /// Returns whether this matcher matches `date`.
    pub fn matches(&self, date: CalendarDate) -> bool {
        match self {
            Self::Date(target) => date == *target,
            Self::Dates(list) => list.contains(&date),
            Self::Range { from, to } => {
                let (start, end) = if from <= to { (from, to) } else { (to, from) };
                date >= *start && date <= *end
            }
            Self::Before(bound) => date < *bound,
            Self::After(bound) => date > *bound,
            Self::DaysOfWeek(days) => days.contains(&date.weekday_from_sunday()),
            Self::Predicate(cb) => cb.call(date),
        }
    }
}

impl From<CalendarDate> for DateMatcher {
    fn from(date: CalendarDate) -> Self {
        Self::Date(date)
    }
}

fn is_disabled(matchers: &[DateMatcher], date: CalendarDate) -> bool {
    matchers.iter().any(|matcher| matcher.matches(date))
}

/// One cell in a calendar month grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CalendarDay {
    /// The calendar date represented by this cell.
    pub date: CalendarDate,
    /// First day of the month grid displaying this cell.
    pub display_month: CalendarDate,
    /// Whether this date falls outside `display_month`.
    pub outside: bool,
}

/// One row of seven days in a calendar month grid.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CalendarWeek {
    /// Week number for this row.
    pub week_number: u32,
    /// The seven days in order.
    pub days: Vec<CalendarDay>,
}

/// One rendered month grid.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CalendarMonth {
    /// First day of this month.
    pub date: CalendarDate,
    /// Rows of days covering the month.
    pub weeks: Vec<CalendarWeek>,
}

/// State flags computed for a single day cell.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CalendarModifiers {
    /// Day is currently selected (single, multiple, or within range).
    pub selected: bool,
    /// Day matches the configured `today` date.
    pub today: bool,
    /// Day belongs to the previous or next month.
    pub outside: bool,
    /// Day cannot be selected due to `disabled` matchers or bounds.
    pub disabled: bool,
    /// Day is hidden (outside day when `show_outside_days` is `false`).
    pub hidden: bool,
    /// Day currently owns keyboard focus inside the grid.
    pub focused: bool,
    /// Day is the start endpoint of a complete range.
    pub range_start: bool,
    /// Day lies strictly between the start and end of a complete range.
    pub range_middle: bool,
    /// Day is the end endpoint of a complete range.
    pub range_end: bool,
}

/// Builds a month's week rows starting on `week_starts_on` (`0` = Sun, `1` = Mon).
pub fn build_month(month: CalendarDate, week_starts_on: u8) -> CalendarMonth {
    let first = month.start_of_month();
    let last = month.end_of_month();
    let grid_start = first.start_of_week(week_starts_on);
    let grid_end = last.end_of_week(week_starts_on);

    let mut weeks = Vec::new();
    let mut cursor = grid_start;
    while cursor <= grid_end {
        let mut days = Vec::with_capacity(7);
        for _ in 0..7 {
            days.push(CalendarDay {
                date: cursor,
                display_month: first,
                outside: !cursor.is_same_month(first),
            });
            cursor = cursor.add_days(1);
        }
        let week_number = days
            .first()
            .map(|d| d.date.iso_week())
            .unwrap_or_else(|| first.iso_week());
        weeks.push(CalendarWeek { week_number, days });
    }

    CalendarMonth { date: first, weeks }
}

/// Builds `count` consecutive months starting at `start_month`.
pub fn build_months(
    start_month: CalendarDate,
    count: usize,
    week_starts_on: u8,
) -> Vec<CalendarMonth> {
    let count = count.max(1);
    (0..count)
        .map(|i| {
            build_month(
                start_month.start_of_month().add_months(i as i32),
                week_starts_on,
            )
        })
        .collect()
}

/// Single-selection update matching `react-day-picker`.
pub fn select_single(
    current: Option<CalendarDate>,
    clicked: CalendarDate,
    required: bool,
) -> Option<CalendarDate> {
    if current == Some(clicked) {
        if required { Some(clicked) } else { None }
    } else {
        Some(clicked)
    }
}

/// Multiple-selection update matching `react-day-picker`.
pub fn select_multiple(
    current: &[CalendarDate],
    clicked: CalendarDate,
    required: bool,
    min: Option<usize>,
    max: Option<usize>,
) -> Option<Vec<CalendarDate>> {
    if current.contains(&clicked) {
        if min.is_some_and(|m| current.len() == m) {
            return None;
        }
        if required && current.len() == 1 {
            return None;
        }
        Some(current.iter().copied().filter(|d| *d != clicked).collect())
    } else if max.is_some_and(|m| current.len() == m) {
        Some(vec![clicked])
    } else {
        let mut next = current.to_vec();
        next.push(clicked);
        Some(next)
    }
}

/// Range-selection update matching `react-day-picker`'s `useRange` / `addToRange`.
#[allow(clippy::too_many_arguments)]
pub fn select_range(
    current: Option<DateRange>,
    clicked: CalendarDate,
    required: bool,
    min: usize,
    max: usize,
    exclude_disabled: bool,
    reset_on_select: bool,
    has_disabled: impl Fn(CalendarDate) -> bool,
) -> Option<DateRange> {
    let from = current.and_then(|r| r.from);
    let to = current.and_then(|r| r.to);
    let has_full_range = from.is_some() && to.is_some();
    let is_clicking_single_day_range = from == Some(clicked) && to == Some(clicked);

    let mut next = if reset_on_select && (has_full_range || from.is_none()) {
        if !required && is_clicking_single_day_range {
            None
        } else {
            Some(DateRange {
                from: Some(clicked),
                to: None,
            })
        }
    } else {
        add_to_range(clicked, current, min, max, required)
    };

    if exclude_disabled
        && let Some(range) = next
        && let (Some(start), Some(end)) = (range.from, range.to)
        && range_contains_disabled(start, end, &has_disabled)
    {
        next = Some(DateRange {
            from: Some(clicked),
            to: None,
        });
    }

    next
}

fn add_to_range(
    date: CalendarDate,
    initial: Option<DateRange>,
    min: usize,
    max: usize,
    required: bool,
) -> Option<DateRange> {
    let from = initial.and_then(|r| r.from);
    let to = initial.and_then(|r| r.to);

    let mut range = match (from, to) {
        (None, None) => Some(DateRange {
            from: Some(date),
            to: if min > 0 { None } else { Some(date) },
        }),
        (Some(f), None) => {
            if f == date {
                if min == 0 {
                    Some(DateRange {
                        from: Some(f),
                        to: Some(date),
                    })
                } else if required {
                    Some(DateRange {
                        from: Some(f),
                        to: None,
                    })
                } else {
                    None
                }
            } else if date < f {
                Some(DateRange {
                    from: Some(date),
                    to: Some(f),
                })
            } else {
                Some(DateRange {
                    from: Some(f),
                    to: Some(date),
                })
            }
        }
        (Some(f), Some(t)) => {
            if f == date && t == date {
                if required {
                    Some(DateRange {
                        from: Some(f),
                        to: Some(t),
                    })
                } else {
                    None
                }
            } else if f == date {
                Some(DateRange {
                    from: Some(f),
                    to: if min > 0 { None } else { Some(date) },
                })
            } else if t == date {
                Some(DateRange {
                    from: Some(date),
                    to: if min > 0 { None } else { Some(date) },
                })
            } else if date < f {
                Some(DateRange {
                    from: Some(date),
                    to: Some(t),
                })
            } else {
                Some(DateRange {
                    from: Some(f),
                    to: Some(date),
                })
            }
        }
        (None, Some(_)) => Some(DateRange {
            from: Some(date),
            to: if min > 0 { None } else { Some(date) },
        }),
    };

    if let Some(r) = range
        && let (Some(start), Some(end)) = (r.from, r.to)
    {
        let diff = end.diff_days(start).unsigned_abs() as usize;
        if (max > 0 && diff > max) || (min > 1 && diff < min) {
            range = Some(DateRange {
                from: Some(date),
                to: None,
            });
        }
    }

    range
}

fn range_contains_disabled(
    start: CalendarDate,
    end: CalendarDate,
    has_disabled: &impl Fn(CalendarDate) -> bool,
) -> bool {
    let (a, b) = if start <= end {
        (start, end)
    } else {
        (end, start)
    };
    let mut cursor = a;
    while cursor <= b {
        if has_disabled(cursor) {
            return true;
        }
        cursor = cursor.add_days(1);
    }
    false
}

fn day_button_label(date: CalendarDate, modifiers: CalendarModifiers) -> String {
    let mut label = date.format_accessible_label();
    if modifiers.today {
        label = format!("Today, {label}");
    }
    if modifiers.selected {
        label = format!("{label}, selected");
    }
    label
}

/// Moves focus in the requested step while skipping disabled dates (up to 365 attempts),
/// matching `react-day-picker`'s `getNextFocus`.
fn next_focusable_date(
    start: CalendarDate,
    step: FocusStep,
    week_starts_on: u8,
    matchers: &[DateMatcher],
) -> Option<CalendarDate> {
    let mut cursor = match step {
        FocusStep::Home => start.start_of_week(week_starts_on),
        FocusStep::End => start.end_of_week(week_starts_on),
        FocusStep::Days(d) => start.add_days(d),
        FocusStep::Months(m) => start.add_months(m),
        FocusStep::Years(y) => start.add_years(y),
    };
    let retry_delta = match step {
        FocusStep::Home => 1,
        FocusStep::End => -1,
        FocusStep::Days(d) => d,
        FocusStep::Months(m) => {
            for _ in 0..365 {
                if !is_disabled(matchers, cursor) {
                    return Some(cursor);
                }
                cursor = cursor.add_months(m);
            }
            return None;
        }
        FocusStep::Years(y) => {
            for _ in 0..365 {
                if !is_disabled(matchers, cursor) {
                    return Some(cursor);
                }
                cursor = cursor.add_years(y);
            }
            return None;
        }
    };
    for _ in 0..365 {
        if !is_disabled(matchers, cursor) {
            return Some(cursor);
        }
        cursor = cursor.add_days(retry_delta);
    }
    None
}

#[derive(Clone, Copy)]
enum FocusStep {
    Days(i64),
    Months(i32),
    Years(i32),
    Home,
    End,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FocusPriority {
    Today = 0,
    Selected = 1,
    LastFocused = 2,
}

fn is_focusable_day(modifiers: CalendarModifiers) -> bool {
    !modifiers.disabled && !modifiers.hidden && !modifiers.outside
}

fn calculate_focus_target(
    months: &[CalendarMonth],
    get_modifiers: impl Fn(CalendarDay) -> CalendarModifiers,
    last_focused: Option<CalendarDate>,
) -> Option<CalendarDate> {
    let mut target: Option<CalendarDate> = None;
    let mut best_priority: i32 = -1;

    for month in months {
        for week in &month.weeks {
            for day in &week.days {
                let mods = get_modifiers(*day);
                if !is_focusable_day(mods) {
                    continue;
                }
                if mods.focused {
                    return Some(day.date);
                } else if last_focused == Some(day.date)
                    && best_priority < FocusPriority::LastFocused as i32
                {
                    target = Some(day.date);
                    best_priority = FocusPriority::LastFocused as i32;
                } else if mods.selected && best_priority < FocusPriority::Selected as i32 {
                    target = Some(day.date);
                    best_priority = FocusPriority::Selected as i32;
                } else if mods.today && best_priority < FocusPriority::Today as i32 {
                    target = Some(day.date);
                    best_priority = FocusPriority::Today as i32;
                } else if best_priority < 0 && target.is_none() {
                    target = Some(day.date);
                }
            }
        }
    }

    target
}

#[cfg_attr(
    not(target_arch = "wasm32"),
    expect(dead_code, reason = "used on wasm for FLIP selection animation")
)]
#[derive(Clone, Copy, Debug)]
struct SelectionSnapshot {
    left: f64,
    top: f64,
    width: f64,
    height: f64,
    day: u8,
}

#[derive(Clone, Copy)]
struct CalendarContext {
    #[cfg_attr(
        not(target_arch = "wasm32"),
        expect(dead_code, reason = "used on wasm for FLIP selection animation")
    )]
    selection: Memo<CalendarSelection>,
    quiet: ReadSignal<bool>,
    animate: bool,
    marks: Memo<BTreeMap<String, CalendarMark>>,
    previous_month: Memo<Option<CalendarDate>>,
    next_month: Memo<Option<CalendarDate>>,
    go_to_month: Callback<CalendarDate>,
    select_day: Callback<CalendarDate>,
    move_focus: Callback<(CalendarDate, FocusStep)>,
    focus_target: Memo<Option<CalendarDate>>,
    focused_day: Signal<Option<CalendarDate>>,
    last_focused: Signal<Option<CalendarDate>>,
    #[cfg_attr(
        not(target_arch = "wasm32"),
        expect(dead_code, reason = "used on wasm for FLIP selection animation")
    )]
    root_el: Signal<Option<HtmlElement>>,
    #[cfg_attr(
        not(target_arch = "wasm32"),
        expect(dead_code, reason = "used on wasm for FLIP selection animation")
    )]
    last_selection: CopyValue<Option<SelectionSnapshot>>,
    #[cfg_attr(
        not(target_arch = "wasm32"),
        expect(dead_code, reason = "used on wasm for FLIP selection animation")
    )]
    pending_flip: CopyValue<Option<SelectionSnapshot>>,
    #[cfg_attr(
        not(target_arch = "wasm32"),
        expect(dead_code, reason = "used on wasm for FLIP selection animation")
    )]
    selection_el: CopyValue<Option<HtmlElement>>,
}

fn measure_relative_to_root(root: &HtmlElement, el: &HtmlElement, day: u8) -> SelectionSnapshot {
    let rr = root.get_bounding_client_rect();
    let er = el.get_bounding_client_rect();
    SelectionSnapshot {
        left: er.left() - rr.left(),
        top: er.top() - rr.top(),
        width: er.width(),
        height: er.height(),
        day,
    }
}

/// Interactive month grid supporting `single`, `range`, and `multiple` selection, week numbers,
/// day marks, disabled date matchers, keyboard grid navigation, and contour morph motion.
#[component]
pub fn Calendar(
    /// Caller-owned selection. Its variant determines the selection mode, even when empty.
    #[props(default, into)]
    selection: Controlled<CalendarSelection>,
    /// Initial selection and mode when uncontrolled.
    #[props(default)]
    default_selection: CalendarSelection,
    /// Receives changes in the current selection mode.
    #[props(default)]
    on_selection_change: Callback<CalendarSelection>,
    /// Controlled displayed month.
    #[props(default, into)]
    month: Controlled<CalendarDate>,
    /// Initial displayed month when uncontrolled.
    #[props(default)]
    default_month: Option<CalendarDate>,
    /// Called when the displayed month changes.
    #[props(default)]
    on_month_change: Callback<CalendarDate>,
    /// Date highlighted as today. Defaults to the local date in browsers.
    #[props(default)]
    today: Option<CalendarDate>,
    /// Earliest navigable month (inclusive).
    #[props(default)]
    start_month: Option<CalendarDate>,
    /// Latest navigable month (inclusive).
    #[props(default)]
    end_month: Option<CalendarDate>,
    /// Number of consecutive months shown side by side.
    #[props(default = 1)]
    number_of_months: usize,
    /// Show ISO week numbers in the leading column.
    #[props(default = true)]
    show_week_number: bool,
    /// Show clickable days from adjacent months.
    #[props(default = false)]
    show_outside_days: bool,
    /// First day of the week (`0` = Sunday, `1` = Monday).
    #[props(default = 1)]
    week_starts_on: u8,
    /// Require at least one day to remain selected.
    #[props(default = false)]
    required: bool,
    /// Minimum days for `multiple` or nights for `range` mode.
    #[props(default)]
    min: Option<usize>,
    /// Maximum days for `multiple` or nights for `range` mode.
    #[props(default)]
    max: Option<usize>,
    /// Prevent a range from spanning any disabled date.
    #[props(default = false)]
    exclude_disabled: bool,
    /// Clicking a day when a full range is selected starts a fresh range.
    #[props(default = false)]
    reset_on_select: bool,
    /// Matchers for dates that cannot be selected.
    #[props(default)]
    disabled_dates: Vec<DateMatcher>,
    /// Disables date selection and navigation for the entire calendar.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Colour dot marks keyed by ISO date (`YYYY-MM-DD`).
    #[props(default)]
    marks: BTreeMap<String, CalendarMark>,
    /// Animate selection contour morphing and month transitions when motion is allowed.
    #[props(default = true)]
    animate: bool,
    /// Forwarded attributes merged onto the calendar root element.
    #[props(extends = GlobalAttributes, extends = div)]
    attributes: Vec<Attribute>,
) -> Element {
    let choreography = use_choreography();
    let quiet = use_memo(move || choreography().quiet);
    let today_date = today.unwrap_or_else(CalendarDate::today_local);

    let (current, change) = use_controlled_state(selection, default_selection, on_selection_change);
    let initial_month = default_month
        .or_else(|| current.peek().first())
        .unwrap_or(today_date)
        .start_of_month();
    let (displayed_month_raw, set_displayed_month) =
        use_controlled_state(month, initial_month, on_month_change);
    let displayed_month = use_memo(move || displayed_month_raw().start_of_month());

    let mut focused_day = use_signal(|| None::<CalendarDate>);
    let last_focused = use_signal(|| None::<CalendarDate>);
    let mut root_el = use_signal(|| None::<HtmlElement>);
    let last_selection = use_hook(|| CopyValue::new(None::<SelectionSnapshot>));
    let mut pending_flip = use_hook(|| CopyValue::new(None::<SelectionSnapshot>));
    let selection_el = use_hook(|| CopyValue::new(None::<HtmlElement>));
    let mut nav_direction = use_signal(|| 0i8);
    let mut anim_seq = use_signal(|| 0u64);

    let marks_memo = use_memo(use_reactive(&marks, |m| m));
    let disabled_store = use_memo(use_reactive(&disabled_dates, |dates| dates));

    let month_count = number_of_months.max(1);
    let months = use_memo(move || build_months(displayed_month(), month_count, week_starts_on));

    let min_month = start_month.map(CalendarDate::start_of_month);
    let max_month = end_month.map(CalendarDate::start_of_month);

    let previous_month = use_memo(move || {
        if disabled() {
            return None;
        }
        let prev = displayed_month().add_months(-1);
        match min_month {
            Some(bound) if prev < bound => None,
            _ => Some(prev),
        }
    });
    let next_month = use_memo(move || {
        if disabled() {
            return None;
        }
        let cur = displayed_month();
        let next = cur.add_months(1);
        let last_shown = cur.add_months(month_count as i32);
        match max_month {
            Some(bound) if last_shown > bound => None,
            _ => Some(next),
        }
    });

    let go_to_month = use_callback(move |target: CalendarDate| {
        if *disabled.peek() {
            return;
        }
        let mut next = target.start_of_month();
        if let Some(bound) = min_month
            && next < bound
        {
            next = bound;
        }
        if let Some(bound) = max_month
            && next > bound
        {
            next = bound;
        }
        let current = *displayed_month.peek();
        if next != current {
            nav_direction.set(if next > current { 1 } else { -1 });
            let next_seq = anim_seq.peek().wrapping_add(1);
            anim_seq.set(next_seq);
            set_displayed_month.call(next);
        }
    });

    let select_day = use_callback(move |clicked: CalendarDate| {
        if *disabled.peek() || is_disabled(&disabled_store.peek(), clicked) {
            return;
        }
        let next = match &*current.peek() {
            CalendarSelection::Single(single) => {
                // Snapshot the single selection before Dioxus replaces its contour.
                let prev = if let (Some(root), Some(el), Some(prev_date)) = (
                    root_el.peek().as_ref(),
                    selection_el.peek().as_ref(),
                    *single,
                ) {
                    Some(measure_relative_to_root(root, el, prev_date.day))
                } else {
                    *last_selection.peek()
                };
                pending_flip.set(prev);
                CalendarSelection::Single(select_single(*single, clicked, required))
            }
            CalendarSelection::Range(range) => {
                let matchers = disabled_store.peek();
                CalendarSelection::Range(select_range(
                    *range,
                    clicked,
                    required,
                    min.unwrap_or(0),
                    max.unwrap_or(0),
                    exclude_disabled,
                    reset_on_select,
                    |d| is_disabled(&matchers, d),
                ))
            }
            CalendarSelection::Multiple(dates) => {
                let Some(next) = select_multiple(dates, clicked, required, min, max) else {
                    return;
                };
                CalendarSelection::Multiple(next)
            }
        };
        change.call(next);
    });

    let move_focus = use_callback(move |(from, step): (CalendarDate, FocusStep)| {
        if *disabled.peek() {
            return;
        }
        let matchers = disabled_store.peek();
        let Some(to) = next_focusable_date(from, step, week_starts_on, &matchers) else {
            return;
        };
        let first_shown = *displayed_month.peek();
        let last_shown = first_shown.add_months((month_count - 1) as i32);
        let to_month = to.start_of_month();
        if to_month < first_shown {
            go_to_month.call(to_month);
        } else if to_month > last_shown {
            go_to_month.call(to_month.add_months(-((month_count - 1) as i32)));
        }
        focused_day.set(Some(to));
    });

    let modifiers_for = move |day: CalendarDay,
                              focused: Option<CalendarDate>,
                              selection: &CalendarSelection,
                              matchers: &[DateMatcher],
                              disabled: bool| {
        let date = day.date;
        let selected = selection.contains(date);
        let (range_start, range_end, range_middle) = match selection.as_range() {
            Some(r) => match (r.from, r.to) {
                (Some(from), Some(to)) => {
                    let (a, b) = if from <= to { (from, to) } else { (to, from) };
                    (date == a, date == b, date > a && date < b)
                }
                _ => (false, false, false),
            },
            _ => (false, false, false),
        };
        CalendarModifiers {
            selected,
            today: date == today_date,
            outside: day.outside,
            disabled: disabled || is_disabled(matchers, date),
            hidden: !show_outside_days && day.outside,
            focused: !(!show_outside_days && day.outside) && focused == Some(date),
            range_start,
            range_middle,
            range_end,
        }
    };

    let focus_target = use_memo(move || {
        let list = months.read();
        let focused = focused_day();
        let selection = current.read();
        let matchers = disabled_store.read();
        let disabled = disabled();
        calculate_focus_target(
            &list,
            |day| modifiers_for(day, focused, &selection, &matchers, disabled),
            last_focused(),
        )
    });

    use_context_provider(|| CalendarContext {
        selection: current,
        quiet: quiet.into(),
        animate,
        marks: marks_memo,
        previous_month,
        next_month,
        go_to_month,
        select_day,
        move_focus,
        focus_target,
        focused_day,
        last_focused,
        root_el,
        last_selection,
        pending_flip,
        selection_el,
    });

    let weekdays: Vec<CalendarDate> = {
        let start = CalendarDate {
            year: 2026,
            month: 1,
            day: 4, // Sunday
        }
        .add_days(week_starts_on as i64 % 7);
        (0..7).map(|i| start.add_days(i)).collect()
    };

    let is_animated = animate && !quiet();
    let dir = nav_direction();
    let seq = anim_seq();
    let dur = if quiet() { 0.0 } else { duration::ENTER };
    let ease_css = format!(
        "cubic-bezier({},{},{},{})",
        ease::ENTER[0],
        ease::ENTER[1],
        ease::ENTER[2],
        ease::ENTER[3]
    );

    let selection = current.read();
    let mode = selection.mode();
    let disabled = disabled();
    let mut base = attributes!(div {
        class: "v-cal",
        "aria-disabled": disabled.then_some("true"),
        "data-disabled": disabled.then_some("true"),
        lang: "en-US",
        "data-slot": "calendar",
        "data-selection-mode": mode.as_str(),
        "data-part": "root",
        "data-cal": "",
        "data-mode": mode.as_str(),
        "data-required": if required { "true" } else { "false" },
        "data-multiple-months": (month_count > 1).then_some("true"),
        "data-week-numbers": show_week_number.then_some("true"),
        onmounted: move |event: MountedEvent| {
            let el = event
                .data()
                .downcast::<web_sys::Element>()
                .cloned()
                .map(JsCast::unchecked_into);
            root_el.set(el);
        },
    });
    base.push(style("--v-calendar-duration", format!("{dur}s")));
    base.push(style("--v-calendar-ease", ease_css));

    let current_months = months.read();
    let focused = focused_day();
    let matchers = disabled_store.read();

    let weeks_anim_class = if is_animated && dir != 0 {
        if dir > 0 {
            "v-cal__weeks-after-enter"
        } else {
            "v-cal__weeks-before-enter"
        }
    } else {
        ""
    };
    let caption_anim_class = if is_animated && dir != 0 {
        "v-cal__caption-enter"
    } else {
        ""
    };

    rsx! {
        div { ..merge(vec![base, attributes]),
            div { class: "v-cal__months",
                for (display_index, cal_month) in current_months.iter().enumerate() {
                    div {
                        key: "{display_index}",
                        class: "v-cal__month-wrap",
                        "data-animated-month": is_animated.then_some("true"),
                        CalendarCaption {
                            month: cal_month.date,
                            display_index,
                            class: caption_anim_class,
                            anim_key: format!("{seq}-{display_index}"),
                        }
                        CalendarGrid {
                            month: cal_month.date,
                            mode,
                            thead { "aria-hidden": "true",
                                tr { "data-animated-weekdays": is_animated.then_some("true"),
                                    if show_week_number {
                                        CalendarWeekNumberHeader {}
                                    }
                                    for wd in weekdays.iter().copied() {
                                        CalendarWeekday {
                                            key: "{wd.weekday_from_sunday()}",
                                            date: wd,
                                        }
                                    }
                                }
                            }
                            for month_id in [cal_month.date.month_id()] {
                                tbody {
                                    key: "{seq}-{month_id}",
                                    class: (!weeks_anim_class.is_empty()).then_some(weeks_anim_class),
                                    "data-animated-weeks": is_animated.then_some("true"),
                                    for week in cal_month.weeks.iter() {
                                        tr { key: "{week.week_number}",
                                            if show_week_number {
                                                CalendarWeekNumber {
                                                    week_number: week.week_number,
                                                    active: week.days.iter().any(|d| selection.contains(d.date)),
                                                }
                                            }
                                            for day in week.days.iter().copied() {
                                                {
                                                    let mods = modifiers_for(day, focused, &selection, &matchers, disabled);
                                                    let iso = day.date.to_iso();
                                                    let month_attr = day.outside.then(|| day.date.month_id());
                                                    rsx! {
                                                        td {
                                                            key: "{iso}_{month_id}",
                                                            role: "gridcell",
                                                            "aria-selected": mods.selected.then_some("true"),
                                                            "data-day": iso,
                                                            "data-month": month_attr,
                                                            "data-selected": mods.selected.then_some("true"),
                                                            "data-disabled": mods.disabled.then_some("true"),
                                                            "data-hidden": mods.hidden.then_some("true"),
                                                            "data-outside": day.outside.then_some("true"),
                                                            "data-focused": mods.focused.then_some("true"),
                                                            "data-today": mods.today.then_some("true"),
                                                            if !mods.hidden {
                                                                CalendarDayButton {
                                                                    day,
                                                                    modifiers: mods,
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Month caption header with live month/year label and previous/next month buttons.
#[component]
pub fn CalendarCaption(
    /// First day of the displayed month.
    month: CalendarDate,
    /// Zero-based index of this month when rendering multiple months.
    #[props(default)]
    display_index: usize,
    /// Optional animation class when the month changes.
    #[props(default)]
    class: &'static str,
    /// Key forcing caption re-entry animation when month navigation happens.
    #[props(default)]
    anim_key: String,
    /// Forwarded attributes merged onto the header container.
    #[props(extends = GlobalAttributes, extends = div)]
    attributes: Vec<Attribute>,
) -> Element {
    let ctx = try_use_context::<CalendarContext>();
    let prev = ctx.and_then(|c| (c.previous_month)());
    let next = ctx.and_then(|c| (c.next_month)());
    let go = ctx.map(|c| c.go_to_month);
    let is_animated = ctx.is_some_and(|c| c.animate && !(c.quiet)());

    let base_class = if class.is_empty() {
        "v-cal__head".to_string()
    } else {
        format!("v-cal__head {class}")
    };

    let base = attributes!(div {
        class: base_class,
        "data-slot": "calendar-header",
        "data-month-index": "{display_index}",
        "data-part": "header",
        "data-animated-caption": is_animated.then_some("true"),
    });

    let caption_key = if anim_key.is_empty() {
        month.month_id()
    } else {
        anim_key
    };

    rsx! {
        div { ..merge(vec![base, attributes]),
            for key in [caption_key] {
                span {
                    key: "{key}",
                    "data-slot": "calendar-caption",
                    class: "v-cal__month",
                    "aria-live": "polite",
                    b { "{month.month_name()}" }
                    span { "{month.year}" }
                }
            }
            span { "data-slot": "calendar-nav", class: "v-cal__nav",
                IconButton {
                    "data-slot": "calendar-previous",
                    "data-part": "trigger",
                    size: IconButtonSize::Sm,
                    "aria-label": "Previous month",
                    disabled: prev.is_none(),
                    onclick: move |_| {
                        if let (Some(target), Some(go)) = (prev, go) {
                            go.call(target);
                        }
                    },
                    Icon { icon: icons::CHEVRON_LEFT }
                }
                IconButton {
                    "data-slot": "calendar-next",
                    "data-part": "trigger",
                    size: IconButtonSize::Sm,
                    "aria-label": "Next month",
                    disabled: next.is_none(),
                    onclick: move |_| {
                        if let (Some(target), Some(go)) = (next, go) {
                            go.call(target);
                        }
                    },
                    Icon { icon: icons::CHEVRON_RIGHT }
                }
            }
        }
    }
}

/// Accessible `role="grid"` table hosting weekday headers, optional week numbers, and day cells.
#[component]
pub fn CalendarGrid(
    /// First day of the month represented by this grid.
    month: CalendarDate,
    /// Selection mode used to set `aria-multiselectable`.
    #[props(default)]
    mode: CalendarMode,
    /// Forwarded attributes merged onto the `<table>` element.
    #[props(extends = GlobalAttributes, extends = table)]
    attributes: Vec<Attribute>,
    /// Table head and body rows.
    children: Element,
) -> Element {
    let multiselect = matches!(mode, CalendarMode::Multiple | CalendarMode::Range);
    let base = attributes!(table {
        role: "grid",
        "aria-multiselectable": if multiselect { "true" } else { "false" },
        "aria-label": month.format_month_year(),
        "data-flow": "off",
        "data-slot": "calendar-grid",
        "data-part": "viewport",
        class: "v-cal__grid",
    });

    rsx! {
        table { ..merge(vec![base, attributes]), {children} }
    }
}

/// Interactive day button inside a [`CalendarGrid`] cell, with organic selection paint and mark dot.
#[component]
pub fn CalendarDayButton(
    /// Day metadata.
    day: CalendarDay,
    /// Computed state modifiers for this day.
    modifiers: CalendarModifiers,
    /// Optional mark overriding context marks.
    #[props(default)]
    mark: Option<CalendarMark>,
    /// Forwarded attributes merged onto the `<button>` element.
    #[props(extends = GlobalAttributes, extends = button)]
    attributes: Vec<Attribute>,
) -> Element {
    let ctx = try_use_context::<CalendarContext>();
    let date = day.date;
    let iso = date.to_iso();
    let contour = selection_contour(date.day);
    let resolved_mark = mark.or_else(|| ctx.and_then(|c| c.marks.read().get(&iso).copied()));
    // Moving the tab stop only needs to rerender the old and new day buttons.
    let is_focus_target = use_memo(use_reactive(&day, move |day| {
        !day.outside && ctx.is_some_and(|c| (c.focus_target)() == Some(day.date))
    }));

    let mut btn_el = use_signal(|| None::<HtmlElement>);
    let focused = modifiers.focused && !day.outside;
    use_effect(use_reactive(&focused, move |is_focused| {
        if is_focused && let Some(el) = btn_el() {
            let _ = el.focus();
        }
    }));

    let mut class = String::from("v-cal__d");
    if date.is_weekend() {
        class.push_str(" -off");
    }
    if modifiers.today {
        class.push_str(" -today");
    }

    let mut base = attributes!(button {
        r#type: "button",
        class,
        "data-slot": "calendar-day",
        "data-part": "item",
        "data-d": "{date.day}",
        "data-date": iso,
        "data-outside": modifiers.outside.then_some("true"),
        "data-today": modifiers.today.then_some("true"),
        "data-range-start": modifiers.range_start.then_some("true"),
        "data-range-middle": modifiers.range_middle.then_some("true"),
        "data-range-end": modifiers.range_end.then_some("true"),
        "data-state": if modifiers.selected { "active" } else { "inactive" },
        "aria-pressed": modifiers.selected.then_some("true"),
        "aria-disabled": (modifiers.focused && modifiers.disabled).then_some("true"),
        disabled: !modifiers.focused && modifiers.disabled,
        tabindex: if is_focus_target() { "0" } else { "-1" },
        "aria-label": day_button_label(date, modifiers),
        onmounted: move |event: MountedEvent| {
            let el = event
                .data()
                .downcast::<web_sys::Element>()
                .cloned()
                .map(JsCast::unchecked_into);
            btn_el.set(el);
        },
        onclick: move |_| {
            if let Some(c) = ctx {
                let mut focused_sig = c.focused_day;
                focused_sig.set(Some(date));
                c.select_day.call(date);
            }
        },
        onfocus: move |_| {
            if let Some(c) = ctx {
                let mut focused_sig = c.focused_day;
                let mut last_sig = c.last_focused;
                focused_sig.set(Some(date));
                last_sig.set(Some(date));
            }
        },
        onblur: move |_| {
            if let Some(c) = ctx
                && *c.focused_day.peek() == Some(date)
            {
                let mut focused_sig = c.focused_day;
                let mut last_sig = c.last_focused;
                last_sig.set(Some(date));
                focused_sig.set(None);
            }
        },
        onkeydown: move |event: KeyboardEvent| {
            let Some(c) = ctx else { return };
            let step = match event.key() {
                Key::ArrowLeft => Some(FocusStep::Days(-1)),
                Key::ArrowRight => Some(FocusStep::Days(1)),
                Key::ArrowUp => Some(FocusStep::Days(-7)),
                Key::ArrowDown => Some(FocusStep::Days(7)),
                Key::Home => Some(FocusStep::Home),
                Key::End => Some(FocusStep::End),
                Key::PageUp => {
                    if event.modifiers().shift() {
                        Some(FocusStep::Years(-1))
                    } else {
                        Some(FocusStep::Months(-1))
                    }
                }
                Key::PageDown => {
                    if event.modifiers().shift() {
                        Some(FocusStep::Years(1))
                    } else {
                        Some(FocusStep::Months(1))
                    }
                }
                _ => None,
            };
            if let Some(step) = step {
                event.prevent_default();
                c.move_focus.call((date, step));
            }
        },
    });
    if modifiers.disabled {
        base.push(Attribute::new("disabled", "true", None, false));
    }
    let show_selection = modifiers.selected && !modifiers.range_middle;

    let mut sel_lane = use_hook(|| CopyValue::new(None::<SelLane>));

    let on_selection_mounted = move |event: MountedEvent| {
        #[cfg(not(target_arch = "wasm32"))]
        let _ = event;
        #[cfg(target_arch = "wasm32")]
        {
            let Some(el) = event
                .data()
                .downcast::<web_sys::Element>()
                .cloned()
                .map(|e| e.unchecked_into::<HtmlElement>())
            else {
                return;
            };
            let Some(c) = ctx else { return };
            let single = c.selection.peek().mode() == CalendarMode::Single;
            let mut sel_el = c.selection_el;
            let mut last_sel = c.last_selection;
            let mut pending = c.pending_flip;
            if single {
                sel_el.set(Some(el.clone()));
            }
            let target_contour = SELECTION_CONTOUR_VALUES[(date.day as usize) % 4];
            let now_snap = c
                .root_el
                .peek()
                .as_ref()
                .map(|root| measure_relative_to_root(root, &el, date.day));
            let prev_snap = pending
                .take()
                .or_else(|| if single { *last_sel.peek() } else { None });
            if single && let Some(snap) = now_snap {
                last_sel.set(Some(snap));
            }

            let quiet = *(c.quiet).peek();
            let anim = c.animate && !quiet;
            if !anim {
                let s = el.style();
                let _ = s.set_property("opacity", "1");
                let _ = s.set_property("transform", "none");
                let _ = s.set_property("border-radius", contour);
                return;
            }

            let transition = Transition::tween(duration::ENTER, ease::ENTER);

            if single
                && let (Some(prev), Some(curr)) = (prev_snap, now_snap)
                && (prev.day != curr.day
                    || (prev.left - curr.left).abs() > 0.5
                    || (prev.top - curr.top).abs() > 0.5)
            {
                let dx = (prev.left + prev.width * 0.5) - (curr.left + curr.width * 0.5);
                let dy = (prev.top + prev.height * 0.5) - (curr.top + curr.height * 0.5);
                let sx = if curr.width > 0.0 {
                    prev.width / curr.width
                } else {
                    1.0
                };
                let sy = if curr.height > 0.0 {
                    prev.height / curr.height
                } else {
                    1.0
                };
                let from_contour = SELECTION_CONTOUR_VALUES[(prev.day as usize) % 4];
                let s = el.style();
                let _ = s.set_property("transform-origin", "50% 50%");
                let _ = s.set_property("opacity", "0");
                let _ = s.set_property(
                    "transform",
                    &format!("translate({dx:.2}px, {dy:.2}px) scale({sx:.4}, {sy:.4})"),
                );
                let _ = s.set_property("border-radius", &format_contour(from_contour));

                let el_anim = el.clone();
                let el_done = el.clone();
                let lane = LiveLane::new(0.0, move |t| {
                    let s = el_anim.style();
                    let cur_x = dx * (1.0 - t);
                    let cur_y = dy * (1.0 - t);
                    let cur_sx = sx + (1.0 - sx) * t;
                    let cur_sy = sy + (1.0 - sy) * t;
                    let _ = s.set_property("opacity", &format!("{t:.4}"));
                    let _ = s.set_property(
                        "transform",
                        &format!(
                            "translate({cur_x:.2}px, {cur_y:.2}px) scale({cur_sx:.4}, {cur_sy:.4})"
                        ),
                    );
                    let _ = s.set_property(
                        "border-radius",
                        &lerp_contour(from_contour, target_contour, t),
                    );
                });
                lane.to(1.0, transition, move || {
                    let s = el_done.style();
                    let _ = s.set_property("opacity", "1");
                    let _ = s.set_property("transform", "none");
                    let _ = s.remove_property("transform-origin");
                    let _ = s.set_property("border-radius", contour);
                });
                sel_lane.set(Some(SelLane(lane)));
            } else {
                let circle = [50.0; 8];
                let s = el.style();
                let _ = s.set_property("opacity", "0");
                let _ = s.set_property("transform", "scale(0.9)");
                let _ = s.set_property("border-radius", &format_contour(circle));

                let el_anim = el.clone();
                let el_done = el.clone();
                let lane = LiveLane::new(0.0, move |t| {
                    let s = el_anim.style();
                    let sc = 0.9 + 0.1 * t;
                    let _ = s.set_property("opacity", &format!("{t:.4}"));
                    let _ = s.set_property("transform", &format!("scale({sc:.4})"));
                    let _ =
                        s.set_property("border-radius", &lerp_contour(circle, target_contour, t));
                });
                lane.to(1.0, transition, move || {
                    let s = el_done.style();
                    let _ = s.set_property("opacity", "1");
                    let _ = s.set_property("transform", "none");
                    let _ = s.set_property("border-radius", contour);
                });
                sel_lane.set(Some(SelLane(lane)));
            }
        }
    };

    // Keep unused warning quiet on native builds.
    let _ = &mut sel_lane;

    rsx! {
        button { ..merge(vec![base, attributes]),
            if show_selection {
                span {
                    "data-slot": "calendar-selection",
                    "aria-hidden": "true",
                    class: "v-cal__selection",
                    style: "border-radius:{contour}",
                    onmounted: on_selection_mounted,
                }
            }
            span { "{date.day}" }
            if let Some(m) = resolved_mark {
                i {
                    "data-slot": "calendar-mark",
                    class: "v-cal__mark {m.modifier_class()}",
                    "aria-label": "Marked day",
                }
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
struct SelLane(#[expect(dead_code, reason = "keeps LiveLane running until drop")] LiveLane);
#[cfg(not(target_arch = "wasm32"))]
struct SelLane;

/// Leading ISO week-number cell with morphing highlight when any day in the row is selected.
#[component]
pub fn CalendarWeekNumber(
    /// ISO week number displayed in the cell.
    week_number: u32,
    /// Highlights the week number when its row contains a selected day.
    #[props(default)]
    active: bool,
    /// Forwarded attributes merged onto the `<th>` element.
    #[props(extends = GlobalAttributes, extends = th)]
    attributes: Vec<Attribute>,
) -> Element {
    let week_morph = use_morph(MorphCategory::Pills);
    let base = attributes!(th {
        class: if active { "v-cal__wk -on" } else { "v-cal__wk" },
        "data-slot": "calendar-week-number",
        scope: "row",
        role: "rowheader",
        "aria-label": "Week {week_number}",
        onmounted: week_morph,
    });

    rsx! {
        th { ..merge(vec![base, attributes]), "{week_number}" }
    }
}

#[component]
fn CalendarWeekday(date: CalendarDate) -> Element {
    rsx! {
        th {
            "data-slot": "calendar-weekday",
            class: "v-cal__wd",
            scope: "col",
            "aria-label": date.weekday_name(),
            "{date.weekday_short()}"
        }
    }
}

#[component]
fn CalendarWeekNumberHeader() -> Element {
    rsx! {
        th {
            "data-slot": "calendar-week-number-header",
            class: "v-cal__wd -wk",
            scope: "col",
            "aria-label": "Week Number",
            "WK"
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(year: i32, month: u8, day: u8) -> CalendarDate {
        CalendarDate { year, month, day }
    }

    #[test]
    fn focus_target_stops_at_first_focusable_focused_day() {
        use std::cell::Cell;

        let months = build_months(d(2026, 6, 1), 1, 1);
        let calls = Cell::new(0);
        let result = calculate_focus_target(
            &months,
            |day| {
                calls.set(calls.get() + 1);
                CalendarModifiers {
                    focused: true,
                    disabled: day.date.day == 1,
                    hidden: day.date.day == 2,
                    outside: day.date.day == 3,
                    ..Default::default()
                }
            },
            Some(d(2026, 6, 1)),
        );
        assert_eq!(result, Some(d(2026, 6, 4)));
        assert_eq!(calls.get(), 4);
    }

    #[test]
    fn controlled_selection_drives_mode_even_when_empty_and_after_changes() {
        let mut dom = VirtualDom::new(|| {
            let selection = use_signal(|| CalendarSelection::range(None));
            let month = use_signal(|| d(2026, 9, 1));
            use_context_provider(|| (selection, month));
            rsx! {
                Calendar {
                    selection,
                    default_selection: CalendarSelection::from(d(2026, 9, 12)),
                    month,
                    disabled_dates: vec![d(2026, 9, 15).into()],
                }
            }
        });
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains(r#"data-selection-mode="range""#));
        assert!(!html.contains(r#"aria-selected="true""#));
        assert!(html.contains(r#"data-day="2026-09-15" data-disabled="true""#));

        type Sources = (Signal<CalendarSelection>, Signal<CalendarDate>);
        let (mut selection, mut month) = dom.in_scope(ScopeId::APP, consume_context::<Sources>);
        dom.in_runtime(|| {
            month.set(d(2026, 10, 1));
            selection.set(CalendarSelection::multiple(vec![
                d(2026, 10, 2),
                d(2026, 10, 5),
            ]));
        });
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains(r#"data-selection-mode="multiple""#));
        assert!(html.contains(r#"data-day="2026-10-05""#));
        assert_eq!(html.matches(r#"aria-selected="true""#).count(), 2);
    }

    #[test]
    fn gregorian_leap_years_and_month_lengths() {
        assert!(CalendarDate::is_leap_year(2000));
        assert!(!CalendarDate::is_leap_year(1900));
        assert!(CalendarDate::is_leap_year(2024));
        assert!(!CalendarDate::is_leap_year(2026));
        assert_eq!(CalendarDate::days_in_month(2024, 2), 29);
        assert_eq!(CalendarDate::days_in_month(2026, 2), 28);
        assert_eq!(CalendarDate::days_in_month(2026, 9), 30);
        assert_eq!(CalendarDate::days_in_month(2026, 12), 31);
        assert!(CalendarDate::new(2026, 2, 29).is_none());
        assert!(CalendarDate::new(2024, 2, 29).is_some());
        assert!(CalendarDate::new(2026, 13, 1).is_none());
        assert!(CalendarDate::new(2026, 0, 1).is_none());
    }

    #[test]
    fn iso_parse_and_format_roundtrip() {
        let date = d(2026, 9, 12);
        assert_eq!(date.to_iso(), "2026-09-12");
        assert_eq!(date.month_id(), "2026-09");
        assert_eq!(CalendarDate::from_iso("2026-09-12"), Some(date));
        assert_eq!(CalendarDate::from_iso("2026-02-29"), None);
        assert_eq!(CalendarDate::from_iso("2026-09-12-01"), None);
        assert_eq!(date.format_full(), "Saturday, September 12th, 2026");
        assert_eq!(d(2026, 9, 1).format_full(), "Tuesday, September 1st, 2026");
        assert_eq!(
            d(2026, 9, 2).format_full(),
            "Wednesday, September 2nd, 2026"
        );
        assert_eq!(d(2026, 9, 3).format_full(), "Thursday, September 3rd, 2026");
        assert_eq!(d(2026, 9, 11).format_full(), "Friday, September 11th, 2026");
        assert_eq!(d(2026, 9, 21).format_full(), "Monday, September 21st, 2026");
        assert_eq!(date.format_month_year(), "September 2026");
        assert_eq!(
            date.format_accessible_label(),
            "Saturday, September 12, 2026"
        );
        assert_eq!(
            d(2026, 9, 1).format_accessible_label(),
            "Tuesday, September 1, 2026"
        );
    }

    #[test]
    fn days_roundtrip_and_weekdays() {
        for sample in [
            d(1970, 1, 1),
            d(2000, 2, 29),
            d(2026, 9, 1),
            d(2026, 9, 12),
            d(2026, 12, 31),
            d(2027, 1, 1),
        ] {
            assert_eq!(CalendarDate::from_days(sample.to_days()), sample);
        }
        assert_eq!(d(1970, 1, 1).weekday_name(), "Thursday");
        assert_eq!(d(2026, 9, 1).weekday_short(), "TU");
        assert_eq!(d(2026, 9, 6).weekday_short(), "SU");
        assert!(d(2026, 9, 6).is_weekend());
        assert!(d(2026, 9, 12).is_weekend());
        assert!(!d(2026, 9, 10).is_weekend());
    }

    #[test]
    fn month_and_year_stepping_clamp_days() {
        assert_eq!(d(2026, 1, 31).add_months(1), d(2026, 2, 28));
        assert_eq!(d(2024, 1, 31).add_months(1), d(2024, 2, 29));
        assert_eq!(d(2026, 1, 15).add_months(-1), d(2025, 12, 15));
        assert_eq!(d(2026, 12, 15).add_months(1), d(2027, 1, 15));
        assert_eq!(d(2024, 2, 29).add_years(1), d(2025, 2, 28));
        assert_eq!(d(2024, 2, 29).add_years(-4), d(2020, 2, 29));
    }

    #[test]
    fn iso_week_numbers_match_standard() {
        assert_eq!(d(2026, 1, 1).iso_week(), 1);
        assert_eq!(d(2024, 12, 30).iso_week(), 1);
        assert_eq!(d(2020, 12, 31).iso_week(), 53);
        assert_eq!(d(2026, 9, 1).iso_week(), 36);
        assert_eq!(d(2026, 9, 12).iso_week(), 37);
        assert_eq!(d(2026, 9, 30).iso_week(), 40);
    }

    #[test]
    fn build_month_september_2026_monday_start() {
        let month = build_month(d(2026, 9, 1), 1);
        assert_eq!(month.date, d(2026, 9, 1));
        assert_eq!(month.weeks.len(), 5);
        assert_eq!(month.weeks[0].week_number, 36);
        assert_eq!(month.weeks[0].days[0].date, d(2026, 8, 31));
        assert!(month.weeks[0].days[0].outside);
        assert_eq!(month.weeks[0].days[1].date, d(2026, 9, 1));
        assert!(!month.weeks[0].days[1].outside);
        assert_eq!(month.weeks[4].week_number, 40);
        assert_eq!(month.weeks[4].days[6].date, d(2026, 10, 4));
        assert!(month.weeks[4].days[6].outside);
    }

    #[test]
    fn single_selection_respects_required() {
        let a = d(2026, 9, 12);
        let b = d(2026, 9, 13);
        assert_eq!(select_single(None, a, false), Some(a));
        assert_eq!(select_single(Some(a), a, false), None);
        assert_eq!(select_single(Some(a), a, true), Some(a));
        assert_eq!(select_single(Some(a), b, true), Some(b));
    }

    #[test]
    fn multiple_selection_respects_min_max_and_required() {
        let initial = vec![d(2026, 9, 12), d(2026, 9, 15)];
        // Min prevents removing below 2.
        assert_eq!(
            select_multiple(&initial, d(2026, 9, 12), true, Some(2), None),
            None
        );
        // Adding works up to max.
        let three = vec![d(2026, 9, 12), d(2026, 9, 15), d(2026, 9, 16)];
        assert_eq!(
            select_multiple(&initial, d(2026, 9, 16), true, Some(2), Some(3)),
            Some(three.clone())
        );
        // Exceeding max resets to a new single-day set.
        let reset = vec![d(2026, 9, 18)];
        assert_eq!(
            select_multiple(&three, d(2026, 9, 18), false, None, Some(3)),
            Some(reset.clone())
        );
        // Required prevents deselecting the last remaining day.
        assert_eq!(
            select_multiple(&reset, d(2026, 9, 18), true, None, None),
            None
        );
    }

    #[test]
    fn range_selection_handles_exclude_disabled_and_reset_on_select() {
        let unavailable = d(2026, 9, 20);
        let is_unavail = |day| day == unavailable;

        let start = select_range(None, d(2026, 9, 18), false, 1, 14, true, true, is_unavail);
        assert_eq!(
            start,
            Some(DateRange {
                from: Some(d(2026, 9, 18)),
                to: None
            })
        );
        // Spanning a disabled date restarts the range from the newly clicked date.
        let restarted = select_range(start, d(2026, 9, 22), false, 1, 14, true, true, is_unavail);
        assert_eq!(
            restarted,
            Some(DateRange {
                from: Some(d(2026, 9, 22)),
                to: None
            })
        );
        // Completing a clean range works.
        let full = select_range(
            restarted,
            d(2026, 9, 24),
            false,
            1,
            14,
            true,
            true,
            is_unavail,
        );
        assert_eq!(
            full,
            Some(DateRange {
                from: Some(d(2026, 9, 22)),
                to: Some(d(2026, 9, 24))
            })
        );
        // reset_on_select starts fresh when a full range is already active.
        let fresh = select_range(full, d(2026, 9, 29), false, 1, 14, true, true, is_unavail);
        assert_eq!(
            fresh,
            Some(DateRange {
                from: Some(d(2026, 9, 29)),
                to: None
            })
        );
    }

    #[test]
    fn date_matchers_filter_correctly() {
        let matchers = [
            DateMatcher::Date(d(2026, 9, 20)),
            DateMatcher::Range {
                from: d(2026, 9, 26),
                to: d(2026, 9, 28),
            },
            DateMatcher::Before(d(2026, 9, 2)),
            DateMatcher::DaysOfWeek(vec![0]), // Sundays
        ];
        assert!(is_disabled(&matchers, d(2026, 9, 1)));
        assert!(!is_disabled(&matchers, d(2026, 9, 2)));
        assert!(is_disabled(&matchers, d(2026, 9, 6)));
        assert!(is_disabled(&matchers, d(2026, 9, 20)));
        assert!(is_disabled(&matchers, d(2026, 9, 27)));
        assert!(!is_disabled(&matchers, d(2026, 9, 15)));
    }

    #[test]
    fn next_focusable_date_skips_disabled_days() {
        let matchers = [DateMatcher::Date(d(2026, 9, 20))];
        assert_eq!(
            next_focusable_date(d(2026, 9, 13), FocusStep::Days(7), 1, &matchers),
            Some(d(2026, 9, 27))
        );
        assert_eq!(
            next_focusable_date(d(2026, 9, 19), FocusStep::Days(1), 1, &matchers),
            Some(d(2026, 9, 21))
        );
        assert_eq!(
            next_focusable_date(d(2026, 9, 15), FocusStep::End, 1, &matchers),
            Some(d(2026, 9, 19))
        );
    }
}
