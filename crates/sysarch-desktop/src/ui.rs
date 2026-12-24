use eframe::egui::{self, Color32, CornerRadius, FontId, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Vec2};
use sysarch_core::theme::ThemeDef;
use chrono::Datelike;

#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: Color32,
    pub surface: Color32,
    pub surface2: Color32,
    pub border: Color32,
    pub text: Color32,
    pub text_muted: Color32,
    pub accent: Color32,
    pub accent2: Color32,
    pub green: Color32,
    pub danger: Color32,
    pub graph: [Color32; 5],
}

impl Palette {
    pub fn from_theme(t: &ThemeDef) -> Self {
        let c = |a: [u8;3]| Color32::from_rgb(a[0], a[1], a[2]);
        Self {
            bg: c(t.bg), surface: c(t.surface), surface2: c(t.surface2), border: c(t.border),
            text: c(t.text), text_muted: c(t.text_muted), accent: c(t.accent), accent2: c(t.accent2),
            green: c(t.green), danger: c(t.danger),
            graph: [c(t.graph[0]), c(t.graph[1]), c(t.graph[2]), c(t.graph[3]), c(t.graph[4])],
        }
    }
}

pub fn apply_theme(ctx: &egui::Context, p: Palette) {
    let mut style = (*ctx.style()).clone();
    let v = &mut style.visuals;
    v.override_text_color = Some(p.text);
    v.panel_fill = p.bg;
    v.window_fill = p.surface;
    v.extreme_bg_color = p.surface2;
    v.faint_bg_color = p.surface2;
    v.code_bg_color = p.surface2;
    v.hyperlink_color = p.accent;
    v.warn_fg_color = p.accent2;
    v.error_fg_color = p.danger;

    let stroke = Stroke::new(1.0, p.border);
    v.widgets.noninteractive.bg_fill = p.surface;
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, p.text);
    v.widgets.noninteractive.bg_stroke = stroke;
    v.widgets.noninteractive.corner_radius = CornerRadius::same(8);

    v.widgets.inactive.bg_fill = p.surface2;
    v.widgets.inactive.fg_stroke = Stroke::new(1.0, p.text);
    v.widgets.inactive.bg_stroke = stroke;
    v.widgets.inactive.corner_radius = CornerRadius::same(8);

    v.widgets.hovered.bg_fill = p.surface2;
    v.widgets.hovered.fg_stroke = Stroke::new(1.0, p.text);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, p.accent);
    v.widgets.hovered.corner_radius = CornerRadius::same(8);

    v.widgets.active.bg_fill = p.accent;
    v.widgets.active.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    v.widgets.active.bg_stroke = Stroke::new(1.0, p.accent);
    v.widgets.active.corner_radius = CornerRadius::same(8);

    v.widgets.open.bg_fill = p.surface2;
    v.widgets.open.fg_stroke = Stroke::new(1.0, p.text);
    v.widgets.open.bg_stroke = stroke;
    v.widgets.open.corner_radius = CornerRadius::same(8);

    v.selection.bg_fill = p.accent.linear_multiply(0.35);
    v.selection.stroke = Stroke::new(1.0, p.accent);

    v.window_stroke = stroke;
    v.window_corner_radius = CornerRadius::same(12);
    // popup/menu rounding
    v.menu_corner_radius = CornerRadius::same(8);

    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    style.spacing.button_padding = Vec2::new(10.0, 6.0);
    style.spacing.window_margin = egui::Margin::same(12);
    ctx.set_style(style);

    let mut visuals = ctx.style().visuals.clone();
    visuals.panel_fill = p.bg;
    ctx.set_visuals(visuals);
}

pub fn card_frame(p: Palette) -> egui::Frame {
    egui::Frame::none()
        .fill(p.surface)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::same(14))
}

pub fn soft_frame(p: Palette) -> egui::Frame {
    egui::Frame::none()
        .fill(p.surface2)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(egui::Margin::same(10))
}

pub fn badge(ui: &mut egui::Ui, text: &str, bg: Color32, fg: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(text.len() as f32 * 7.5 + 16.0, 22.0), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(11), bg);
    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, text, FontId::proportional(11.5), fg);
}

pub fn pill_button(ui: &mut egui::Ui, text: &str, active: bool, p: Palette) -> egui::Response {
    let desired = Vec2::new(ui.available_width().min((text.len() as f32 * 8.0 + 28.0).max(90.0)), 30.0);
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());
    let bg = if active { p.accent.linear_multiply(0.25) } else if resp.hovered() { p.surface2 } else { Color32::TRANSPARENT };
    let border = if active { p.accent } else { p.border };
    ui.painter().rect_filled(rect, CornerRadius::same(15), bg);
    ui.painter().rect_stroke(rect, CornerRadius::same(15), Stroke::new(1.0, border), StrokeKind::Inside);
    let fg = if active { p.accent2 } else { p.text };
    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, text, FontId::proportional(13.0), fg);
    resp
}

pub fn section_title(ui: &mut egui::Ui, text: &str, p: Palette) {
    ui.label(RichText::new(text).size(16.0).color(p.text).strong());
}

