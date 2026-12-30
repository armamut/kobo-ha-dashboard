//! Agenda of one or more calendars: the next events, merged and sorted.

use std::collections::HashMap;

use chrono::{DateTime, Datelike, Duration, FixedOffset, NaiveDate, NaiveDateTime, NaiveTime};
use serde_json::Value;

use super::{draw_card, type_scale, PAD};
use crate::config::CalendarItemConfig;
use crate::display::{Canvas, TextAlign};
use crate::ha::models::EntityState;
use crate::i18n;
use crate::ui::layout::{InteractiveTarget, Rect, UiAction};
use crate::ui::theme::Theme;

/// Attribute the client stores a calendar's events in
pub const EVENTS_ATTR: &str = "kobo_calendar_events";

const ROW_H: f32 = 62.0;

#[derive(Debug, PartialEq)]
pub(super) struct Event {
    pub start: NaiveDateTime,
    pub end: NaiveDateTime,
    pub all_day: bool,
    pub summary: String,
    /// Index of the calendar on the card
    pub calendar: usize,
}

/// `{"dateTime": ...}` or `{"date": ...}` as local time
pub(super) fn parse_time(v: &Value, offset: FixedOffset) -> Option<(NaiveDateTime, bool)> {
    if let Some(s) = v.get("dateTime").and_then(Value::as_str) {
        let t = DateTime::parse_from_rfc3339(s).ok()?;
        return Some((t.with_timezone(&offset).naive_local(), false));
    }
    let d = NaiveDate::parse_from_str(v.get("date")?.as_str()?, "%Y-%m-%d").ok()?;
    Some((d.and_time(NaiveTime::MIN), true))
}

/// Events of all calendars that are not over yet and start within `days`
fn upcoming(items: &[CalendarItemConfig], states: &HashMap<String, EntityState>, now: DateTime<FixedOffset>, days: u32) -> Vec<Event> {
    let offset = *now.offset();
    let now = now.naive_local();
    let limit = now + Duration::days(days.clamp(1, 90) as i64);
    let mut out = Vec::new();
    for (calendar, item) in items.iter().enumerate() {
        let list = states
            .get(&item.entity_id)
            .and_then(|s| s.attributes.get(EVENTS_ATTR))
            .and_then(Value::as_array);
        for e in list.into_iter().flatten() {
            let start = e.get("start").and_then(|v| parse_time(v, offset));
            let end = e.get("end").and_then(|v| parse_time(v, offset));
            let (Some((start, all_day)), Some((end, _))) = (start, end) else { continue };
            if end <= now || start >= limit {
                continue;
            }
            let summary = e.get("summary").and_then(Value::as_str).unwrap_or("-").to_string();
            out.push(Event {
                start,
                end,
                all_day,
                summary,
                calendar,
            });
        }
    }
    // By the day shown (running events count as today), all-day ones first
    out.sort_by_key(|e| (e.start.date().max(now.date()), !e.all_day, e.start, e.calendar));
    out
}

fn day_label(day: NaiveDate, today: NaiveDate) -> String {
    if day == today {
        i18n::t("date.today")
    } else if day == today + Duration::days(1) {
        i18n::t("calendar.tomorrow")
    } else {
        let weekday = i18n::nth("date.weekdays_short", day.weekday().num_days_from_monday() as usize);
        format!("{} {}.{}.", weekday, day.day(), day.month())
    }
}

