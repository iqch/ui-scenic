//! Graphite widgets and property sections.
use egui::{Color32, CornerRadius, Shadow, Stroke, Visuals};
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tokens {
    pub chrome: Color32,
    pub panel: Color32,
    pub panel_alt: Color32,
    pub header: Color32,
    pub hover: Color32,
    pub active: Color32,
    pub on_active: Color32,
    pub icon: Color32,
    pub icon_hot: Color32,
    pub icon_accent: Color32,
    pub field: Color32,
    pub border: Color32,
    pub control_edge: Color32,
    pub separator: Color32,
    pub text: Color32,
    pub text_dim: Color32,
    pub text_faint: Color32,
    pub accent: Color32,
    pub accent_dim: Color32,
    pub accent_end: Color32,
    pub accent_text: Color32,
    pub on_fill: Color32,
    pub ink: Color32,
    pub pasteboard: Color32,
    pub stage_shadow: Color32,
    pub span: Color32,
    pub span_empty: Color32,
    pub row_active: Color32,
    pub tween: Color32,
    pub tween_shape: Color32,
    pub tween_motion: Color32,
    pub waveform: Color32,
    pub tween_line: Color32,
    pub playhead: Color32,
    pub selection: Color32,
    pub danger: Color32,
    pub error: Color32,
    pub ok: Color32,
    pub hint_unplaced: Color32,
    pub hint_start: Color32,
    pub hint_end: Color32,
    pub onion_past: Color32,
    pub onion_future: Color32,
    pub slice_guide: Color32,
    pub hit_area: Color32,
    pub kind_graphic: Color32,
    pub kind_movie_clip: Color32,
    pub kind_button: Color32,
    pub control_outline: bool,
    pub dark: bool,
    pub control_hairline: bool,
    pub cell_tint: Color32,
    pub stage_edge: Color32,
    pub window_shadow: u8,
    pub popup_shadow: u8,
    pub radius_control: u8,
    pub radius_menu: u8,
    pub radius_window: u8,
}

pub const SQUARE: f32 = 0.0;