pub fn muted(ui: &mut egui::Ui, text: &str, p: Palette) {
    ui.label(RichText::new(text).size(12.5).color(p.text_muted));
}

pub fn _icon_for_tab(tab: Tab) -> &'static str {
    // simple vector-ish glyph labels drawn via painter; we return a short symbol
    match tab {
        Tab::Inicio => "⌂",
        Tab::Notas => "✎",
        Tab::Projetos => "◔",
        Tab::Diario => "☰",
        Tab::Estudio => "◧",
        Tab::Explorar => "◎",
        Tab::Mapa => "⬡",
        Tab::Temas => "◐",
        Tab::Assistente => "◈",
        Tab::Recap => "▤",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Inicio,
    Notas,
    Projetos,
    Diario,
    Estudio,
    Explorar,
    Mapa,
    Temas,
    Assistente,
    Recap,
}

impl Tab {
    pub fn all() -> &'static [Tab] {
        &[Tab::Inicio, Tab::Notas, Tab::Projetos, Tab::Diario, Tab::Estudio, Tab::Explorar, Tab::Mapa, Tab::Temas, Tab::Assistente, Tab::Recap]
    }
    pub fn label(&self) -> &'static str {
        match self {
            Tab::Inicio => "Inicio",
            Tab::Notas => "Notas",
            Tab::Projetos => "Projetos",
            Tab::Diario => "Diario",
            Tab::Estudio => "Estudio",
            Tab::Explorar => "Explorar",
            Tab::Mapa => "Mapa",
            Tab::Temas => "Temas",
            Tab::Assistente => "Assistente",
            Tab::Recap => "Recap",
        }
    }
}

pub fn draw_nav_icon(ui: &mut egui::Ui, rect: Rect, tab: Tab, color: Color32) {
    let p = ui.painter();
    let c = rect.center();
    let s = rect.width().min(rect.height()) * 0.32;
    let stroke = Stroke::new(1.6, color);
    match tab {
        Tab::Inicio => { // house
            let pts = vec![Pos2::new(c.x, c.y-s), Pos2::new(c.x+s, c.y), Pos2::new(c.x+s*0.6, c.y), Pos2::new(c.x+s*0.6, c.y+s), Pos2::new(c.x-s*0.6, c.y+s), Pos2::new(c.x-s*0.6, c.y), Pos2::new(c.x-s, c.y)];
            p.add(egui::Shape::closed_line(pts, stroke));
        }
        Tab::Notas => { // document
            let r = Rect::from_center_size(c, Vec2::new(s*1.4, s*1.8));
            p.rect_stroke(r, CornerRadius::same(2), stroke, StrokeKind::Inside);
            p.line_segment([Pos2::new(r.left()+4.0, c.y-3.0), Pos2::new(r.right()-4.0, c.y-3.0)], stroke);
            p.line_segment([Pos2::new(r.left()+4.0, c.y+3.0), Pos2::new(r.right()-6.0, c.y+3.0)], stroke);
        }
        Tab::Projetos => { // branch/circle
            p.circle_stroke(Pos2::new(c.x-s*0.4, c.y-s*0.4), 2.5, stroke);
            p.circle_stroke(Pos2::new(c.x-s*0.4, c.y+s*0.5), 2.5, stroke);
            p.circle_stroke(Pos2::new(c.x+s*0.5, c.y-s*0.1), 2.5, stroke);
            p.line_segment([Pos2::new(c.x-s*0.4, c.y-s*0.15), Pos2::new(c.x-s*0.4, c.y+s*0.25)], stroke);
            p.line_segment([Pos2::new(c.x-s*0.2, c.y-s*0.3), Pos2::new(c.x+s*0.25, c.y-s*0.1)], stroke);
        }
        Tab::Diario => { // book/list
            let r = Rect::from_center_size(c, Vec2::new(s*1.6, s*1.8));
            p.rect_stroke(r, CornerRadius::same(2), stroke, StrokeKind::Inside);
            p.line_segment([Pos2::new(c.x-2.0, r.top()+2.0), Pos2::new(c.x-2.0, r.bottom()-2.0)], stroke);
        }
        Tab::Estudio => { // palette/canvas
            let r = Rect::from_center_size(c, Vec2::new(s*1.8, s*1.4));
            p.rect_stroke(r, CornerRadius::same(2), stroke, StrokeKind::Inside);
            p.circle_filled(Pos2::new(c.x-s*0.3, c.y), 2.0, color);
            p.circle_filled(Pos2::new(c.x+0.2, c.y-s*0.15), 2.0, color);
        }
        Tab::Explorar => { // compass
            p.circle_stroke(c, s*0.9, stroke);
            let pts = vec![Pos2::new(c.x, c.y-s*0.5), Pos2::new(c.x+s*0.2, c.y), Pos2::new(c.x, c.y+s*0.5), Pos2::new(c.x-s*0.2, c.y)];
            p.add(egui::Shape::closed_line(pts, stroke));
        }
        Tab::Mapa => { // graph nodes
            p.circle_stroke(Pos2::new(c.x-s*0.6, c.y-s*0.2), 2.8, stroke);
            p.circle_stroke(Pos2::new(c.x+s*0.6, c.y-s*0.4), 2.8, stroke);
            p.circle_stroke(Pos2::new(c.x, c.y+s*0.6), 2.8, stroke);
            p.line_segment([Pos2::new(c.x-s*0.35, c.y-s*0.1), Pos2::new(c.x-s*0.05, c.y+s*0.35)], stroke);
            p.line_segment([Pos2::new(c.x+s*0.35, c.y-s*0.3), Pos2::new(c.x+0.05, c.y+s*0.35)], stroke);
            p.line_segment([Pos2::new(c.x-s*0.3, c.y-s*0.2), Pos2::new(c.x+s*0.3, c.y-s*0.35)], stroke);
        }
        Tab::Temas => { // half moon
            p.circle_stroke(c, s*0.8, stroke);
            p.circle_filled(Pos2::new(c.x+s*0.2, c.y), s*0.45, color);
        }
        Tab::Assistente => { // spark/chat
            let r = Rect::from_center_size(c, Vec2::new(s*1.8, s*1.3));
            p.rect_stroke(r, CornerRadius::same(4), stroke, StrokeKind::Inside);
            p.line_segment([Pos2::new(r.left()+4.0, c.y-2.0), Pos2::new(r.right()-6.0, c.y-2.0)], stroke);
            p.line_segment([Pos2::new(r.left()+4.0, c.y+3.0), Pos2::new(c.x, c.y+3.0)], stroke);
        }
        Tab::Recap => { // bars
            let base = c.y + s*0.7;
            for (i, h) in [0.5, 1.1, 0.8, 1.4].iter().enumerate() {
                let x = c.x - s*0.75 + i as f32 * s*0.5;
                let r = Rect::from_min_max(Pos2::new(x, base - s*h), Pos2::new(x + s*0.3, base));
                p.rect_filled(r, CornerRadius::same(1), color);
            }
        }
    }
}

