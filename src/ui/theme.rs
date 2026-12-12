//! Dark glassmorphism theme for the 1.0.5 demo UI.
//!
//! Palette: deep navy (#0B132B), dark indigo (#121829), cyan (#00B4D8)
//! and electric blue (#1D4ED8), with green/amber/red status colors.

use eframe::egui::{
    self, Align2, Color32, FontId, Pos2, Rect, Response, Rounding, Sense, Stroke,
    Vec2,
};

pub const BG: Color32 = Color32::from_rgb(11, 19, 43);
pub const BG_DEEP: Color32 = Color32::from_rgb(7, 12, 28);
pub const BG_SOFT: Color32 = Color32::from_rgb(18, 24, 41);
pub const SIDEBAR: Color32 = Color32::from_rgb(8, 14, 31);
pub const CYAN: Color32 = Color32::from_rgb(0, 180, 216);
pub const CYAN_BRIGHT: Color32 = Color32::from_rgb(0, 245, 212);
pub const BLUE: Color32 = Color32::from_rgb(29, 78, 216);
pub const GREEN: Color32 = Color32::from_rgb(16, 185, 129);
pub const AMBER: Color32 = Color32::from_rgb(245, 158, 11);
pub const RED: Color32 = Color32::from_rgb(239, 68, 68);
pub const TEXT: Color32 = Color32::from_rgb(232, 240, 250);
pub const MUTED: Color32 = Color32::from_rgb(137, 154, 180);
pub const FAINT: Color32 = Color32::from_rgb(92, 108, 134);

pub fn a(color: Color32, alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)
}

pub fn glass_fill() -> Color32 {
    Color32::from_rgba_unmultiplied(18, 27, 50, 218)
}

pub fn glass_fill_soft() -> Color32 {
    Color32::from_rgba_unmultiplied(15, 23, 44, 170)
}

pub fn glass_stroke() -> Color32 {
    a(CYAN, 42)
}

pub fn apply(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.dark_mode = true;
    visuals.override_text_color = Some(TEXT);
    visuals.panel_fill = BG;
    visuals.window_fill = BG_SOFT;
    visuals.extreme_bg_color = BG_DEEP;
    visuals.faint_bg_color = Color32::from_rgb(16, 24, 44);
    visuals.code_bg_color = BG_DEEP;
    visuals.selection.bg_fill = a(CYAN, 70);
    visuals.selection.stroke = Stroke::new(1.0_f32, CYAN_BRIGHT);
    visuals.hyperlink_color = CYAN;
    visuals.warn_fg_color = AMBER;
    visuals.error_fg_color = RED;
    visuals.window_rounding = Rounding::same(16.0);
    visuals.menu_rounding = Rounding::same(12.0);
    visuals.window_stroke = Stroke::new(1.0_f32, a(CYAN, 55));
    visuals.window_shadow = egui::epaint::Shadow {
        offset: Vec2::new(0.0, 12.0),
        blur: 32.0,
        spread: 0.0,
        color: Color32::from_black_alpha(120),
    };
    visuals.popup_shadow = visuals.window_shadow;
    visuals.slider_trailing_fill = true;
    visuals.striped = false;

    visuals.widgets.noninteractive.bg_fill = glass_fill();
    visuals.widgets.noninteractive.weak_bg_fill = glass_fill_soft();
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, a(CYAN, 35));
    visuals.widgets.noninteractive.rounding = Rounding::same(12.0);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT);

    visuals.widgets.inactive.bg_fill = Color32::from_rgba_unmultiplied(28, 39, 66, 190);
    visuals.widgets.inactive.weak_bg_fill = Color32::from_rgba_unmultiplied(25, 35, 60, 150);
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, a(CYAN, 35));
    visuals.widgets.inactive.rounding = Rounding::same(10.0);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT);

    visuals.widgets.hovered.bg_fill = Color32::from_rgba_unmultiplied(34, 50, 84, 230);
    visuals.widgets.hovered.weak_bg_fill = Color32::from_rgba_unmultiplied(32, 47, 80, 200);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, a(CYAN, 120));
    visuals.widgets.hovered.rounding = Rounding::same(10.0);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
    visuals.widgets.hovered.expansion = 0.0;

    visuals.widgets.active.bg_fill = a(CYAN, 60);
    visuals.widgets.active.weak_bg_fill = a(CYAN, 42);
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, CYAN);
    visuals.widgets.active.rounding = Rounding::same(10.0);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);

    visuals.widgets.open.bg_fill = Color32::from_rgba_unmultiplied(28, 40, 70, 230);
    visuals.widgets.open.weak_bg_fill = Color32::from_rgba_unmultiplied(24, 35, 62, 200);
    visuals.widgets.open.bg_stroke = Stroke::new(1.0_f32, a(CYAN, 100));
    visuals.widgets.open.rounding = Rounding::same(10.0);
    visuals.widgets.open.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);

    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = Vec2::new(10.0, 10.0);
    style.spacing.button_padding = Vec2::new(12.0, 7.0);
    style.spacing.interact_size.y = 28.0;
    style.spacing.scroll.bar_width = 8.0;
    style.text_styles.insert(
        egui::TextStyle::Heading,
        FontId::new(24.0, egui::FontFamily::Proportional),
    );
    style.text_styles.insert(
        egui::TextStyle::Body,
        FontId::new(14.0, egui::FontFamily::Proportional),
    );
    style.text_styles.insert(
        egui::TextStyle::Button,
        FontId::new(14.0, egui::FontFamily::Proportional),
    );
    style.text_styles.insert(
        egui::TextStyle::Small,
        FontId::new(11.5, egui::FontFamily::Proportional),
    );
    style.text_styles.insert(
        egui::TextStyle::Monospace,
        FontId::new(12.5, egui::FontFamily::Monospace),
    );
    ctx.set_style(style);
}