pub const GRAPHITE: Tokens = Tokens {
    chrome: Color32::from_rgb(0x13, 0x13, 0x16),
    panel: Color32::from_rgb(0x1b, 0x1b, 0x1f),
    panel_alt: Color32::from_rgb(0x22, 0x22, 0x27),
    header: Color32::from_rgb(0x2c, 0x2c, 0x32),
    hover: Color32::from_rgb(0x3a, 0x3a, 0x42),
    active: Color32::from_rgb(0x4a, 0x4a, 0x53),
    on_active: Color32::WHITE,
    icon: Color32::from_rgb(0xb4, 0xb4, 0xbc),
    icon_hot: Color32::WHITE,
    icon_accent: Color32::TRANSPARENT,
    field: Color32::from_rgb(0x0e, 0x0e, 0x11),
    border: Color32::from_rgb(0x36, 0x36, 0x3e),
    control_edge: Color32::from_rgb(0x78, 0x78, 0x82),
    separator: Color32::from_rgb(0x26, 0x26, 0x2c),
    text: Color32::from_rgb(0xee, 0xee, 0xf0),
    text_dim: Color32::from_rgb(0xb0, 0xb0, 0xb8),
    // ≥ 4.5:1 on every surface up to `header`, so even hints stay readable.
    text_faint: Color32::from_rgb(0x98, 0x98, 0xa2),
    accent: Color32::from_rgb(0x2e, 0x66, 0xf0),
    accent_end: Color32::from_rgb(0x2e, 0x66, 0xf0),
    accent_dim: Color32::from_rgb(0x1f, 0x35, 0x70),
    accent_text: Color32::from_rgb(0x6f, 0x97, 0xff),
    on_fill: Color32::WHITE,
    ink: Color32::from_rgb(0x0e, 0x0e, 0x10),
    pasteboard: Color32::from_rgb(0x2a, 0x2a, 0x30),
    stage_shadow: Color32::from_black_alpha(150),
    span: Color32::from_rgb(0x22, 0xc7, 0xa9),
    span_empty: Color32::from_rgb(0x2e, 0x2e, 0x35),
    row_active: Color32::from_rgb(0x24, 0x27, 0x33),
    tween: Color32::from_rgb(0x8a, 0x5c, 0xff),
    tween_shape: Color32::from_rgb(0xf2, 0xa1, 0x3b),
    tween_motion: Color32::from_rgb(0x4c, 0xb8, 0xf5),
    waveform: Color32::from_rgb(0x7c, 0xc4, 0xff),
    tween_line: Color32::from_rgb(0x0e, 0x0e, 0x10),
    playhead: Color32::from_rgb(0xff, 0x4d, 0x3d),
    selection: Color32::from_rgb(0x2e, 0x66, 0xf0),
    danger: Color32::from_rgb(0xd8, 0x34, 0x2a),
    error: Color32::from_rgb(0xff, 0x6e, 0x60),
    ok: Color32::from_rgb(0x5f, 0xe0, 0x9a),
    hint_unplaced: Color32::from_rgb(0xff, 0x5c, 0x8a),
    hint_start: Color32::from_rgb(0xff, 0xc2, 0x3d),
    hint_end: Color32::from_rgb(0x4f, 0xe3, 0xa8),
    onion_past: Color32::from_rgb(0x4f, 0x8d, 0xff),
    onion_future: Color32::from_rgb(0x4c, 0xd0, 0x7d),
    slice_guide: Color32::from_rgb(0xd9, 0x3c, 0xc4),
    hit_area: Color32::from_rgb(0x1f, 0xc8, 0x8c),
    kind_graphic: Color32::from_rgb(0x22, 0xc7, 0xa9),
    kind_movie_clip: Color32::from_rgb(0x5a, 0x8f, 0xff),
    kind_button: Color32::from_rgb(0xff, 0xb5, 0x3d),
    control_outline: false,
    dark: true,
    control_hairline: false,
    cell_tint: Color32::from_rgba_premultiplied(6, 6, 6, 6),
    stage_edge: Color32::from_black_alpha(160),
    window_shadow: 150,
    popup_shadow: 130,
    radius_control: 3,
    radius_menu: 6,
    radius_window: 10,
};
impl Tokens {
    pub fn rc(&self) -> f32 {
        f32::from(self.radius_control)
    }
}
pub fn accent_bar(p: &egui::Painter, rect: egui::Rect) {
    let (from, to) = (T.accent, T.accent_end);
    if from == to {
        p.rect_filled(rect, SQUARE, from);
        return;
    }
    let mut mesh = egui::Mesh::default();
    let along_y = rect.height() >= rect.width();
    for (corner, far) in [(rect.left_top(), false), (rect.right_top(), !along_y), (rect.right_bottom(), true), (rect.left_bottom(), along_y)] {
        mesh.colored_vertex(corner, if far { to } else { from });
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    p.add(egui::Shape::mesh(mesh));
}

pub const TARGET: f32 = 28.0;
pub const TOOL_BUTTON: f32 = 36.0;
pub const TOOL_ICON: f32 = 18.0;
fn depth(y: i8, blur: u8, alpha: u8) -> Shadow {
    Shadow { offset: [0, y], blur, spread: 0, color: Color32::from_black_alpha(alpha) }
}
pub fn restyle(ctx: &egui::Context, t: Tokens) {
    let mut v = if t.dark { Visuals::dark() } else { Visuals::light() };
    v.panel_fill = t.panel;
    v.window_fill = t.panel_alt;
    v.extreme_bg_color = t.field;

    v.faint_bg_color = t.panel_alt;
    v.override_text_color = Some(t.text);
    v.selection.bg_fill = t.accent_dim;
    v.selection.stroke = Stroke::new(2.0, t.accent);
    v.hyperlink_color = t.accent_text;
    v.window_stroke = Stroke::new(1.0, t.border);
    v.window_shadow = depth(10, 28, t.window_shadow);
    v.popup_shadow = depth(4, 12, t.popup_shadow);
    v.window_corner_radius = CornerRadius::same(t.radius_window);
    v.menu_corner_radius = CornerRadius::same(t.radius_menu);
    for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.corner_radius = CornerRadius::same(t.radius_control);
        w.expansion = 0.0;
    }
    // Separators, group frames and other non-interactive shapes are structure: square.
    v.widgets.noninteractive.corner_radius = CornerRadius::ZERO;
    // Separators and group frames: the layout lines.
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, t.border);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, t.text_dim);
    // Buttons are flat fills at rest; no border on every button (a hairline in the light look).
    let rest = if t.control_outline {
        Stroke::new(1.0, t.control_edge)
    } else if t.control_hairline {
        Stroke::new(1.0, t.border)
    } else {
        Stroke::NONE
    };
    v.widgets.inactive.weak_bg_fill = t.header;
    v.widgets.inactive.bg_fill = t.header;
    v.widgets.inactive.bg_stroke = rest;
    v.widgets.inactive.fg_stroke = Stroke::new(1.5, t.text);
    v.widgets.hovered.weak_bg_fill = t.hover;
    v.widgets.hovered.bg_fill = t.hover;
    v.widgets.hovered.bg_stroke = if t.control_outline { Stroke::new(1.0, t.text) } else { Stroke::NONE };
    v.widgets.hovered.fg_stroke = Stroke::new(1.5, t.text);
    // Pressed and keyboard-focused widgets (egui styles focus as "active"): a visible ring.
    v.widgets.active.weak_bg_fill = t.accent_dim;
    v.widgets.active.bg_fill = t.accent_dim;
    v.widgets.active.bg_stroke = Stroke::new(2.0, t.accent);
    v.widgets.active.fg_stroke = Stroke::new(1.5, t.text);
    v.widgets.open.weak_bg_fill = t.hover;
    v.widgets.open.bg_fill = t.hover;
    v.widgets.open.bg_stroke = rest;
    // egui keeps a dark and a light style and picks one by the OS theme; both are ours, so the
    // palette chosen here is the one drawn (Follow system is decided in `Prefs::palette`). Naming
    // its theme keeps the window's title bar (Windows, macOS) dark or light with it.
    ctx.set_theme(if t.dark { egui::Theme::Dark } else { egui::Theme::Light });
    ctx.all_styles_mut(|s| {
        s.visuals = v.clone();
        s.spacing.item_spacing = egui::vec2(8.0, 6.0);
        s.spacing.button_padding = egui::vec2(10.0, 5.0);
        s.spacing.interact_size = egui::vec2(TARGET, TARGET);
        s.spacing.icon_width = 16.0;
        s.spacing.icon_width_inner = 9.0;
        s.spacing.menu_margin = egui::Margin::same(6);
        s.spacing.scroll = scroll_bars();
        // Built-in text styles follow the roles, so plain widgets match the guidelines too.
        use egui::TextStyle;
        s.text_styles.insert(TextStyle::Body, font(Type::Body));
        s.text_styles.insert(TextStyle::Button, font(Type::Body));
        s.text_styles.insert(TextStyle::Small, font(Type::Caption));
        s.text_styles.insert(TextStyle::Heading, font(Type::Title));
        s.text_styles.insert(TextStyle::Monospace, font(Type::Data));
    });
}