pub fn paint_contribution_graph(ui: &mut egui::Ui, days: &std::collections::HashMap<String, i64>, year: i32, p: Palette) {
    let cell = 11.0;
    let gap = 3.0;
    let weeks = 53;
    let height = 7.0 * (cell + gap) + 20.0;
    let width = weeks as f32 * (cell + gap) + 30.0;
    let (rect, _resp) = ui.allocate_exact_size(Vec2::new(width.max(200.0), height), Sense::hover());
    let painter = ui.painter_at(rect);

    // labels
    let days_lbl = ["", "Seg", "", "Qua", "", "Sex", ""];
    for (i, lbl) in days_lbl.iter().enumerate() {
        if !lbl.is_empty() {
            painter.text(Pos2::new(rect.left(), rect.top() + 18.0 + i as f32 * (cell+gap)), egui::Align2::LEFT_TOP, *lbl, FontId::proportional(9.0), p.text_muted);
        }
    }

    // find first day of year weekday offset (Mon=0 based grid like GitHub columns by week)
    let first = chrono::NaiveDate::from_ymd_opt(year, 1, 1).unwrap();
    // GitHub graph starts on Sunday; compute offset
    let first_weekday = first.weekday().num_days_from_sunday() as i64; // 0=Sun
    let mut col = 0i64;
    let mut row = first_weekday;
    let mut d = first;
    let end = chrono::NaiveDate::from_ymd_opt(year, 12, 31).unwrap();
    let origin_x = rect.left() + 28.0;
    let origin_y = rect.top() + 18.0;

    while d <= end {
        let key = d.format("%Y-%m-%d").to_string();
        let count = days.get(&key).copied().unwrap_or(0);
        let color = match count {
            0 => p.graph[0],
            1 => p.graph[1],
            2..=3 => p.graph[2],
            4..=6 => p.graph[3],
            _ => p.graph[4],
        };
        let x = origin_x + col as f32 * (cell + gap);
        let y = origin_y + row as f32 * (cell + gap);
        let r = Rect::from_min_size(Pos2::new(x, y), Vec2::new(cell, cell));
        painter.rect_filled(r, CornerRadius::same(2), color);
        // advance
        row += 1;
        if row > 6 { row = 0; col += 1; }
        d = d.succ_opt().unwrap();
        if col > weeks as i64 + 2 { break; }
    }

    // legend
    let legend_y = rect.bottom() - 10.0;
    let mut lx = rect.right() - 160.0;
    painter.text(Pos2::new(lx - 30.0, legend_y - 8.0), egui::Align2::LEFT_TOP, "Menos", FontId::proportional(9.0), p.text_muted);
    for c in p.graph.iter() {
        let r = Rect::from_min_size(Pos2::new(lx, legend_y - 8.0), Vec2::new(10.0, 10.0));
        painter.rect_filled(r, CornerRadius::same(2), *c);
        lx += 13.0;
    }
    painter.text(Pos2::new(lx + 2.0, legend_y - 8.0), egui::Align2::LEFT_TOP, "Mais", FontId::proportional(9.0), p.text_muted);
}