/// A frosted-glass card frame.
pub fn glass() -> egui::Frame {
    egui::Frame::none()
        .fill(glass_fill())
        .stroke(Stroke::new(1.0_f32, glass_stroke()))
        .rounding(Rounding::same(16.0))
        .inner_margin(egui::Margin::same(18.0))
        .shadow(egui::epaint::Shadow {
            offset: Vec2::new(0.0, 8.0),
            blur: 22.0,
            spread: 0.0,
            color: Color32::from_black_alpha(80),
        })
}

/// Paints the navy gradient, a faint grid and a cyan glow at the top of the page.
pub fn paint_background(ui: &egui::Ui) {
    let rect = ui.max_rect();
    let painter = ui.painter();

    // Vertical gradient in thin strips.
    let steps = 40;
    for i in 0..steps {
        let t = i as f32 / (steps - 1) as f32;
        let top = BG;
        let bottom = Color32::from_rgb(9, 15, 34);
        let color = Color32::from_rgb(
            lerp(top.r(), bottom.r(), t),
            lerp(top.g(), bottom.g(), t),
            lerp(top.b(), bottom.b(), t),
        );
        let y0 = rect.top() + rect.height() * (i as f32 / steps as f32);
        let y1 = rect.top() + rect.height() * ((i + 1) as f32 / steps as f32 + 0.002);
        painter.rect_filled(
            Rect::from_min_max(Pos2::new(rect.left(), y0), Pos2::new(rect.right(), y1)),
            0.0,
            color,
        );
    }

    // Faint grid.
    let grid = a(CYAN, 8);
    let step = 42.0;
    let mut x = rect.left() + step;
    while x < rect.right() {
        painter.line_segment(
            [Pos2::new(x, rect.top()), Pos2::new(x, rect.bottom())],
            Stroke::new(0.5_f32, grid),
        );
        x += step;
    }
    let mut y = rect.top() + step;
    while y < rect.bottom() {
        painter.line_segment(
            [Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)],
            Stroke::new(0.5_f32, grid),
        );
        y += step;
    }

    // Cyan ambience at the top.
    let center = Pos2::new(rect.center().x, rect.top() - 40.0);
    for i in (1..=8).rev() {
        let r = 90.0 + i as f32 * 55.0;
        painter.circle_filled(center, r, a(CYAN, 2 + (8 - i) as u8));
    }
}

pub fn lerp(a: u8, b: u8, t: f32) -> u8 {
    (a as f32 + (b as f32 - a as f32) * t.clamp(0.0, 1.0)).round() as u8
}