pub const SCROLL_BAR_WIDTH: f32 = 10.0;

fn scroll_bars() -> egui::style::ScrollStyle {
    // The handle takes the text colour, toned down at rest so a dark theme isn't striped with
    // white bars: still at least 3:1 against the panel (a control's contrast), brighter under
    // the pointer and while dragged.
    // (egui applies these opacities only to "floating" bars, so the bar floats but keeps its
    // own lane at full width: laid out like a solid bar, toned like a floating one.)
    egui::style::ScrollStyle {
        floating: true,
        bar_width: SCROLL_BAR_WIDTH,
        floating_width: SCROLL_BAR_WIDTH,
        floating_allocated_width: SCROLL_BAR_WIDTH,
        handle_min_length: TARGET,
        bar_inner_margin: 2.0,
        foreground_color: true,
        dormant_background_opacity: 0.0,
        dormant_handle_opacity: 0.45,
        active_handle_opacity: 0.7,
        interact_handle_opacity: 0.9,
        ..egui::style::ScrollStyle::floating()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Type {
    Title,
    Heading,
    Body,
    Label,
    Caption,
    Data,
    DataSmall,



}

pub fn font(t: Type) -> egui::FontId {
    use egui::FontId;
    match t {
        Type::Title => FontId::proportional(17.0),
        Type::Heading => FontId::proportional(12.5),
        Type::Body => FontId::proportional(13.0),
        Type::Label => FontId::proportional(12.0),
        Type::Caption => FontId::proportional(11.0),
        Type::Data => FontId::monospace(12.0),
        Type::DataSmall => FontId::monospace(10.0),
    }
}

pub fn color(t: Type) -> Color32 {
    match t {
        Type::Title | Type::Heading | Type::Body | Type::Data => T.text,
        Type::Label | Type::DataSmall => T.text_dim,
        Type::Caption => T.text_faint,
    }
}
pub const FORM_LABEL_DOCK: f32 = 78.0;
pub fn form_row<R>(ui: &mut egui::Ui, label_w: f32, label: &str, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let id = ui.scope_id().with(("form_row", label));
    let avail = ui.available_width();
    let gap = ui.spacing().item_spacing.x;
    let need: Option<f32> = ui.data(|d| d.get_temp(id));
    if need.is_some_and(|n| label_w + gap + n > avail + 0.5) {
        ui.add(egui::Label::new(text(Type::Label, label)).wrap());
        return ui.horizontal_wrapped(add).inner;
    }
    let (r, used) = ui
        .horizontal(|ui| {
            ui.allocate_ui_with_layout(egui::vec2(label_w, TARGET), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                ui.set_min_size(egui::vec2(label_w, TARGET));
                ui.set_max_width(label_w);
                ui.add(egui::Label::new(text(Type::Label, label)).wrap());
            });
            let start = ui.cursor().left();
            let r = add(ui);
            (r, ui.min_rect().right() - start)
        })
        .inner;
    if need.is_none_or(|n| (n - used).abs() > 0.5) {
        ui.data_mut(|d| d.insert_temp(id, used));
        if label_w + gap + used > avail + 0.5 {
            ui.ctx().request_discard("a form row no longer fits beside its label"); // i18n-exempt: a debug reason, never shown
        }
    }
    r
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Section {
    Band,
    Rule,
}
pub fn section<R>(ui: &mut egui::Ui, id: &str, style: Section, title: &str, detail: Option<&str>, add: impl FnOnce(&mut egui::Ui) -> R) -> Option<R> {
    section_with_header(ui, id, style, title, detail, add).1
}
pub fn section_with_header<R>(ui: &mut egui::Ui, id: &str, style: Section, title: &str, detail: Option<&str>, add: impl FnOnce(&mut egui::Ui) -> R) -> (egui::Response, Option<R>) {
    use egui::{Sense, StrokeKind, pos2, vec2};
    let key = ui.make_persistent_id(("section", id));
    let mut open = ui.data_mut(|d| *d.get_temp_mut_or(key, true));
    let height = if style == Section::Band { 32.0 } else { TARGET };
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    if resp.clicked() {
        open = !open;
        ui.data_mut(|d| d.insert_temp(key, open));
    }
    let enabled = ui.is_enabled();
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, enabled, open, title));
    let p = ui.painter();
    let hot = resp.hovered();
    p.rect_filled(rect, SQUARE, if hot { T.accent_dim } else { T.header });
    p.rect_stroke(rect, SQUARE, Stroke::new(1.0, egui::Color32::from_gray(153)), StrokeKind::Inside);
    p.rect_filled(egui::Rect::from_min_size(rect.left_top() + vec2(0.0, 1.0), vec2(3.0, rect.height() - 2.0)), SQUARE, egui::Color32::from_gray(153));
    if resp.has_focus() {
        p.rect_stroke(rect.shrink(1.0), T.rc(), Stroke::new(2.0, egui::Color32::from_gray(153)), StrokeKind::Inside);
    }
    // Chevron: right when closed, down when open.
    let left = 10.0;
    let chevron = egui::Rect::from_center_size(pos2(rect.left() + left + 7.0, rect.center().y), vec2(14.0, 14.0));
    let icon = if open { crate::icons::Icon::ChevronDown } else { crate::icons::Icon::ChevronRight };
    crate::icons::paint(p, chevron, icon, if hot { T.text } else { T.text_dim });
    let mut x = rect.left() + left + 20.0;
    // A title longer than the row (a narrow dock, a long translation) ends in "…" at its edge;
    // the full title is the header's accessible name.
    let mut heading = font(Type::Heading);
    heading.size = 14.0;
    let mut job = egui::text::LayoutJob::simple_singleline(title.to_string(), heading, T.text);
    job.wrap = egui::text::TextWrapping { max_width:(rect.right()-x-4.).max(0.), max_rows:1, break_anywhere:true, ..Default::default() };
    let title_g = p.layout_job(job);
    let w = title_g.rect.width();
    p.galley(pos2(x, rect.center().y - title_g.rect.height() * 0.5), title_g, color(Type::Heading));
    x += w;
    if let Some(d) = detail {
        let g = p.layout_no_wrap(d.to_string(), font(Type::Data), T.text_dim);
        x += 8.0;
        p.with_clip_rect(rect.shrink(2.0)).galley(pos2(x, rect.center().y - g.rect.height() * 0.5), g, T.text_dim);
    }
    if !open {
        if style == Section::Rule {
            ui.add_space(2.0);
        }
        return (resp, None);
    }
    if style == Section::Rule {
        ui.add_space(2.0);
    }
    let r = add(ui);
    ui.add_space(if style == Section::Rule { 10.0 } else { 0.0 });
    (resp, Some(r))
}

pub fn with_type<R>(ui: &mut egui::Ui, role: Type, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    ui.scope(|ui| {
        ui.style_mut().override_font_id = Some(font(role));
        add(ui)
    })
    .inner
}
pub const T:Tokens=GRAPHITE;
fn text(role:Type,label:&str)->egui::RichText{egui::RichText::new(label).font(font(role)).color(color(role))}
pub fn row(ui:&mut egui::Ui,label:&str,add:impl FnOnce(&mut egui::Ui)){
    form_row(ui,FORM_LABEL_DOCK,label,|ui|with_type(ui,Type::Data,add));
}
