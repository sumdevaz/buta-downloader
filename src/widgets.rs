use crate::models::ThemeMode;
use egui::{
    emath::Rot2, epaint::RectShape, Align2, Color32, Context, FontFamily, FontId, Id, Painter,
    Pos2, Rect, Response, Rounding, Sense, Shape, Stroke, Ui, Vec2,
};

pub fn lerp_f32(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let [ar, ag, ab, aa] = a.to_srgba_unmultiplied();
    let [br, bg, bb, ba] = b.to_srgba_unmultiplied();
    Color32::from_rgba_unmultiplied(
        lerp_f32(ar as f32, br as f32, t) as u8,
        lerp_f32(ag as f32, bg as f32, t) as u8,
        lerp_f32(ab as f32, bb as f32, t) as u8,
        lerp_f32(aa as f32, ba as f32, t) as u8,
    )
}

#[derive(Debug, Clone, Copy)]
pub struct ThemePalette {
    pub bg_canvas: Color32,
    pub bg_panel: Color32,
    pub bg_panel_alt: Color32,
    pub bg_control: Color32,
    pub bg_control_hover: Color32,
    pub border_subtle: Color32,
    pub border_strong: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub accent_tint: Color32,
    pub accent_border: Color32,
    pub status_active: Color32,
    pub status_ok: Color32,
    pub status_warn: Color32,
    pub status_err: Color32,
}

