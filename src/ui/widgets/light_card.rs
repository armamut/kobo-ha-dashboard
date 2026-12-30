use crate::display::{Canvas, TextAlign};
use crate::ha::models::EntityState;
use crate::i18n;
use crate::ui::layout::{InteractiveTarget, Rect, UiAction};
use crate::ui::theme::Theme;
use crate::ui::widgets::{draw_card, draw_icon_badge, draw_toggle, type_scale, PAD};

pub fn render_light_card(
    canvas: &mut Canvas,
    theme: &Theme,
    rect: Rect,
    entity_id: &str,
    state: Option<&EntityState>,
    custom_title: Option<&str>,
    custom_subtitle: Option<&str>,
    custom_icon: Option<&str>,
    show_brightness: bool,
    targets: &mut Vec<InteractiveTarget>,
) {
    let is_on = state.map(|s| s.is_on()).unwrap_or(false);
    let unavailable = state.map(|s| s.state == "unavailable").unwrap_or(true);
    let title = custom_title
        .map(|s| s.to_string())
        .or_else(|| state.map(|s| s.friendly_name()))
        .unwrap_or_else(|| entity_id.to_string());

    let status = i18n::t(if unavailable {
        "state.unavailable"
    } else if is_on {
        "state.on"
    } else {
        "state.off"
    });
    // The toggle already shows on/off; only spell the state out when there is
    // no custom subtitle or the device is unreachable.
    let subtitle = match custom_subtitle {
        Some(s) if !unavailable => s.to_string(),
        _ => status.to_string(),
    };

    let icon_name = match custom_icon {
        Some("lightbulb") | None if is_on => "lightbulb_on",
        Some(icon) => icon,
        None => "lightbulb",
    };

    let tone = theme.warm;
    render_toggle_card(
        canvas,
        theme,
        rect,
        tone,
        is_on,
        icon_name,
        &title,
        &subtitle,
        if show_brightness && is_on {
            state.and_then(|s| s.brightness_percent())
        } else {
            None
        },
    );

    targets.push(InteractiveTarget {
        rect,
        action: UiAction::ToggleEntity(entity_id.to_string()),
    });
}

/// Size of the badge when a toggle card stacks it above the title, and whether
/// the card is tall enough to show the status below the title too; `None`
/// keeps the badge beside the text. Narrow cards stack a 60 px badge; tall
/// ones (200 px and up, without a brightness bar) a badge that grows with the
/// card, up to 120 px.
fn stacked_badge(w: f32, h: f32, with_level: bool) -> Option<(f32, bool)> {
    if with_level {
        return None;
    }
    if w >= 180.0 && h >= 200.0 {
        return Some(((w.min(h - 90.0) * 0.5).clamp(60.0, 120.0), true));
    }
    (w < 180.0 && h >= 130.0).then_some((60.0, false))
}