pub fn section_label(ui: &mut egui::Ui, text: &str) {
    ui.label(
        egui::RichText::new(text.to_uppercase())
            .size(10.5)
            .strong()
            .color(a(CYAN, 210)),
    );
}

pub fn pill(ui: &mut egui::Ui, text: &str, color: Color32) -> Response {
    egui::Frame::none()
        .fill(a(color, 28))
        .stroke(Stroke::new(1.0_f32, a(color, 90)))
        .rounding(Rounding::same(20.0))
        .inner_margin(egui::Margin::symmetric(9.0, 3.0))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).size(11.0).strong().color(color));
        })
        .response
}

pub fn progress(ui: &mut egui::Ui, fraction: f32, color: Color32, height: f32) -> Response {
    let width = ui.available_width().max(40.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let painter = ui.painter_at(rect);
    let rounding = Rounding::same(height / 2.0);
    painter.rect_filled(rect, rounding, a(Color32::WHITE, 14));
    let f = fraction.clamp(0.0, 1.0);
    if f > 0.0 {
        let fill = Rect::from_min_size(rect.min, Vec2::new((width * f).max(height), height));
        painter.rect_filled(fill, rounding, a(color, 190));
        // Glow + a brighter core.
        painter.rect_filled(
            Rect::from_min_size(
                rect.min + Vec2::new(0.0, height * 0.18),
                Vec2::new((width * f).max(height), height * 0.45),
            ),
            rounding,
            a(Color32::WHITE, 34),
        );
    }
    resp
}

pub fn icon_chip(ui: &mut egui::Ui, glyph: &str, color: Color32) -> Rect {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(38.0), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, Rounding::same(11.0), a(color, 26));
    painter.rect_stroke(rect, Rounding::same(11.0), Stroke::new(1.0_f32, a(color, 80)));
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        glyph,
        FontId::proportional(18.0),
        color,
    );
    rect
}

/// Sidebar navigation item with a glowing icon, two-line label and active bar.
pub fn nav_item(ui: &mut egui::Ui, glyph: &str, label: &str, sub: &str, active: bool) -> Response {
    let height = 52.0;
    let (rect, resp) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), height),
        Sense::click(),
    );
    let painter = ui.painter_at(rect);

    if active {
        painter.rect_filled(
            rect.shrink2(Vec2::new(0.0, 2.0)),
            Rounding::same(12.0),
            a(CYAN, 22),
        );
        painter.rect_stroke(
            rect.shrink2(Vec2::new(0.0, 2.0)),
            Rounding::same(12.0),
            Stroke::new(1.0_f32, a(CYAN, 70)),
        );
        painter.rect_filled(
            Rect::from_min_size(
                Pos2::new(rect.left(), rect.top() + 14.0),
                Vec2::new(3.0, height - 28.0),
            ),
            Rounding::same(2.0),
            CYAN,
        );
    } else if resp.hovered() {
        painter.rect_filled(
            rect.shrink2(Vec2::new(0.0, 2.0)),
            Rounding::same(12.0),
            a(Color32::WHITE, 7),
        );
    }

    let icon_color = if active { CYAN_BRIGHT } else { a(CYAN, 190) };
    painter.text(
        Pos2::new(rect.left() + 23.0, rect.center().y),
        Align2::CENTER_CENTER,
        glyph,
        FontId::proportional(17.0),
        icon_color,
    );
    painter.text(
        Pos2::new(rect.left() + 44.0, rect.center().y - 8.0),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(13.5),
        if active { Color32::WHITE } else { TEXT },
    );
    painter.text(
        Pos2::new(rect.left() + 44.0, rect.center().y + 9.0),
        Align2::LEFT_CENTER,
        sub,
        FontId::proportional(10.0),
        if active { a(CYAN_BRIGHT, 190) } else { FAINT },
    );

    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// App logo: laptop silhouette with an ECG pulse and a check mark.
