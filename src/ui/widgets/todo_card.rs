//! Items of one or more todo lists; a tap ticks one off, another brings it back.

use std::collections::HashMap;

use chrono::{Datelike, NaiveDate};
use serde_json::{json, Value};

use super::{draw_card, type_scale, PAD};
use crate::config::CalendarItemConfig;
use crate::display::{Canvas, TextAlign};
use crate::ha::models::EntityState;
use crate::i18n;
use crate::ui::layout::{InteractiveTarget, Rect, UiAction};
use crate::ui::theme::Theme;

/// Attribute the client stores a list's items in
pub const ITEMS_ATTR: &str = "kobo_todo_items";

const ROW_H: f32 = 56.0;
const HEAD_H: f32 = 36.0;

pub fn render_todo(
    canvas: &mut Canvas,
    theme: &Theme,
    rect: Rect,
    custom_title: Option<&str>,
    lists: &[CalendarItemConfig],
    states: &HashMap<String, EntityState>,
    targets: &mut Vec<InteractiveTarget>,
) {
    draw_card(canvas, theme, rect, None);
    let x = rect.x + PAD;
    let w = rect.w - 2.0 * PAD;
    let mut y = rect.y + PAD;
    if let Some(title) = custom_title {
        canvas.draw_text_fit(title, x, y - 2.0, type_scale::BODY, true, theme.text_muted, TextAlign::Left, w);
        y += 42.0;
    }

    let items = |id: &str| states.get(id).and_then(|s| s.attributes.get(ITEMS_ATTR)).and_then(Value::as_array);
    let total: usize = lists.iter().filter_map(|l| items(&l.entity_id)).map(Vec::len).sum();
    if total == 0 {
        canvas.draw_text_fit(
            &i18n::t("todo.empty"),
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

    // The last line stays free for "+N more"
    let bottom = rect.y + rect.h - PAD / 2.0 - 30.0;
    let today = chrono::Utc::now().with_timezone(&theme.utc_offset).date_naive();
    let mut shown = 0;
    'lists: for list in lists {
        let Some(entries) = items(&list.entity_id).filter(|l| !l.is_empty()) else {
            continue;
        };
        if lists.len() > 1 {
            if y + HEAD_H + ROW_H > bottom {
                break;
            }
            let name = if list.title.is_empty() {
                states.get(&list.entity_id).map(|s| s.friendly_name()).unwrap_or_default()
            } else {
                list.title.clone()
            };
            canvas.draw_text_fit(&name, x, y, type_scale::LABEL, true, theme.text_muted, TextAlign::Left, w);
            y += HEAD_H;
        }
        for item in entries {
            if y + ROW_H > bottom {
                break 'lists;
            }
            let done = item["status"] == "completed";
            let summary = item["summary"].as_str().unwrap_or("-");
            let due = item["due"].as_str().and_then(|d| NaiveDate::parse_from_str(d.get(..10)?, "%Y-%m-%d").ok());

            let by = y + 10.0;
            if done {
                canvas.fill_rounded_rect(x, by, 32.0, 32.0, 8.0, theme.accent.solid);
                canvas.draw_line(x + 7.0, by + 17.0, x + 13.0, by + 23.0, 3.5, theme.accent.on_solid);
                canvas.draw_line(x + 13.0, by + 23.0, x + 25.0, by + 10.0, 3.5, theme.accent.on_solid);
            } else {
                canvas.stroke_rounded_rect(x, by, 32.0, 32.0, 8.0, 2.5, theme.border_strong);
            }

            let note = if item["failed"] == true {
                Some((i18n::t("todo.failed"), theme.heat.solid))
            } else {
                due.map(|d| {
                    let label = if d == today {
                        i18n::t("date.today")
                    } else {
                        format!("{}.{}.", d.day(), d.month())
                    };
                    (label, if d < today { theme.heat.solid } else { theme.text_muted })
                })
            };
            let note_w = if note.is_some() { 190.0_f32.min(w * 0.4) } else { 0.0 };
            if let Some((text, color)) = &note {
                canvas.draw_text_fit(text, x + w, by + 4.0, 20.0, theme.bold_labels, *color, TextAlign::Right, note_w);
            }

            let tx = x + 48.0;
            let tw = w - 48.0 - note_w - 8.0;
            let color = if done { theme.text_muted } else { theme.text };
            canvas.draw_text_fit(summary, tx, by + 2.0, type_scale::BODY, theme.bold_labels || !done, color, TextAlign::Left, tw);
            if done {
                let sw = canvas.measure_text(summary, type_scale::BODY, theme.bold_labels || !done).0.min(tw);
                canvas.fill_rounded_rect(tx, by + 17.0, sw, 2.0, 0.0, color);
            }

            // Without an id Home Assistant could not tell which item is meant
            if let Some(uid) = item["uid"].as_str() {
                let status = if done { "needs_action" } else { "completed" };
                targets.push(InteractiveTarget {
                    rect: Rect {
                        x: rect.x,
                        y,
                        w: rect.w,
                        h: ROW_H,
                    },
                    action: UiAction::CallService(
                        "todo".into(),
                        "update_item".into(),
                        json!({ "entity_id": list.entity_id, "item": uid, "status": status }),
                    ),
                });
            }
            y += ROW_H;
            shown += 1;
        }
    }
    if total > shown {
        let more = i18n::t("todo.more").replace("{n}", &(total - shown).to_string());
        canvas.draw_text_fit(
            &more,
            x + 48.0,
            y + 2.0,
            type_scale::LABEL,
            theme.bold_labels,
            theme.text_muted,
            TextAlign::Left,
            w - 48.0,
        );
    }
}