#[allow(clippy::too_many_arguments)]
pub fn render_calendar_card(
    canvas: &mut Canvas,
    theme: &Theme,
    rect: Rect,
    custom_title: Option<&str>,
    items: &[CalendarItemConfig],
    days: u32,
    states: &HashMap<String, EntityState>,
    targets: &mut Vec<InteractiveTarget>,
) {
    draw_card(canvas, theme, rect, None);
    targets.push(InteractiveTarget {
        rect,
        action: UiAction::Refresh,
    });

    let now = chrono::Utc::now().with_timezone(&theme.utc_offset);
    let today = now.date_naive();
    let events = upcoming(items, states, now, days);
    let x = rect.x + PAD;
    let w = rect.w - 2.0 * PAD;
    let mut y = rect.y + PAD;
    if let Some(title) = custom_title {
        canvas.draw_text_fit(title, x, y - 2.0, type_scale::BODY, true, theme.text_muted, TextAlign::Left, w);
        y += 42.0;
    }
    if events.is_empty() {
        canvas.draw_text_fit(
            &i18n::t("calendar.none"),
            x,
            y,
            type_scale::BODY,
            theme.bold_labels,
            theme.text_muted,
            TextAlign::Left,
            w,
        );
        return;
    }

    let room = ((rect.y + rect.h - PAD / 2.0 - y) / ROW_H).floor().max(1.0) as usize;
    // Keep the last row for "+N more" when not everything fits
    let shown = if events.len() > room { room.saturating_sub(1).max(1) } else { events.len() };
    let tones = [theme.accent, theme.heat, theme.cool, theme.eco];
    let date_w = 130.0_f32.min(w * 0.3);
    let mut last_day = None;
    for e in events.iter().take(shown) {
        let day = e.start.date().max(today);
        if last_day != Some(day) {
            canvas.draw_text_fit(
                &day_label(day, today),
                x,
                y + 4.0,
                type_scale::LABEL,
                true,
                theme.text,
                TextAlign::Left,
                date_w - 8.0,
            );
            last_day = Some(day);
        }
        let bx = x + date_w;
        canvas.fill_rounded_rect(bx, y + 4.0, 8.0, ROW_H - 14.0, 4.0, tones[e.calendar % tones.len()].solid);
        let tx = bx + 22.0;
        let tw = x + w - tx;
        canvas.draw_text_fit(&e.summary, tx, y, type_scale::BODY, true, theme.text, TextAlign::Left, tw);

        let mut detail = if e.all_day || (e.start.date() < today && e.end.date() > today) {
            i18n::t("calendar.all_day")
        } else {
            let fmt = |t: NaiveDateTime| {
                let t = t.and_local_timezone(theme.utc_offset).unwrap();
                crate::ui::widgets::header::format_clock(&t, if theme.time_12h { "12h" } else { "24h" })
            };
            format!("{} - {}", fmt(e.start), fmt(e.end))
        };
        // Name the calendar only when there is more than one to tell apart
        if items.len() > 1 {
            let item = &items[e.calendar];
            let name = if item.title.is_empty() {
                states.get(&item.entity_id).map(|s| s.friendly_name()).unwrap_or_default()
            } else {
                item.title.clone()
            };
            detail = format!("{} · {}", detail, name);
        }
        canvas.draw_text_fit(&detail, tx, y + 30.0, 20.0, theme.bold_labels, theme.text_muted, TextAlign::Left, tw);
        y += ROW_H;
    }
    if events.len() > shown && room > 1 {
        let more = i18n::t("calendar.more").replace("{n}", &(events.len() - shown).to_string());
        canvas.draw_text_fit(
            &more,
            x + date_w + 22.0,
            y + 4.0,
            type_scale::LABEL,
            theme.bold_labels,
            theme.text_muted,
            TextAlign::Left,
            w - date_w,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn merges_calendars_in_order_and_drops_past_events() {
        let state = |id: &str, events: Value| EntityState {
            entity_id: id.into(),
            state: "off".into(),
            attributes: [(EVENTS_ATTR.to_string(), events)].into(),
            last_changed: None,
            last_updated: None,
        };
        let timed = |s: &str, a: &str, b: &str| json!({"summary": s, "start": {"dateTime": a}, "end": {"dateTime": b}});
        let states = HashMap::from([
            (
                "calendar.a".to_string(),
                state(
                    "calendar.a",
                    json!([
                        timed("past", "2026-12-16T07:00:00+01:00", "2026-12-16T08:00:00+01:00"),
                        timed("late", "2026-12-17T15:00:00+00:00", "2026-12-17T16:00:00+00:00"),
                    ]),
                ),
            ),
            (
                "calendar.b".to_string(),
                state(
                    "calendar.b",
                    json!([
                        {"summary": "holiday", "start": {"date": "2026-12-17"}, "end": {"date": "2026-12-18"}},
                        timed("soon", "2026-12-16T12:00:00+01:00", "2026-12-16T13:00:00+01:00"),
                    ]),
                ),
            ),
        ]);
        let items: Vec<CalendarItemConfig> = ["calendar.a", "calendar.b"]
            .iter()
            .map(|id| CalendarItemConfig {
                entity_id: id.to_string(),
                title: String::new(),
            })
            .collect();
        let now = DateTime::parse_from_rfc3339("2026-12-16T10:00:00+01:00").unwrap();
        let events = upcoming(&items, &states, now, 14);
        let names: Vec<&str> = events.iter().map(|e| e.summary.as_str()).collect();
        assert_eq!(names, ["soon", "holiday", "late"]);
        assert_eq!(events[2].start.format("%H:%M").to_string(), "16:00");
    }
}