/// Shared body for light and switch cards.
pub(crate) fn render_toggle_card(
    canvas: &mut Canvas,
    theme: &Theme,
    rect: Rect,
    tone: crate::ui::theme::Tone,
    is_on: bool,
    icon: &str,
    title: &str,
    subtitle: &str,
    level_pct: Option<u8>,
) {
    draw_card(canvas, theme, rect, is_on.then_some(tone));
    let badge_tone = if is_on { tone } else { theme.idle };

    // The brightness bar needs a tall card; the toggle and the subtitle drop
    // out as the card gets smaller (the tint still says on or off).
    let level_pct = level_pct.filter(|_| rect.h >= 150.0);

    // Narrow and tall, or just tall: the badge above the title. A tall card
    // gets a larger badge and the status below the title, so a row of them
    // reads at a glance (a checklist of chores, say).
    if let Some((badge, tall)) = stacked_badge(rect.w, rect.h, level_pct.is_some()) {
        // A tall card uses the title size when the title fits, like the row layout
        let title_size = if tall && canvas.measure_text(title, type_scale::TITLE, true).0 <= rect.w - 24.0 {
            type_scale::TITLE
        } else {
            type_scale::LABEL
        };
        let block = badge + 12.0 + if tall { title_size + 8.0 + type_scale::LABEL } else { 26.0 };
        let by = rect.y + (rect.h - block) / 2.0;
        draw_icon_badge(canvas, theme, rect.x + (rect.w - badge) / 2.0, by, badge, icon, badge_tone, is_on);
        canvas.draw_text_fit(
            title,
            rect.x + rect.w / 2.0,
            by + badge + 12.0,
            title_size,
            true,
            theme.text,
            TextAlign::Center,
            rect.w - 24.0,
        );
        if tall {
            canvas.draw_text_fit(
                subtitle,
                rect.x + rect.w / 2.0,
                by + badge + 12.0 + title_size + 8.0,
                type_scale::LABEL,
                theme.bold_labels,
                if is_on { theme.text } else { theme.text_muted },
                TextAlign::Center,
                rect.w - 24.0,
            );
        }
        return;
    }

    let pad = if rect.h < 110.0 { 18.0 } else { PAD };
    let badge = if level_pct.is_some() { 68.0 } else { (rect.h - 28.0).clamp(32.0, 68.0) };
    let bx = rect.x + pad;
    let bar_h = 14.0;
    // With a brightness bar the header sits at the top; otherwise it is centred.
    let by = if level_pct.is_some() { rect.y + PAD } else { rect.y + (rect.h - badge) / 2.0 };
    let tx = bx + badge + if badge < 56.0 { 14.0 } else { 18.0 };

    let toggle_w = if badge < 56.0 { 64.0 } else { 76.0 };
    let with_toggle = rect.x + rect.w - pad - toggle_w - 14.0 - tx >= 90.0;
    let text_right = if with_toggle {
        rect.x + rect.w - pad - toggle_w - 14.0
    } else {
        rect.x + rect.w - pad
    };
    let text_w = text_right - tx;
    if text_w < 40.0 {
        // Too narrow for any text: just the badge, centred
        draw_icon_badge(canvas, theme, rect.x + (rect.w - badge) / 2.0, by, badge, icon, badge_tone, is_on);
        return;
    }
    draw_icon_badge(canvas, theme, bx, by, badge, icon, badge_tone, is_on);
    if with_toggle {
        let toggle_h = toggle_w * 0.56;
        draw_toggle(
            canvas,
            theme,
            rect.x + rect.w - pad - toggle_w,
            by + (badge - toggle_h) / 2.0,
            toggle_w,
            is_on,
            tone,
        );
    }

    // Step down one size before resorting to an ellipsis.
    let title_size = if canvas.measure_text(title, type_scale::TITLE, true).0 <= text_w {
        type_scale::TITLE
    } else {
        24.0
    };
    let with_subtitle = badge >= 52.0;
    let block = title_size + if with_subtitle { 8.0 + type_scale::LABEL } else { 0.0 };
    let ty = by + badge / 2.0 - block / 2.0 - 2.0;
    canvas.draw_text_fit(title, tx, ty, title_size, true, theme.text, TextAlign::Left, text_w);
    if with_subtitle {
        let sub_color = if is_on { theme.text } else { theme.text_muted };
        canvas.draw_text_fit(
            subtitle,
            tx,
            ty + title_size + 8.0,
            type_scale::LABEL,
            theme.bold_labels,
            sub_color,
            TextAlign::Left,
            text_w,
        );
    }

    if let Some(pct) = level_pct {
        let label_w = 72.0;
        let bar_y = rect.y + rect.h - PAD - bar_h - 2.0;
        let bar_w = rect.w - 2.0 * PAD - label_w;
        canvas.draw_progress_bar(bx, bar_y, bar_w, bar_h, bar_h / 2.0, pct as f32 / 100.0, theme.surface, tone.solid);
        canvas.stroke_rounded_rect(bx, bar_y, bar_w, bar_h, bar_h / 2.0, 1.5, tone.solid);
        canvas.draw_text(
            &i18n::tf("meta.percent", &[("value", &pct.to_string())]),
            rect.x + rect.w - PAD,
            bar_y + bar_h / 2.0 - 12.0,
            type_scale::BODY,
            true,
            theme.text,
            TextAlign::Right,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::stacked_badge;

    #[test]
    fn only_narrow_or_tall_cards_stack_the_badge() {
        // The natural size of a switch or light (150 px high) keeps the row layout
        assert_eq!(stacked_badge(336.0, 150.0, false), None);
        assert_eq!(stacked_badge(336.0, 199.0, false), None);
        // Narrow and tall: as before, a 60 px badge without the status
        assert_eq!(stacked_badge(150.0, 140.0, false), Some((60.0, false)));
        // Tall: a larger badge, with the status below the title
        assert_eq!(stacked_badge(336.0, 250.0, false), Some((80.0, true)));
        assert_eq!(stacked_badge(700.0, 600.0, false), Some((120.0, true)));
        // A brightness bar keeps its own layout
        assert_eq!(stacked_badge(336.0, 250.0, true), None);
    }
}