pub fn logo(ui: &mut egui::Ui) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(46.0), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, Rounding::same(13.0), a(CYAN, 24));
    painter.rect_stroke(rect, Rounding::same(13.0), Stroke::new(1.0_f32, a(CYAN, 90)));
    for i in (1..=3).rev() {
        painter.circle_filled(rect.center(), 18.0 + i as f32 * 4.0, a(CYAN, 6));
    }

    // Laptop screen
    let screen = Rect::from_min_size(
        Pos2::new(rect.left() + 11.0, rect.top() + 12.0),
        Vec2::new(24.0, 16.0),
    );
    painter.rect_stroke(
        screen,
        Rounding::same(2.5),
        Stroke::new(1.5_f32, Color32::from_rgb(210, 245, 255)),
    );
    // Base
    painter.line_segment(
        [
            Pos2::new(rect.left() + 8.0, rect.top() + 32.0),
            Pos2::new(rect.left() + 38.0, rect.top() + 32.0),
        ],
        Stroke::new(1.5_f32, a(CYAN_BRIGHT, 200)),
    );
    // ECG inside the screen
    let y = rect.top() + 20.0;
    let pts = vec![
        Pos2::new(rect.left() + 13.0, y),
        Pos2::new(rect.left() + 17.0, y),
        Pos2::new(rect.left() + 19.0, y - 3.0),
        Pos2::new(rect.left() + 21.0, y + 4.0),
        Pos2::new(rect.left() + 23.0, y - 5.0),
        Pos2::new(rect.left() + 25.0, y),
        Pos2::new(rect.left() + 33.0, y),
    ];
    painter.add(egui::Shape::line(pts, Stroke::new(1.4_f32, CYAN_BRIGHT)));
    // Check mark
    painter.add(egui::Shape::line(
        vec![
            Pos2::new(rect.left() + 28.0, rect.top() + 15.0),
            Pos2::new(rect.left() + 30.5, rect.top() + 17.5),
            Pos2::new(rect.left() + 35.0, rect.top() + 12.5),
        ],
        Stroke::new(1.8_f32, GREEN),
    ));
}

/// Circular health gauge with a glowing arc.
pub fn gauge(
    ui: &mut egui::Ui,
    fraction: f32,
    score_text: &str,
    label: &str,
    color: Color32,
    diameter: f32,
) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(diameter), Sense::hover());
    let painter = ui.painter_at(rect);
    let center = rect.center();
    let radius = diameter * 0.37;
    let thickness = 9.0;

    // Ambient glow behind the ring.
    for i in (1..=5).rev() {
        painter.circle_stroke(
            center,
            radius + i as f32 * 2.0,
            Stroke::new(6.0_f32, a(color, 4)),
        );
    }
    painter.circle_stroke(
        center,
        radius,
        Stroke::new(thickness, a(Color32::WHITE, 12)),
    );

    let f = fraction.clamp(0.0, 1.0);
    let start = -std::f32::consts::FRAC_PI_2;
    let end = start + f * std::f32::consts::TAU;
    let steps = ((f * 160.0) as usize).max(2);
    let mut pts = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        let ang = start + (end - start) * (i as f32 / steps as f32);
        pts.push(center + Vec2::new(ang.cos(), ang.sin()) * radius);
    }
    // Wide soft glow then a crisp arc.
    painter.add(egui::Shape::line(
        pts.clone(),
        Stroke::new(thickness + 7.0, a(color, 25)),
    ));
    painter.add(egui::Shape::line(
        pts.clone(),
        Stroke::new(thickness, a(color, 220)),
    ));
    if let Some(tip) = pts.last() {
        painter.circle_filled(*tip, thickness / 2.0 + 1.0, Color32::WHITE);
        painter.circle_filled(*tip, thickness, a(color, 220));
    }

    painter.text(
        center - Vec2::new(0.0, 12.0),
        Align2::CENTER_CENTER,
        score_text,
        FontId::proportional(diameter * 0.24),
        Color32::WHITE,
    );
    painter.text(
        center + Vec2::new(0.0, diameter * 0.11),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(10.5),
        a(color, 230),
    );
}