impl ThemePalette {
    pub fn animated(ctx: &Context, mode: ThemeMode) -> Self {
        let target = if mode == ThemeMode::Light { 1.0 } else { 0.0 };
        let t = ctx.animate_value_with_time(Id::new("buta_theme_blend"), target, 0.24);

        let c = |dark: Color32, light: Color32| lerp_color(dark, light, t);

        Self {
            bg_canvas: c(Color32::from_rgb(14, 16, 21), Color32::from_rgb(241, 244, 249)),
            bg_panel: c(Color32::from_rgb(21, 25, 34), Color32::from_rgb(255, 255, 255)),
            bg_panel_alt: c(Color32::from_rgb(17, 20, 28), Color32::from_rgb(247, 249, 252)),
            bg_control: c(Color32::from_rgb(28, 33, 45), Color32::from_rgb(236, 240, 247)),
            bg_control_hover: c(Color32::from_rgb(37, 43, 58), Color32::from_rgb(225, 231, 242)),
            border_subtle: c(Color32::from_rgb(39, 46, 61), Color32::from_rgb(214, 222, 234)),
            border_strong: c(Color32::from_rgb(56, 65, 85), Color32::from_rgb(184, 195, 213)),
            text_primary: c(Color32::from_rgb(239, 242, 248), Color32::from_rgb(19, 23, 34)),
            text_secondary: c(Color32::from_rgb(163, 173, 194), Color32::from_rgb(68, 78, 98)),
            text_muted: c(Color32::from_rgb(132, 143, 166), Color32::from_rgb(94, 105, 126)),
            accent: c(Color32::from_rgb(217, 78, 40), Color32::from_rgb(200, 65, 27)),
            accent_hover: c(Color32::from_rgb(232, 92, 53), Color32::from_rgb(182, 56, 21)),
            accent_tint: c(
                Color32::from_rgba_unmultiplied(217, 78, 40, 38),
                Color32::from_rgba_unmultiplied(200, 65, 27, 26),
            ),
            accent_border: c(
                Color32::from_rgba_unmultiplied(232, 96, 59, 120),
                Color32::from_rgba_unmultiplied(200, 65, 27, 105),
            ),
            status_active: c(Color32::from_rgb(59, 130, 246), Color32::from_rgb(37, 99, 235)),
            status_ok: c(Color32::from_rgb(34, 197, 94), Color32::from_rgb(21, 128, 61)),
            status_warn: c(Color32::from_rgb(234, 179, 8), Color32::from_rgb(161, 98, 7)),
            status_err: c(Color32::from_rgb(239, 68, 68), Color32::from_rgb(220, 38, 38)),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconKind {
    Download,
    Link,
    Search,
    Paste,
    Eye,
    Video,
    Music,
    Folder,
    Scissors,
    Settings,
    Sun,
    Moon,
    Close,
    Refresh,
    Play,
    External,
    Trash,
    Shield,
    Terminal,
    Globe,
    Check,
    YouTube,
    TikTok,
    Instagram,
    TwitterX,
    SoundCloud,
}

pub fn platform_icon(platform: &str) -> IconKind {
    match platform {
        "youtube" | "youtube_music" => IconKind::YouTube,
        "tiktok" => IconKind::TikTok,
        "instagram" => IconKind::Instagram,
        "twitter" => IconKind::TwitterX,
        "soundcloud" => IconKind::SoundCloud,
        "bandcamp" => IconKind::Music,
        _ => IconKind::Globe,
    }
}

pub fn draw_icon(painter: &Painter, rect: Rect, kind: IconKind, color: Color32, phase: f32) {
    let c = rect.center();
    let s = rect.width().min(rect.height()) * 0.5;
    let stroke = Stroke::new((s * 0.19).clamp(1.35, 2.0), color);

    match kind {
        IconKind::Download => {
            let bob = phase.sin() * (s * 0.12);
            let top = Pos2::new(c.x, c.y - s * 0.68 + bob);
            let tip = Pos2::new(c.x, c.y + s * 0.25 + bob);
            painter.line_segment([top, tip], stroke);
            painter.line_segment([Pos2::new(c.x - s * 0.36, c.y - s * 0.10 + bob), tip], stroke);
            painter.line_segment([Pos2::new(c.x + s * 0.36, c.y - s * 0.10 + bob), tip], stroke);
            let ty = c.y + s * 0.64;
            painter.line_segment([Pos2::new(c.x - s * 0.64, ty - s * 0.24), Pos2::new(c.x - s * 0.64, ty)], stroke);
            painter.line_segment([Pos2::new(c.x - s * 0.64, ty), Pos2::new(c.x + s * 0.64, ty)], stroke);
            painter.line_segment([Pos2::new(c.x + s * 0.64, ty), Pos2::new(c.x + s * 0.64, ty - s * 0.24)], stroke);
        }
        IconKind::Link => {
            let r1 = Rect::from_center_size(Pos2::new(c.x - s * 0.24, c.y + s * 0.20), Vec2::new(s * 0.85, s * 0.52));
            let r2 = Rect::from_center_size(Pos2::new(c.x + s * 0.24, c.y - s * 0.20), Vec2::new(s * 0.85, s * 0.52));
            painter.rect_stroke(r1, Rounding::same(s * 0.26), stroke);
            painter.rect_stroke(r2, Rounding::same(s * 0.26), stroke);
        }
        IconKind::Search => {
            let cc = Pos2::new(c.x - s * 0.12, c.y - s * 0.12);
            let r = s * 0.50;
            painter.circle_stroke(cc, r, stroke);
            painter.line_segment(
                [Pos2::new(cc.x + r * 0.72, cc.y + r * 0.72), Pos2::new(c.x + s * 0.68, c.y + s * 0.68)],
                stroke,
            );
        }
        IconKind::Paste => {
            let body = Rect::from_center_size(Pos2::new(c.x, c.y + s * 0.10), Vec2::new(s * 1.15, s * 1.32));
            painter.rect_stroke(body, Rounding::same(2.0), stroke);
            let clip = Rect::from_center_size(Pos2::new(c.x, c.y - s * 0.56), Vec2::new(s * 0.58, s * 0.28));
            painter.rect_filled(clip, Rounding::same(1.2), color);
        }
        IconKind::Eye => {
            let pts_top: Vec<Pos2> = (-6..=6)
                .map(|i| {
                    let t = i as f32 / 6.0;
                    Pos2::new(c.x + t * s * 0.82, c.y - (1.0 - t * t) * s * 0.46)
                })
                .collect();
            let pts_bot: Vec<Pos2> = (-6..=6)
                .map(|i| {
                    let t = i as f32 / 6.0;
                    Pos2::new(c.x + t * s * 0.82, c.y + (1.0 - t * t) * s * 0.46)
                })
                .collect();
            painter.add(Shape::line(pts_top, stroke));
            painter.add(Shape::line(pts_bot, stroke));
            painter.circle_filled(c, s * 0.21, color);
        }
        IconKind::Video => {
            let body = Rect::from_center_size(Pos2::new(c.x - s * 0.18, c.y), Vec2::new(s * 1.06, s * 0.86));
            painter.rect_stroke(body, Rounding::same(2.0), stroke);
            let p1 = Pos2::new(body.right(), c.y - s * 0.14);
            let p2 = Pos2::new(c.x + s * 0.74, c.y - s * 0.36);
            let p3 = Pos2::new(c.x + s * 0.74, c.y + s * 0.36);
            let p4 = Pos2::new(body.right(), c.y + s * 0.14);
            painter.add(Shape::closed_line(vec![p1, p2, p3, p4], stroke));
        }
        IconKind::Music => {
            let x1 = c.x - s * 0.26;
            let x2 = c.x + s * 0.44;
            painter.line_segment([Pos2::new(x1, c.y + s * 0.42), Pos2::new(x1, c.y - s * 0.48)], stroke);
            painter.line_segment([Pos2::new(x2, c.y + s * 0.28), Pos2::new(x2, c.y - s * 0.62)], stroke);
            painter.line_segment([Pos2::new(x1, c.y - s * 0.48), Pos2::new(x2, c.y - s * 0.62)], stroke);
            painter.circle_filled(Pos2::new(x1 - s * 0.16, c.y + s * 0.44), s * 0.21, color);
            painter.circle_filled(Pos2::new(x2 - s * 0.16, c.y + s * 0.30), s * 0.21, color);
        }
        IconKind::Folder => {
            let pts = vec![
                Pos2::new(c.x - s * 0.72, c.y - s * 0.52),
                Pos2::new(c.x - s * 0.18, c.y - s * 0.52),
                Pos2::new(c.x + s * 0.02, c.y - s * 0.30),
                Pos2::new(c.x + s * 0.72, c.y - s * 0.30),
                Pos2::new(c.x + s * 0.72, c.y + s * 0.56),
                Pos2::new(c.x - s * 0.72, c.y + s * 0.56),
            ];
            painter.add(Shape::closed_line(pts, stroke));
        }
        IconKind::Scissors => {
            let l1 = Pos2::new(c.x - s * 0.45, c.y - s * 0.42);
            let l2 = Pos2::new(c.x - s * 0.45, c.y + s * 0.42);
            painter.circle_stroke(l1, s * 0.23, stroke);
            painter.circle_stroke(l2, s * 0.23, stroke);
            painter.line_segment([Pos2::new(c.x - s * 0.25, c.y - s * 0.26), Pos2::new(c.x + s * 0.66, c.y + s * 0.52)], stroke);
            painter.line_segment([Pos2::new(c.x - s * 0.25, c.y + s * 0.26), Pos2::new(c.x + s * 0.66, c.y - s * 0.52)], stroke);
        }
        IconKind::Settings => {
            painter.circle_stroke(c, s * 0.32, stroke);
            for i in 0..8 {
                let ang = phase + (i as f32) * std::f32::consts::TAU / 8.0;
                let dir = Vec2::angled(ang);
                painter.line_segment([c + dir * (s * 0.44), c + dir * (s * 0.70)], stroke);
            }
        }
        IconKind::Sun => {
            painter.circle_stroke(c, s * 0.33, stroke);
            for i in 0..8 {
                let ang = phase + (i as f32) * std::f32::consts::TAU / 8.0;
                let dir = Vec2::angled(ang);
                painter.line_segment([c + dir * (s * 0.52), c + dir * (s * 0.74)], stroke);
            }
        }
        IconKind::Moon => {
            let arc: Vec<Pos2> = (0..=12)
                .map(|i| {
                    let a = 0.75 + (i as f32 / 12.0) * 4.35;
                    c + Vec2::angled(a) * (s * 0.56)
                })
                .collect();
            painter.add(Shape::line(arc, stroke));
        }
        IconKind::Close => {
            let d = s * 0.50;
            painter.line_segment([Pos2::new(c.x - d, c.y - d), Pos2::new(c.x + d, c.y + d)], stroke);
            painter.line_segment([Pos2::new(c.x + d, c.y - d), Pos2::new(c.x - d, c.y + d)], stroke);
        }
        IconKind::Refresh => {
            let rot = Rot2::from_angle(phase);
            for base_start in [0.25_f32, std::f32::consts::PI + 0.25] {
                let pts: Vec<Pos2> = (0..=10)
                    .map(|i| {
                        let a = base_start + (i as f32 / 10.0) * 2.15;
                        c + rot * (Vec2::angled(a) * (s * 0.58))
                    })
                    .collect();
                if let Some(&tip) = pts.last() {
                    let head1 = tip + rot * (Vec2::angled(base_start + 2.15 + 2.4) * (s * 0.26));
                    let head2 = tip + rot * (Vec2::angled(base_start + 2.15 - 0.8) * (s * 0.26));
                    painter.line_segment([tip, head1], stroke);
                    painter.line_segment([tip, head2], stroke);
                }
                painter.add(Shape::line(pts, stroke));
            }
        }
        IconKind::Play => {
            let pts = vec![
                Pos2::new(c.x - s * 0.36, c.y - s * 0.52),
                Pos2::new(c.x + s * 0.56, c.y),
                Pos2::new(c.x - s * 0.36, c.y + s * 0.52),
            ];
            painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        IconKind::External => {
            let bx = Rect::from_center_size(Pos2::new(c.x - s * 0.10, c.y + s * 0.10), Vec2::splat(s * 1.05));
            painter.line_segment([bx.left_top(), bx.left_bottom()], stroke);
            painter.line_segment([bx.left_bottom(), bx.right_bottom()], stroke);
            painter.line_segment([Pos2::new(c.x, c.y), Pos2::new(c.x + s * 0.64, c.y - s * 0.64)], stroke);
            painter.line_segment([Pos2::new(c.x + s * 0.20, c.y - s * 0.64), Pos2::new(c.x + s * 0.64, c.y - s * 0.64)], stroke);
            painter.line_segment([Pos2::new(c.x + s * 0.64, c.y - s * 0.64), Pos2::new(c.x + s * 0.64, c.y - s * 0.20)], stroke);
        }
        IconKind::Trash => {
            painter.line_segment([Pos2::new(c.x - s * 0.62, c.y - s * 0.42), Pos2::new(c.x + s * 0.62, c.y - s * 0.42)], stroke);
            let body = Rect::from_min_max(Pos2::new(c.x - s * 0.46, c.y - s * 0.42), Pos2::new(c.x + s * 0.46, c.y + s * 0.64));
            painter.rect_stroke(body, Rounding::same(2.0), stroke);
            painter.line_segment([Pos2::new(c.x - s * 0.22, c.y - s * 0.62), Pos2::new(c.x + s * 0.22, c.y - s * 0.62)], stroke);
        }
        IconKind::Shield => {
            let pts = vec![
                Pos2::new(c.x, c.y - s * 0.68),
                Pos2::new(c.x + s * 0.58, c.y - s * 0.44),
                Pos2::new(c.x + s * 0.50, c.y + s * 0.18),
                Pos2::new(c.x, c.y + s * 0.70),
                Pos2::new(c.x - s * 0.50, c.y + s * 0.18),
                Pos2::new(c.x - s * 0.58, c.y - s * 0.44),
            ];
            painter.add(Shape::closed_line(pts, stroke));
        }
        IconKind::Terminal => {
            painter.line_segment([Pos2::new(c.x - s * 0.60, c.y - s * 0.36), Pos2::new(c.x - s * 0.14, c.y + s * 0.04)], stroke);
            painter.line_segment([Pos2::new(c.x - s * 0.14, c.y + s * 0.04), Pos2::new(c.x - s * 0.60, c.y + s * 0.44)], stroke);
            painter.line_segment([Pos2::new(c.x + s * 0.04, c.y + s * 0.44), Pos2::new(c.x + s * 0.62, c.y + s * 0.44)], stroke);
        }
        IconKind::Globe => {
            painter.circle_stroke(c, s * 0.64, stroke);
            painter.line_segment([Pos2::new(c.x - s * 0.64, c.y), Pos2::new(c.x + s * 0.64, c.y)], stroke);
            let oval = Rect::from_center_size(c, Vec2::new(s * 0.64, s * 1.26));
            painter.rect_stroke(oval, Rounding::same(s * 0.34), stroke);
        }
        IconKind::Check => {
            let p1 = Pos2::new(c.x - s * 0.52, c.y + s * 0.04);
            let p2 = Pos2::new(c.x - s * 0.12, c.y + s * 0.44);
            let p3 = Pos2::new(c.x + s * 0.56, c.y - s * 0.38);
            painter.add(Shape::line(vec![p1, p2, p3], Stroke::new(stroke.width * 1.15, color)));
        }
        IconKind::YouTube => {
            let box_r = Rect::from_center_size(c, Vec2::new(s * 1.44, s * 1.02));
            painter.rect_filled(box_r, Rounding::same(3.0), color);
            let tri = vec![
                Pos2::new(c.x - s * 0.18, c.y - s * 0.25),
                Pos2::new(c.x + s * 0.28, c.y),
                Pos2::new(c.x - s * 0.18, c.y + s * 0.25),
            ];
            painter.add(Shape::convex_polygon(tri, Color32::from_rgb(20, 22, 28), Stroke::NONE));
        }
        IconKind::TikTok => {
            let stem_x = c.x + s * 0.08;
            painter.line_segment([Pos2::new(stem_x, c.y - s * 0.62), Pos2::new(stem_x, c.y + s * 0.34)], stroke);
            painter.circle_stroke(Pos2::new(c.x - s * 0.18, c.y + s * 0.36), s * 0.26, stroke);
            painter.line_segment([Pos2::new(stem_x, c.y - s * 0.56), Pos2::new(c.x + s * 0.52, c.y - s * 0.28)], stroke);
        }
        IconKind::Instagram => {
            let r = Rect::from_center_size(c, Vec2::splat(s * 1.28));
            painter.rect_stroke(r, Rounding::same(4.0), stroke);
            painter.circle_stroke(c, s * 0.30, stroke);
            painter.circle_filled(Pos2::new(c.x + s * 0.38, c.y - s * 0.38), s * 0.09, color);
        }
        IconKind::TwitterX => {
            let d = s * 0.56;
            painter.line_segment([Pos2::new(c.x - d, c.y - d), Pos2::new(c.x + d, c.y + d)], stroke);
            painter.line_segment([Pos2::new(c.x + d, c.y - d), Pos2::new(c.x - d, c.y + d)], stroke);
        }
        IconKind::SoundCloud => {
            for (i, h) in [0.35_f32, 0.58, 0.48, 0.72, 0.62, 0.42].into_iter().enumerate() {
                let bx = c.x - s * 0.56 + (i as f32) * (s * 0.22);
                painter.line_segment([Pos2::new(bx, c.y + s * 0.38), Pos2::new(bx, c.y + s * 0.38 - s * h * 1.2)], stroke);
            }
        }
    }
}

pub fn sliding_segmented(
    ui: &mut Ui,
    id_salt: &str,
    items: &[(Option<IconKind>, &str)],
    selected: usize,
    pal: &ThemePalette,
    height: f32,
) -> usize {
    let seg_id = ui.make_persistent_id(id_salt);
    let font = FontId::new(13.0, FontFamily::Name("semibold".into()));

    let pad_x = 12.5;
    let icon_space = 19.0;
    let mut widths = Vec::with_capacity(items.len());
    for (icon, label) in items {
        let galley = ui.painter().layout_no_wrap((*label).to_string(), font.clone(), pal.text_primary);
        let extra = if icon.is_some() { icon_space } else { 0.0 };
        widths.push(galley.size().x + extra + pad_x * 2.0);
    }

    let inner_pad = 3.0;
    let gap = 3.0;
    let total_w: f32 = widths.iter().sum::<f32>() + gap * (items.len().saturating_sub(1) as f32) + inner_pad * 2.0;
    let (outer_rect, _) = ui.allocate_exact_size(Vec2::new(total_w, height), Sense::hover());

    ui.painter().rect(
        outer_rect,
        Rounding::same(9.0),
        pal.bg_panel_alt,
        Stroke::new(1.0_f32, pal.border_subtle),
    );

    let mut x_cursor = outer_rect.left() + inner_pad;
    let mut item_rects = Vec::with_capacity(items.len());
    for &w in &widths {
        let r = Rect::from_min_size(Pos2::new(x_cursor, outer_rect.top() + inner_pad), Vec2::new(w, height - inner_pad * 2.0));
        item_rects.push(r);
        x_cursor += w + gap;
    }

    let sel = selected.min(item_rects.len().saturating_sub(1));
    let target_r = item_rects[sel];

    let anim_x = ui.ctx().animate_value_with_time(seg_id.with("x"), target_r.left(), 0.17);
    let anim_w = ui.ctx().animate_value_with_time(seg_id.with("w"), target_r.width(), 0.17);
    let pill_rect = Rect::from_min_size(Pos2::new(anim_x, target_r.top()), Vec2::new(anim_w, target_r.height()));

    ui.painter().add(RectShape::new(
        pill_rect,
        Rounding::same(7.0),
        pal.bg_control,
        Stroke::new(1.0_f32, pal.border_strong),
    ));

    let mut new_selected = sel;
    for (idx, ((icon, label), r)) in items.iter().zip(item_rects.iter()).enumerate() {
        let resp = ui.interact(*r, seg_id.with(idx), Sense::click());
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if resp.clicked() {
            new_selected = idx;
        }
        let hover_t = ui.ctx().animate_bool_with_time(seg_id.with(("hov", idx)), resp.hovered(), 0.14);
        let active_t = ui.ctx().animate_bool_with_time(seg_id.with(("act", idx)), idx == sel, 0.17);
        let fg = lerp_color(
            lerp_color(pal.text_secondary, pal.text_primary, hover_t * 0.7),
            pal.text_primary,
            active_t,
        );

        let mut text_x = r.center().x;
        if let Some(ic) = icon {
            let galley = ui.painter().layout_no_wrap((*label).to_string(), font.clone(), fg);
            let content_w = 15.0 + 6.0 + galley.size().x;
            let start_x = r.center().x - content_w * 0.5;
            let ic_rect = Rect::from_center_size(Pos2::new(start_x + 7.5, r.center().y), Vec2::splat(15.0));
            draw_icon(ui.painter(), ic_rect, *ic, fg, 0.0);
            text_x = start_x + 15.0 + 6.0 + galley.size().x * 0.5;
        }
        ui.painter().text(
            Pos2::new(text_x, r.center().y),
            Align2::CENTER_CENTER,
            *label,
            font.clone(),
            fg,
        );
    }

    new_selected
}

pub fn primary_cta_button(
    ui: &mut Ui,
    id_salt: &str,
    icon: IconKind,
    label: &str,
    pal: &ThemePalette,
    enabled: bool,
) -> Response {
    let btn_id = ui.make_persistent_id(id_salt);
    let font = FontId::new(14.0, FontFamily::Name("semibold".into()));
    let galley = ui.painter().layout_no_wrap(label.to_string(), font.clone(), Color32::WHITE);
    let size = Vec2::new(galley.size().x + 52.0, 42.0);
    let (rect, resp) = ui.allocate_exact_size(size, if enabled { Sense::click() } else { Sense::hover() });

    if enabled && resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    let hov = ui.ctx().animate_bool_with_time(btn_id.with("hov"), enabled && resp.hovered(), 0.15);
    let down = ui.ctx().animate_bool_with_time(btn_id.with("down"), enabled && resp.is_pointer_button_down_on(), 0.08);

    let y_off = -hov * 1.2 + down * 1.5;
    let draw_rect = rect.translate(Vec2::new(0.0, y_off));

    if enabled {
        let shadow_alpha = (50.0 + hov * 45.0) as u8;
        let shadow_rect = draw_rect.translate(Vec2::new(0.0, 4.0 + hov * 2.0)).expand(1.0);
        ui.painter().rect_filled(
            shadow_rect,
            Rounding::same(10.0),
            Color32::from_rgba_unmultiplied(217, 78, 40, shadow_alpha),
        );
    }

    let bg = if !enabled {
        pal.bg_control
    } else {
        lerp_color(pal.accent, pal.accent_hover, hov)
    };
    let fg = if enabled { Color32::WHITE } else { pal.text_muted };

    ui.painter().rect_filled(draw_rect, Rounding::same(9.0), bg);

    let time = ui.input(|i| i.time as f32);
    if hov > 0.05 {
        ui.ctx().request_repaint();
    }
    let phase = if hov > 0.05 { time * 5.0 } else { 0.0 };

    let content_w = 18.0 + 8.0 + galley.size().x;
    let start_x = draw_rect.center().x - content_w * 0.5;
    let ic_rect = Rect::from_center_size(Pos2::new(start_x + 9.0, draw_rect.center().y), Vec2::splat(17.0));
    draw_icon(ui.painter(), ic_rect, icon, fg, phase);

    ui.painter().text(
        Pos2::new(start_x + 18.0 + 8.0, draw_rect.center().y),
        Align2::LEFT_CENTER,
        label,
        font,
        fg,
    );

    resp
}

pub fn icon_button(
    ui: &mut Ui,
    id_salt: &str,
    icon: Option<IconKind>,
    label: &str,
    pal: &ThemePalette,
    height: f32,
    spinning: bool,
) -> Response {
    let bid = ui.make_persistent_id(id_salt);
    let font = FontId::new(12.8, FontFamily::Name("semibold".into()));
    let has_label = !label.is_empty();
    let galley = if has_label {
        Some(ui.painter().layout_no_wrap(label.to_string(), font.clone(), pal.text_primary))
    } else {
        None
    };

    let w = match (icon.is_some(), &galley) {
        (true, Some(g)) => g.size().x + 40.0,
        (true, None) => height + 2.0,
        (false, Some(g)) => g.size().x + 22.0,
        (false, None) => height,
    };

    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, height), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    let hov = ui.ctx().animate_bool_with_time(bid.with("h"), resp.hovered(), 0.14);
    let bg = lerp_color(pal.bg_control, pal.bg_control_hover, hov);
    let border = lerp_color(pal.border_subtle, pal.border_strong, hov);

    ui.painter().rect(rect, Rounding::same(7.0), bg, Stroke::new(1.0_f32, border));

    let time = ui.input(|i| i.time as f32);
    let phase = if spinning {
        ui.ctx().request_repaint();
        time * 4.5
    } else if icon == Some(IconKind::Settings) {
        hov * 0.78
    } else {
        0.0
    };

    match (icon, galley) {
        (Some(ic), Some(g)) => {
            let cw = 15.0 + 6.0 + g.size().x;
            let sx = rect.center().x - cw * 0.5;
            let ir = Rect::from_center_size(Pos2::new(sx + 7.5, rect.center().y), Vec2::splat(15.0));
            draw_icon(ui.painter(), ir, ic, pal.text_primary, phase);
            ui.painter().text(
                Pos2::new(sx + 15.0 + 6.0, rect.center().y),
                Align2::LEFT_CENTER,
                label,
                font,
                pal.text_primary,
            );
        }
        (Some(ic), None) => {
            let ir = Rect::from_center_size(rect.center(), Vec2::splat(16.0));
            draw_icon(ui.painter(), ir, ic, pal.text_primary, phase);
        }
        (None, Some(_)) => {
            ui.painter().text(rect.center(), Align2::CENTER_CENTER, label, font, pal.text_primary);
        }
        (None, None) => {}
    }

    resp
}

pub fn animated_check_tile(
    ui: &mut Ui,
    id_salt: &str,
    checked: &mut bool,
    label: &str,
    pal: &ThemePalette,
    enabled: bool,
    width: f32,
) -> bool {
    let cid = ui.make_persistent_id(id_salt);
    let (rect, resp) = ui.allocate_exact_size(
        Vec2::new(width, 38.0),
        if enabled { Sense::click() } else { Sense::hover() },
    );

    let mut changed = false;
    if enabled && resp.clicked() {
        *checked = !*checked;
        changed = true;
    }
    if enabled && resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    let chk_t = ui.ctx().animate_bool_with_time(cid.with("chk"), *checked && enabled, 0.16);
    let hov_t = ui.ctx().animate_bool_with_time(cid.with("hov"), resp.hovered() && enabled, 0.14);

    let checked_bg = lerp_color(pal.bg_panel_alt, pal.accent, 0.12);
    let bg = lerp_color(
        lerp_color(pal.bg_panel_alt, pal.bg_control, hov_t * 0.5),
        checked_bg,
        chk_t,
    );
    let border = lerp_color(
        lerp_color(pal.border_subtle, pal.border_strong, hov_t),
        pal.accent_border,
        chk_t,
    );

    ui.painter().rect(rect, Rounding::same(7.0), bg, Stroke::new(1.0_f32, border));

    let box_r = Rect::from_center_size(Pos2::new(rect.left() + 19.0, rect.center().y), Vec2::splat(16.0));
    let box_bg = lerp_color(pal.bg_control, pal.accent, chk_t);
    let box_bd = lerp_color(pal.border_strong, pal.accent, chk_t);
    ui.painter().rect(box_r, Rounding::same(4.0), box_bg, Stroke::new(1.0_f32, box_bd));

    if chk_t > 0.15 {
        let alpha = (chk_t * 255.0) as u8;
        draw_icon(
            ui.painter(),
            box_r.shrink(2.0),
            IconKind::Check,
            Color32::from_rgba_unmultiplied(255, 255, 255, alpha),
            0.0,
        );
    }

    let text_col = if enabled { pal.text_primary } else { pal.text_muted };
    ui.painter().text(
        Pos2::new(box_r.right() + 9.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::new(12.8, FontFamily::Proportional),
        text_col,
    );

    changed
}

pub fn liquid_progress_bar(
    ui: &mut Ui,
    displayed_pct: f32,
    is_active: bool,
    is_done: bool,
    pal: &ThemePalette,
) {
    let desired = Vec2::new(ui.available_width(), 7.0);
    let (rect, _) = ui.allocate_exact_size(desired, Sense::hover());

    ui.painter().rect_filled(rect, Rounding::same(99.0), pal.bg_control);

    let frac = (displayed_pct / 100.0).clamp(0.0, 1.0);
    if frac > 0.005 || is_active {
        let fill_w = (rect.width() * frac).max(if is_active { 16.0 } else { 0.0 }).min(rect.width());
        let fill_rect = Rect::from_min_size(rect.min, Vec2::new(fill_w, rect.height()));
        let base_col = if is_done { pal.status_ok } else { pal.accent };
        ui.painter().rect_filled(fill_rect, Rounding::same(99.0), base_col);

        if is_active && fill_w > 18.0 {
            ui.ctx().request_repaint();
            let t = ui.input(|i| i.time as f32);
            let cycle = (t * 0.95).fract();
            let sheen_x = lerp_f32(fill_rect.left() - 24.0, fill_rect.right() + 24.0, cycle);
            let sheen_rect = Rect::from_center_size(
                Pos2::new(sheen_x, fill_rect.center().y),
                Vec2::new(34.0, fill_rect.height()),
            )
            .intersect(fill_rect);
            if sheen_rect.is_positive() {
                ui.painter().rect_filled(
                    sheen_rect,
                    Rounding::same(99.0),
                    Color32::from_rgba_unmultiplied(255, 255, 255, 80),
                );
            }
        }
    }
}

pub fn draw_mini_equalizer(ui: &mut Ui, color: Color32) {
    ui.ctx().request_repaint();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(20.0, 14.0), Sense::hover());
    let t = ui.input(|i| i.time as f32);
    for idx in 0..5 {
        let wave = ((t * 7.2 + idx as f32 * 1.05).sin() * 0.5 + 0.5).clamp(0.18, 1.0);
        let h = rect.height() * wave;
        let bx = rect.left() + idx as f32 * 4.0;
        let bar = Rect::from_min_max(
            Pos2::new(bx, rect.bottom() - h),
            Pos2::new(bx + 2.4, rect.bottom()),
        );
        ui.painter().rect_filled(bar, Rounding::same(1.0), color);
    }
}

pub fn draw_skeleton_card(ui: &mut Ui, pal: &ThemePalette) {
    ui.ctx().request_repaint();
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 102.0), Sense::hover());
    ui.painter().rect(
        rect,
        Rounding::same(10.0),
        pal.bg_panel_alt,
        Stroke::new(1.0_f32, pal.border_subtle),
    );

    let t = ui.input(|i| i.time as f32);
    let pulse = (t * 3.8).sin() * 0.5 + 0.5;
    let skel_col = lerp_color(pal.bg_control, pal.bg_control_hover, pulse);

    let thumb = Rect::from_min_size(Pos2::new(rect.left() + 12.0, rect.top() + 12.0), Vec2::new(138.0, 78.0));
    ui.painter().rect_filled(thumb, Rounding::same(7.0), skel_col);

    let x0 = thumb.right() + 14.0;
    let rw = (rect.right() - x0 - 16.0).max(60.0);
    let l1 = Rect::from_min_size(Pos2::new(x0, rect.top() + 20.0), Vec2::new(rw * 0.82, 16.0));
    let l2 = Rect::from_min_size(Pos2::new(x0, rect.top() + 46.0), Vec2::new(rw * 0.52, 12.0));
    let l3 = Rect::from_min_size(Pos2::new(x0, rect.top() + 68.0), Vec2::new(rw * 0.32, 12.0));
    ui.painter().rect_filled(l1, Rounding::same(4.0), skel_col);
    ui.painter().rect_filled(l2, Rounding::same(4.0), skel_col);
    ui.painter().rect_filled(l3, Rounding::same(4.0), skel_col);
}
