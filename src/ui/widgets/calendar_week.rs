//! The current week, Monday to Sunday, as a timetable.

use std::collections::HashMap;

use chrono::{Datelike, Duration, FixedOffset, NaiveDate, NaiveTime, Timelike};
use serde_json::Value;

use super::calendar_card::{parse_time, Event, EVENTS_ATTR};
use super::{draw_card, type_scale};
use crate::config::CalendarItemConfig;
use crate::display::{Canvas, TextAlign};
use crate::ha::models::EntityState;
use crate::i18n;
use crate::ui::layout::{InteractiveTarget, Rect, UiAction};
use crate::ui::theme::Theme;

const INSET: f32 = 12.0;
const AXIS_W: f32 = 36.0;
const SMALL: f32 = 17.0;
const LINE: f32 = 20.0;

fn events(items: &[CalendarItemConfig], states: &HashMap<String, EntityState>, offset: FixedOffset) -> Vec<Event> {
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
    out.sort_by_key(|e| (e.start, e.calendar));
    out
}

/// Minutes of `day` a timed event covers
fn minutes_on(e: &Event, day: NaiveDate) -> Option<(u32, u32)> {
    let from = day.and_time(NaiveTime::MIN);
    let to = from + Duration::days(1);
    if e.all_day || e.start >= to || e.end <= from {
        return None;
    }
    let a = (e.start.max(from) - from).num_minutes() as u32;
    let b = (e.end.min(to) - from).num_minutes() as u32;
    Some((a, b))
}

/// Side-by-side places for overlapping events: (lane, lanes) per entry,
/// for spans sorted by start
fn lanes(spans: &[(u32, u32)]) -> Vec<(usize, usize)> {
    let mut out = vec![(0, 1); spans.len()];
    let (mut first, mut ends): (usize, Vec<u32>) = (0, Vec::new());
    for (i, &(a, b)) in spans.iter().enumerate() {
        if !ends.is_empty() && ends.iter().all(|&end| end <= a) {
            out[first..i].iter_mut().for_each(|p| p.1 = ends.len());
            first = i;
            ends.clear();
        }
        let lane = ends.iter().position(|&end| end <= a).unwrap_or(ends.len());
        if lane == ends.len() {
            ends.push(b);
        } else {
            ends[lane] = b;
        }
        out[i].0 = lane;
    }
    out[first..].iter_mut().for_each(|p| p.1 = ends.len().max(1));
    out
}