/// Animated ECG line inside a subtle grid.
pub fn ecg(ui: &mut egui::Ui, height: f32, color: Color32) {
    let width = ui.available_width().max(120.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let painter = ui.painter_at(rect);

    painter.rect_filled(rect, Rounding::same(10.0), a(BG_DEEP, 120));
    let grid = a(CYAN, 15);
    let gx = 26.0;
    let mut x = rect.left() + gx;
    while x < rect.right() {
        painter.line_segment(
            [Pos2::new(x, rect.top()), Pos2::new(x, rect.bottom())],
            Stroke::new(0.5_f32, grid),
        );
        x += gx;
    }
    let mut y = rect.top() + 20.0;
    while y < rect.bottom() {
        painter.line_segment(
            [Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)],
            Stroke::new(0.5_f32, grid),
        );
        y += 20.0;
    }

    let time = ui.input(|i| i.time) as f32;
    let phase = (time * 46.0) % 150.0;
    let baseline = rect.center().y + 4.0;
    let mut pts = Vec::new();
    let mut x = rect.left() + 4.0;
    while x < rect.right() - 4.0 {
        let local = (x - rect.left() + phase) % 150.0;
        let pulse = |c: f32, w: f32, amp: f32| amp * (-((local - c) / w).powi(2)).exp();
        let dy = pulse(34.0, 3.4, -10.0)
            + pulse(41.0, 2.0, 26.0)
            + pulse(45.0, 2.8, -9.0)
            + pulse(78.0, 5.5, 3.2)
            + (local * 0.21).sin() * 1.1;
        pts.push(Pos2::new(x, baseline - dy));
        x += 3.0;
    }
    painter.add(egui::Shape::line(
        pts.clone(),
        Stroke::new(7.0_f32, a(color, 22)),
    ));
    painter.add(egui::Shape::line(
        pts.clone(),
        Stroke::new(2.0_f32, a(color, 235)),
    ));
    if let Some(last) = pts.last() {
        painter.circle_filled(*last, 3.0, Color32::WHITE);
        painter.circle_filled(*last, 6.0, a(color, 45));
    }
}

/// A large battery shape used by the Battery Health page.
pub fn battery_art(ui: &mut egui::Ui, charge: f32, color: Color32, size: Vec2) {
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter_at(rect);
    let body = Rect::from_min_size(
        rect.min + Vec2::new(0.0, 10.0),
        Vec2::new(rect.width() - 16.0, rect.height() - 20.0),
    );
    painter.rect_stroke(body, Rounding::same(14.0), Stroke::new(2.0_f32, a(color, 160)));
    let cap = Rect::from_min_size(
        Pos2::new(body.right() + 2.0, body.center().y - 10.0),
        Vec2::new(10.0, 20.0),
    );
    painter.rect_filled(cap, Rounding::same(3.0), a(color, 160));

    let f = charge.clamp(0.0, 1.0);
    let inner = body.shrink(7.0);
    let fill = Rect::from_min_size(
        inner.min,
        Vec2::new((inner.width() * f).max(8.0), inner.height()),
    );
    for i in (1..=3).rev() {
        painter.rect_filled(
            fill.expand(i as f32 * 2.0),
            Rounding::same(9.0),
            a(color, 10),
        );
    }
    painter.rect_filled(fill, Rounding::same(9.0), a(color, 210));
    painter.rect_filled(
        Rect::from_min_size(
            fill.min + Vec2::new(0.0, 5.0),
            Vec2::new(fill.width(), (fill.height() - 10.0).max(2.0) * 0.35),
        ),
        Rounding::same(7.0),
        a(Color32::WHITE, 35),
    );
    painter.text(
        body.center(),
        Align2::CENTER_CENTER,
        format!("{:.0}%", f * 100.0),
        FontId::proportional(20.0),
        Color32::WHITE,
    );
}

/// Small stat tile used on detail pages.
pub fn stat_tile(ui: &mut egui::Ui, label: &str, value: &str, accent: Color32) {
    egui::Frame::none()
        .fill(a(Color32::WHITE, 6))
        .stroke(Stroke::new(1.0_f32, a(accent, 45)))
        .rounding(Rounding::same(12.0))
        .inner_margin(egui::Margin::symmetric(12.0, 10.0))
        .show(ui, |ui| {
            ui.set_min_width(110.0);
            ui.label(egui::RichText::new(label).size(10.5).color(MUTED));
            ui.label(egui::RichText::new(value).size(16.0).strong().color(TEXT));
        });
}

