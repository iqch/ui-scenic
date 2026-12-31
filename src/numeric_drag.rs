//! Drag with native precision. Typed input is a separate, commit-only draft.
use egui::{self, Response, Ui, Widget};
use egui::emath::Numeric;
use std::ops::RangeInclusive;

pub struct DragValue<'a, N> {
    value: &'a mut N,
    speed: f64,
    range: RangeInclusive<f64>,
    prefix: String,
    suffix: String,
    decimals: Option<usize>,
}
impl<'a, N: Numeric> DragValue<'a, N> {
    pub fn new(value: &'a mut N) -> Self {
        Self { value, speed: 1.0, range: N::MIN.to_f64()..=N::MAX.to_f64(),
            prefix: String::new(), suffix: String::new(), decimals: None }
    }
    pub fn speed(mut self, speed: impl Into<f64>) -> Self { self.speed = speed.into(); self }
    pub fn range<T: Numeric>(mut self, range: RangeInclusive<T>) -> Self {
        self.range = range.start().to_f64()..=range.end().to_f64();
        self
    }
    pub fn prefix(mut self, text: impl ToString) -> Self { self.prefix = text.to_string(); self }
    pub fn suffix(mut self, text: impl ToString) -> Self { self.suffix = text.to_string(); self }
    pub fn max_decimals(mut self, n: usize) -> Self { self.decimals = Some(n); self }
}

impl<N: Numeric> Widget for DragValue<'_, N> {
    fn ui(self, ui: &mut Ui) -> Response {
        let id = ui.next_auto_id().with(("numeric_draft", &self.prefix, &self.suffix));
        let draft = ui.data(|d| d.get_temp::<(String, f32)>(id));
        if let Some((mut text, width)) = draft {
            let cancel = ui.input(|i| i.key_pressed(egui::Key::Escape)) || !ui.is_enabled();
            let mut committed = false;
            let field = ui.scope(|ui| {
                ui.add(egui::TextEdit::singleline(&mut text).id(id)
                    .hint_text(self.value.to_f64().to_string()).desired_width(width))
            });
            if cancel || !field.inner.has_focus() {
                ui.data_mut(|d| d.remove::<(String, f32)>(id));
                field.inner.surrender_focus();
                if !cancel && let Ok(v) = text.trim().replace(',', ".").parse::<f64>()
                    && v.is_finite() && !self.range.is_empty() {
                    let v = if N::INTEGRAL { v.round() } else { v };
                    let next = N::from_f64(v.clamp(*self.range.start(), *self.range.end()));
                    if next.to_f64() != self.value.to_f64() {
                        *self.value = next;
                        committed = true;
                    }
                }
                ui.ctx().request_repaint();
            } else {
                ui.data_mut(|d| d.insert_temp(id, (text, width)));
            }
            // Text edits alone must not trigger animation or undo.
            let mut response = if field.inner.changed() { field.response } else { field.inner };
            if committed { response.mark_changed(); }
            return response;
        }
        let m = ui.input(|i| i.modifiers);
        let factor = (if m.ctrl { 4.0 } else { 1.0 }) * (if m.alt { 0.25 } else { 1.0 });
        // Own the interaction: native DragValue can switch to its own text editor.
        // A click-and-drag button keeps secondary clicks available to callers.
        let value = self.value.to_f64();
        let number = if let Some(n) = self.decimals { if n==0 {format!("{value:.0}")} else {format!("{value:.n$}").trim_end_matches('0').trim_end_matches('.').to_owned()} }
            else if N::INTEGRAL { format!("{value:.0}") }
            else { format!("{value:.3}").trim_end_matches('0').trim_end_matches('.').to_owned() };
        let mut response = ui.add(egui::Button::new(format!("{}{}{}", self.prefix, number, self.suffix))
            .sense(egui::Sense::click_and_drag()));
        let drag_id = id.with("drag_accumulator");
        if response.dragged_by(egui::PointerButton::Primary) && !self.range.is_empty() {
            let delta = ui.input(|i| i.pointer.delta());
            let previous = ui.data(|d| d.get_temp::<f64>(drag_id)).unwrap_or(value);
            let next = (previous + f64::from(delta.x - delta.y) * self.speed * factor)
                .clamp(*self.range.start(), *self.range.end());
            ui.data_mut(|d| d.insert_temp(drag_id, next));
            let next = N::from_f64(if N::INTEGRAL { next.round() } else { next });
            if next.to_f64() != value { *self.value = next; response.mark_changed(); }
        } else { ui.data_mut(|d| d.remove::<f64>(drag_id)); }
        // Use wheel events once, never the smoothed scroll tail as a new edit.
        let wheel_id = id.with("wheel_remainder");
        if response.hovered() && ui.is_enabled() && !self.range.is_empty()
            && !ui.input(|i| i.pointer.any_down()) && self.speed != 0.0 {
            let steps = ui.input_mut(|i| {
                let mut steps = 0.0_f64;
                i.events.retain(|event| {
                    if let egui::Event::MouseWheel { delta, unit, .. } = event
                        && delta.y != 0.0 && delta.y.is_finite() {
                        steps += match unit {
                            egui::MouseWheelUnit::Point => f64::from(delta.y) / 32.0,
                            egui::MouseWheelUnit::Line => f64::from(delta.y),
                            _ => f64::from(delta.y.signum()),
                        };
                        return false;
                    }
                    true
                });
                if steps != 0.0 || i.smooth_scroll_delta.y != 0.0 {
                    i.smooth_scroll_delta.y = 0.0;
                }
                steps
            });
            if steps != 0.0 {
                let remainder = ui.data(|d| d.get_temp::<(f64, f64)>(wheel_id))
                    .filter(|(old, _)| *old == value).map_or(0.0, |(_, r)| r);
                let change = steps * self.speed * factor;
                let target = (value + remainder + change).clamp(*self.range.start(), *self.range.end());
                let next = N::from_f64(if N::INTEGRAL { target.round() } else { target });
                let actual = next.to_f64();
                if actual.is_finite() {
                    let residual = if N::INTEGRAL { target - actual } else { 0.0 };
                    ui.data_mut(|d| d.insert_temp(wheel_id, (actual, residual)));
                    if actual != value {
                        *self.value = next;
                        response.mark_changed();
                        ui.ctx().request_repaint();
                    }
                }
            }
        } else {
            ui.data_mut(|d| d.remove::<(f64, f64)>(wheel_id));
        }
        if response.clicked_by(egui::PointerButton::Primary) {
            response.surrender_focus();
            ui.data_mut(|d| d.insert_temp(id, (String::new(), response.rect.width())));
            ui.memory_mut(|m| m.request_focus(id));
            ui.ctx().request_repaint();
        }
        #[cfg(windows)]
        if response.dragged_by(egui::PointerButton::Primary) { windows::begin(ui); windows::wrap(ui); }
        response
    }
}