/// Break `text` into at most `max` lines of width `w`, between words only.
/// A word too long for the column, or text left over after the last line,
/// stays on its line for `draw_text_fit` to cut short with an ellipsis.
fn wrap(canvas: &Canvas, text: &str, w: f32, max: usize) -> Vec<String> {
    let fits = |s: &str| canvas.measure_text(s, SMALL, true).0 <= w;
    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        let joined = if line.is_empty() { word.to_string() } else { format!("{} {}", line, word) };
        if line.is_empty() || fits(&joined) {
            line = joined;
        } else {
            lines.push(std::mem::replace(&mut line, word.to_string()));
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
    if max > 0 && lines.len() > max {
        let rest = lines.split_off(max - 1).join(" ");
        lines.push(rest);
    }
    lines.truncate(max);
    lines
}

pub fn render_week(
    canvas: &mut Canvas,
    theme: &Theme,
    rect: Rect,
    custom_title: Option<&str>,
    items: &[CalendarItemConfig],
    states: &HashMap<String, EntityState>,
    targets: &mut Vec<InteractiveTarget>,
) {
    draw_card(canvas, theme, rect, None);
    targets.push(InteractiveTarget {
        rect,
        action: UiAction::Refresh,
    });

    let today = chrono::Utc::now().with_timezone(&theme.utc_offset).date_naive();
    let monday = today - Duration::days(today.weekday().num_days_from_monday() as i64);
    let days: Vec<NaiveDate> = (0..7).map(|i| monday + Duration::days(i)).collect();
    let all = events(items, states, theme.utc_offset);
    let tones = [theme.accent, theme.heat, theme.cool, theme.eco];

    let x = rect.x + INSET + AXIS_W;
    let col = (rect.w - 2.0 * INSET - AXIS_W) / 7.0;
    let mut y = rect.y + INSET;
    let mut bottom = rect.y + rect.h - INSET;
    if let Some(title) = custom_title {
        canvas.draw_text_fit(
            title,
            rect.x + INSET,
            y,
            type_scale::BODY,
            true,
            theme.text_muted,
            TextAlign::Left,
            rect.w - 2.0 * INSET,
        );
        y += 34.0;
    }

    // Which colour is which calendar
    if items.len() > 1 {
        bottom -= 26.0;
        let slot = (rect.w - 2.0 * INSET) / items.len() as f32;
        for (i, item) in items.iter().enumerate() {
            let lx = rect.x + INSET + i as f32 * slot;
            canvas.fill_rounded_rect(lx, bottom + 8.0, 16.0, 16.0, 4.0, tones[i % tones.len()].solid);
            let name = if item.title.is_empty() {
                states.get(&item.entity_id).map(|s| s.friendly_name()).unwrap_or_default()
            } else {
                item.title.clone()
            };
            canvas.draw_text_fit(
                &name,
                lx + 22.0,
                bottom + 6.0,
                SMALL,
                theme.bold_labels,
                theme.text_muted,
                TextAlign::Left,
                slot - 28.0,
            );
        }
    }

    // Day names, today filled
    for (i, day) in days.iter().enumerate() {
        let cx = x + i as f32 * col;
        let color = if *day == today {
            canvas.fill_rounded_rect(cx + 2.0, y, col - 4.0, 46.0, 10.0, theme.accent.solid);
            theme.accent.on_solid
        } else {
            theme.text
        };
        let name = i18n::nth("date.weekdays_short", i);
        canvas.draw_text(&name, cx + col / 2.0, y + 3.0, 20.0, true, color, TextAlign::Center);
        let date = format!("{}.{}.", day.day(), day.month());
        canvas.draw_text(&date, cx + col / 2.0, y + 26.0, SMALL, theme.bold_labels, color, TextAlign::Center);
    }
    y += 52.0;

    // All-day events above the hours, two per day at most
    let whole: Vec<Vec<&Event>> = days
        .iter()
        .map(|d| all.iter().filter(|e| e.all_day && e.start.date() <= *d && e.end.date() > *d).collect())
        .collect();
    let rows = whole.iter().map(|l| l.len().min(2)).max().unwrap_or(0);
    for (i, list) in whole.iter().enumerate() {
        let cx = x + i as f32 * col;
        for (r, e) in list.iter().take(2).enumerate() {
            let ry = y + r as f32 * 26.0;
            let tone = tones[e.calendar % tones.len()];
            canvas.fill_rounded_rect(cx + 2.0, ry, col - 4.0, 24.0, 6.0, tone.solid);
            let more = if r == 1 && list.len() > 2 {
                format!("+{}", list.len() - 1)
            } else {
                e.summary.clone()
            };
            canvas.draw_text_fit(&more, cx + 6.0, ry + 2.0, SMALL, true, tone.on_solid, TextAlign::Left, col - 12.0);
        }
    }
    y += rows as f32 * 26.0 + 4.0;

    // Hours: 8 to 18, wider when an event of this week needs it
    let spans = || days.iter().flat_map(|d| all.iter().filter_map(|e| minutes_on(e, *d)));
    let first = spans().map(|s| s.0 / 60).min().unwrap_or(8).min(8);
    let last = spans().map(|s| s.1.div_ceil(60)).max().unwrap_or(18).max(18);
    let hour_h = (bottom - y) / (last - first) as f32;
    let step = if hour_h < 26.0 { 2 } else { 1 };
    for h in (first..last).step_by(step) {
        let hy = y + (h - first) as f32 * hour_h;
        canvas.fill_rounded_rect(x, hy, col * 7.0, 1.5, 0.0, theme.border);
        canvas.draw_text(&h.to_string(), x - 6.0, hy, SMALL, false, theme.text_muted, TextAlign::Right);
    }
    for i in 0..=7 {
        canvas.fill_rounded_rect(x + i as f32 * col, y, 1.5, bottom - y, 0.0, theme.border);
    }

    for (i, day) in days.iter().enumerate() {
        let list: Vec<(&Event, (u32, u32))> = all.iter().filter_map(|e| minutes_on(e, *day).map(|s| (e, s))).collect();
        let places = lanes(&list.iter().map(|l| l.1).collect::<Vec<_>>());
        for ((e, (a, b)), (lane, n)) in list.iter().zip(places) {
            let w = (col - 3.0) / n as f32;
            let bx = x + i as f32 * col + 2.0 + lane as f32 * w;
            let by = y + (*a as f32 / 60.0 - first as f32) * hour_h;
            let bh = ((*b - *a) as f32 / 60.0 * hour_h - 2.0).max(LINE + 2.0).min(bottom - by);
            canvas.fill_rounded_rect(bx, by, w - 1.0, bh, 6.0, theme.surface_alt);
            canvas.stroke_rounded_rect(bx, by, w - 1.0, bh, 6.0, 1.5, theme.border_strong);
            canvas.fill_rounded_rect(bx, by, 5.0, bh, 2.0, tones[e.calendar % tones.len()].solid);
            // Too narrow for text: the coloured block alone
            let tw = w - 11.0;
            if tw < 24.0 || bh < LINE {
                continue;
            }
            let max = (bh / LINE).floor() as usize;
            let mut lines = wrap(canvas, &e.summary, tw, max);
            if lines.len() < max {
                lines.push(format!("{}:{:02}", e.start.hour(), e.start.minute()));
            }
            for (l, text) in lines.iter().enumerate() {
                canvas.draw_text_fit(
                    text,
                    bx + 8.0,
                    by + 1.0 + l as f32 * LINE,
                    SMALL,
                    theme.bold_labels || l == 0,
                    theme.text,
                    TextAlign::Left,
                    tw,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{lanes, wrap, SMALL};
    use crate::display::Canvas;

    #[test]
    fn titles_break_between_words_only() {
        let canvas = Canvas::for_screen(400, 400);
        let w = canvas.measure_text("Release", SMALL, true).0 + 2.0;
        assert_eq!(wrap(&canvas, "Release planning", w, 3), ["Release", "planning"]);
        // A word wider than the column keeps its line (cut short when drawn)
        assert_eq!(wrap(&canvas, "Releaseplanning now", w, 3), ["Releaseplanning", "now"]);
        // What doesn't fit in the lines there are stays on the last one
        assert_eq!(wrap(&canvas, "Release planning for the team", w, 2), ["Release", "planning for the team"]);
    }

    #[test]
    fn overlapping_events_share_the_column() {
        let got = lanes(&[(60, 180), (120, 240), (240, 300)]);
        assert_eq!(got, [(0, 2), (1, 2), (0, 1)]);
    }
}