pub fn raw_input(ctx: &egui::Context, raw: &mut egui::RawInput) {
    #[cfg(windows)] windows::correct(ctx, raw);
    #[cfg(not(windows))] let _ = (ctx, raw);
}

#[cfg(windows)]
mod windows {
    use std::cell::Cell;
    use egui::{self, Pos2, Vec2};
    #[derive(Clone, Copy)] struct Drag {
        origin: Pos2, physical: Pos2, logical: Pos2,
        pending: Option<Vec2>, viewport: egui::ViewportId,
    }
    thread_local! { static ACTIVE: Cell<Option<Drag>> = const { Cell::new(None) }; }
    pub fn begin(ui: &egui::Ui) {
        if ACTIVE.with(|p| p.get().is_some()) { return; }
        if let Some((origin, point)) = ui.input(|i| Some((i.pointer.press_origin()?, i.pointer.latest_pos()?))) {
            ACTIVE.with(|p| p.set(Some(Drag { origin, physical: point, logical: point, pending: None, viewport: ui.ctx().viewport_id() })));
        }
    }
    pub fn wrap(ui: &egui::Ui) {
        let Some(mut drag) = ACTIVE.with(|p| p.get()) else { return };
        if drag.viewport != ui.ctx().viewport_id() || drag.pending.is_some() { return; }
        let delta = ui.input(|i| i.pointer.delta());
        let Some((origin, size)) = ui.input(|i| {
            let v = i.viewport();
            Some((v.inner_rect?.min, v.monitor_size?))
        }) else { return };
        let point = origin + drag.physical.to_vec2();
        let mut dest = point;
        if point.x <= 1.0 && delta.x < 0.0 { dest.x = size.x - 3.0; }
        else if point.x >= size.x - 1.0 && delta.x > 0.0 { dest.x = 2.0; }
        if point.y <= 1.0 && delta.y < 0.0 { dest.y = size.y - 3.0; }
        else if point.y >= size.y - 1.0 && delta.y > 0.0 { dest.y = 2.0; }
        if dest == point { return; }
        let shift = dest - point;
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::CursorPosition(drag.physical + shift));
        drag.pending = Some(shift);
        ACTIVE.with(|p| p.set(Some(drag)));
        ui.ctx().request_repaint();
    }
    fn advance(drag: &mut Drag, point: Pos2) {
        let mut delta = point - drag.physical;
        if let Some(shift) = drag.pending {
            // Ignore only the actual crossing, not an earlier queued motion event.
            if delta.dot(shift) > shift.length_sq() * 0.5 {
                delta -= shift;
                drag.pending = None;
            }
        }
        drag.physical = point;
        drag.logical += delta;
    }
    pub fn correct(ctx: &egui::Context, raw: &mut egui::RawInput) {
        let Some(mut drag) = ACTIVE.with(|p| p.get()) else { return };
        if raw.viewport_id != drag.viewport { return; }
        if !raw.focused { ACTIVE.with(|p| p.set(None)); return; }
        let previous = drag.logical;
        let mut released = false;
        // Both absolute pointer deltas and relative mouse motion must describe
        // the same continuous drag. Never expose the teleport to egui.
        raw.events.retain(|e| !matches!(e, egui::Event::MouseMoved(_)));
        for event in &mut raw.events {
            match event {
                egui::Event::PointerMoved(point) if !released => {
                    advance(&mut drag, *point);
                    *point = drag.logical;
                }
                egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, .. } => {
                    advance(&mut drag, *pos);
                    *pos = drag.logical;
                    released = true;
                }
                _ => {}
            }
        }
        raw.events.push(egui::Event::MouseMoved(drag.logical - previous));
        if released {
            ACTIVE.with(|p| p.set(None));
            ctx.send_viewport_cmd_to(drag.viewport, egui::ViewportCommand::CursorPosition(drag.origin));
            ctx.request_repaint();
        } else {
            ACTIVE.with(|p| p.set(Some(drag)));
            if drag.pending.is_some() { ctx.request_repaint(); }
        }
    }
}
