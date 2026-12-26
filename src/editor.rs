use crate::Parameters;
use egui::{Color32 as C, *};
use nice_plug::context::gui::GuiContext;
use nice_plug_egui::{NiceEguiApp, baseview};
use std::sync::Arc;
pub const WIDTH: f32 = 520.;
pub const HEIGHT: f32 = 500.;
const INK: C = C::from_rgb(22, 25, 28);
const PANEL: C = C::from_rgb(40, 44, 48);
const PAPER: C = C::from_rgb(232, 235, 236);
const BLUE: C = C::from_rgb(145, 193, 220);
const DIM: C = C::from_rgb(166, 175, 182);
const GOLD: C = C::from_rgb(242, 188, 115);
fn setup(ctx: &Context) {
    let mut defs = FontDefinitions::default();
    if let Some(root) = std::env::var_os("WINDIR")
        && let Ok(data) =
            std::fs::read(std::path::PathBuf::from(root).join("Fonts/bahnschrift.ttf"))
    {
        defs.font_data
            .insert("Bahnschrift".into(), Arc::new(FontData::from_owned(data)));
        defs.families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, "Bahnschrift".into());
    }
    ctx.set_fonts(defs);
}
pub struct Panel {
    params: Arc<Parameters>,
    host: Option<GuiContext>,
    active: Option<usize>,
}
impl Panel {
    pub fn new(params: Arc<Parameters>) -> Self {
        Self {
            params,
            host: None,
            active: None,
        }
    }
}
impl NiceEguiApp for Panel {
    fn build(
        &mut self,
        ctx: Context,
        host: GuiContext,
        _: &mut nice_plug_egui::Frame,
    ) -> Result<(), baseview::HandlerError> {
        setup(&ctx);
        self.host = Some(host);
        Ok(())
    }
    fn ui(&mut self, ui: &mut Ui, _: &mut nice_plug_egui::Frame) {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(33));
        let Some(host) = self.host.as_ref() else {
            return;
        };
        let setter = host.param_setter();
        let params = self.params.values();
        let meters = self
            .params
            .meters
            .each_ref()
            .map(|v| f32::from_bits(v.load(crate::Relaxed)));
        draw(ui, params.map(|p| p.value()), meters, |idx, v, drag| {
            if self.active != Some(idx) {
                if let Some(last) = self.active.take() {
                    setter.end_set_parameter(params[last]);
                }
                setter.begin_set_parameter(params[idx]);
                self.active = Some(idx);
            }
            setter.set_parameter(params[idx], v);
            if !drag {
                setter.end_set_parameter(params[idx]);
                self.active = None;
            }
        });
        if !ui.input(|i| i.pointer.primary_down())
            && let Some(last) = self.active.take()
        {
            setter.end_set_parameter(params[last]);
        }
    }
    fn editor_closed(&mut self) {
        if let Some(i) = self.active.take()
            && let Some(host) = &self.host
        {
            host.param_setter()
                .end_set_parameter(self.params.values()[i]);
        }
        self.host = None;
    }
}
const GREEN: C = C::from_rgb(134, 211, 174);
const DARK: C = C::from_rgb(13, 17, 20);
fn draw(ui: &mut Ui, mut v: [f32; 5], m: [f32; 3], mut set: impl FnMut(usize, f32, bool)) {
    let base = ui.max_rect().min;
    let pos = |x, y| base + vec2(x, y);
    let rect = |x, y, w, h| Rect::from_min_size(pos(x, y), vec2(w, h));
    let p = ui.painter().clone();
    let label = |x, y, align, s: &str, size, color| {
        p.text(pos(x, y), align, s, FontId::proportional(size), color);
    };
    let left = Align2::LEFT_CENTER;
    let right = Align2::RIGHT_CENTER;
    let mid = Align2::CENTER_CENTER;
    p.rect_filled(ui.max_rect(), 0., INK);
    p.rect_filled(rect(0., 0., WIDTH, 49.), 0., PANEL);
    for (i, h) in [5., 10., 7., 4., 8.].iter().enumerate() {
        let x = 18. + i as f32 * 4.;
        p.line_segment([pos(x, 24. - h), pos(x, 24. + h)], Stroke::new(2.5, BLUE));
    }
    label(44., 24., left, "FreeLevel", 20., PAPER);
    label(
        502.,
        24.,
        right,
        concat!("v", env!("CARGO_PKG_VERSION")),
        13.,
        DIM,
    );
    let gain = if m[2].abs() < 0.05 { 0. } else { m[2] };
    let accent = if gain < 0. {
        GOLD
    } else if gain > 0. {
        BLUE
    } else {
        DIM
    };
    p.rect_filled(rect(14., 62., 492., 178.), 6., DARK);
    let status = if m[0] < -85. {
        "No signal"
    } else if m[0] < v[0].min(v[1]) && gain < 0. {
        "Reducing"
    } else if gain > 0. {
        "Boosting"
    } else if gain < 0. {
        "Reducing"
    } else {
        "No change"
    };
    label(29., 83., left, status, 17., accent);
    label(489., 83., right, &format!("{gain:+.1} dB"), 20., accent);
    let gx = 294.;
    let bar = gain.clamp(-24., 24.);
    p.rect_filled(rect(gx - 120., 80., 240., 6.), 2., PANEL);
    p.rect_filled(
        rect(gx + bar.min(0.) * 5., 80., bar.abs() * 5., 6.),
        1.,
        accent,
    );
    p.rect_filled(rect(gx - 1., 76., 2., 14.), 0., PAPER);
    label(488., 111., right, "dB RMS", 12., DIM);
    let x = |db: f32| 68. + (db.clamp(-60., 0.) + 60.) * 6.;
    for j in 0..=10 {
        let db = j * 6 - 60;
        label(x(db as f32), 111., mid, &db.to_string(), 12., DIM);
    }
    for i in 0..2 {
        let y = 144. + i as f32 * 34.;
        label(21., y, left, ["IN", "OUT"][i], 13., PAPER);
        let s = if m[i] <= -89. {
            "--".into()
        } else {
            format!("{:.1}", m[i])
        };
        label(
            489.,
            y,
            right,
            &s,
            16.,
            if m[i] >= 0. { C::LIGHT_RED } else { PAPER },
        );
        for j in 0..90 {
            let db = -60. + j as f32 / 1.5;
            let c = if db >= m[i] {
                C::from_rgb(37, 44, 48)
            } else if db >= -3. {
                C::LIGHT_RED
            } else if db >= -9. {
                GOLD
            } else if i == 0 {
                BLUE
            } else {
                GREEN
            };
            p.rect_filled(rect(68. + j as f32 * 4., y - 8., 3., 16.), 0., c);
        }
    }
    let (low, high) = if v[0] <= v[1] { (0, 1) } else { (1, 0) };
    for (i, col, top) in [(low, BLUE, true), (high, GOLD, false)] {
        let a = x(v[i]);
        let y = if top { 126. } else { 197. };
        let d = if top { 1. } else { -1. };
        p.rect_filled(rect(a - 0.8, 132., 1.6, 58.), 0., col);
        p.add(Shape::convex_polygon(
            vec![
                pos(a - 6., y - 4. * d),
                pos(a + 6., y - 4. * d),
                pos(a, y + 4. * d),
            ],
            col,
            Stroke::NONE,
        ));
        let r = ui
            .interact(
                rect(a - 10., if top { 114. } else { 162. }, 20., 48.),
                ui.scope_id().with(("marker", i)),
                Sense::drag(),
            )
            .on_hover_cursor(CursorIcon::ResizeHorizontal);
        if r.dragged()
            && let Some(pt) = r.interact_pointer_pos()
        {
            let db = ((pt.x - base.x - 68.) / 6. - 60.).clamp(-60., -3.);
            v[i] = if top { db.min(v[high]) } else { db.max(v[low]) };
            set(i, v[i], true);
        }
    }
    let lo = v[low];
    let hi = v[high];
    label(
        260.,
        219.,
        mid,
        &format!("Reduce below {lo:.1} dB     /     Level voice up to {hi:.1} dB"),
        14.,
        DIM,
    );
    ui.spacing_mut().interact_size = vec2(70., 24.);
    ui.visuals_mut().widgets.inactive.weak_bg_fill = DARK;
    ui.visuals_mut().override_text_color = Some(PAPER);
    for (slot, i) in [low, high, 2, 3, 4].into_iter().enumerate() {
        let main = slot < 2;
        let a = if main {
            14.
        } else {
            14. + (slot % 2) as f32 * 250.
        };
        let y = if main {
            250. + slot as f32 * 52.
        } else {
            365. + ((slot - 2) / 2) as f32 * 46.
        };
        let w = if main || slot == 4 { 492. } else { 242. };
        let color = [BLUE, GOLD, BLUE, GOLD, DIM][slot];
        let (min, max) = match slot {
            0 => (-60., v[high]),
            1 => (v[low].max(-54.), -3.),
            4 => (20., 800.),

            _ => (0., 24.),
        };
        p.rect_filled(rect(a, y, w, if main { 46. } else { 40. }), 4., PANEL);
        label(
            a + 11.,
            y + if main { 23. } else { 19. },
            left,
            [
                "Reduce below",
                "Cut above",
                "Max lift",
                "Max cut",
                "Response",
            ][slot],
            if main { 16. } else { 14. },
            if main { color } else { PAPER },
        );
        let (start, end, cy) = if main {
            (a + 163., a + 376., y + 23.)
        } else {
            (a + 9., a + w - 110., y + 33.)
        };
        let hit = if main {
            rect(start - 9., y + 3., end - start + 18., 40.)
        } else {
            rect(a + 3., y + 1., w - 104., 38.)
        };
        let drag = ui
            .interact(
                hit,
                ui.scope_id().with(("adjust", slot)),
                Sense::click_and_drag(),
            )
            .on_hover_cursor(CursorIcon::ResizeHorizontal);
        let (l, r) = if main { (-60., -3.) } else { (min, max) };
        if (drag.dragged() || drag.clicked())
            && let Some(pt) = drag.interact_pointer_pos()
        {
            v[i] = (l + (pt.x - base.x - start) / (end - start) * (r - l)).clamp(min, max);
            set(i, v[i], drag.dragged());
        }
        let knob = start + (end - start) * (v[i] - l) / (r - l);
        p.rect_filled(rect(start, cy - 2., end - start, 4.), 2., DARK);
        p.rect_filled(rect(start, cy - 2., knob - start, 4.), 2., color);
        if main {
            p.rect_filled(rect(knob - 7., cy - 13., 14., 26.), 3., INK);
            p.rect_filled(rect(knob - 6., cy - 12., 12., 23.), 2., color);
            p.rect_filled(rect(knob - 1., cy - 7., 2., 13.), 0., PANEL);
        } else {
            p.circle_filled(pos(knob, cy), 3., color);
        }
        let r = ui.put(
            rect(a + w - 96., y + if main { 9. } else { 6. }, 86., 27.),
            DragValue::new(&mut v[i])
                .range(min..=max)
                .speed(if i == 4 { 2. } else { 0.1 })
                .fixed_decimals(if i == 4 { 0 } else { 1 })
                .suffix(if i == 4 { " ms" } else { " dB" })
                .custom_parser(|s| {
                    s.trim()
                        .trim_end_matches("dB")
                        .trim_end_matches("ms")
                        .trim()
                        .replace(',', ".")
                        .replace('−', "-")
                        .parse::<f64>()
                        .ok()
                        .filter(|n| n.is_finite())
                }),
        );
        if r.changed() {
            set(i, v[i], r.dragged());
        }
    }
    let reset = rect(365., 459., 141., 31.);
    let res = ui
        .interact(reset, ui.scope_id().with("reset"), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    p.rect_filled(reset, 4., if res.hovered() { PANEL } else { DARK });
    label(435., 474., mid, "Reset settings", 14., PAPER);
    if res.clicked() {
        for (i, param) in Parameters::default().values().iter().enumerate() {
            set(i, param.value(), false);
        }
    }
    label(
        16.,
        474.,
        left,
        "Drag a slider or click a value to type",
        13.,
        DIM,
    );
}
#[cfg(test)]
#[test]
fn preview() {
    let ctx = Context::default();
    setup(&ctx);

    let (w, h) = (WIDTH as usize, HEIGHT as usize);
    let out = ctx.run_ui(
        RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(WIDTH, HEIGHT))),
            ..Default::default()
        },
        |ui| {
            draw(
                ui,
                [-45., -19., 24., 12., 180.],
                [-42., -19., 23.],
                |_, _, _| {},
            );
        },
    );
    let mut bytes = vec![0u8; 54 + 3 * w * h];
    bytes[..2].copy_from_slice(b"BM");
    for (i, v) in [
        (2, 54 + 3 * w * h),
        (10, 54),
        (14, 40),
        (18, w),
        (22, h),
        (26, 1),
        (28, 24),
    ] {
        bytes[i..i + 4].copy_from_slice(&(v as u32).to_le_bytes());
    }
    let egui::ImageData::Color(tex) = &out.textures_delta.set[&TextureId::Managed(0)][0].image;
    for item in ctx.tessellate(out.shapes, 1.) {
        let egui::epaint::Primitive::Mesh(mesh) = item.primitive else {
            continue;
        };
        for tri in mesh.indices.chunks_exact(3) {
            let [a, b, c] = [0, 1, 2].map(|i| mesh.vertices[tri[i] as usize]);
            let bounds = Rect::from_points(&[a.pos, b.pos, c.pos]).intersect(item.clip_rect);
            let cross = |a: Vec2, b: Vec2| a.x * b.y - a.y * b.x;
            let det = cross(b.pos - a.pos, c.pos - a.pos);
            if det.abs() < 1e-6 {
                continue;
            }
            for y in bounds.top() as usize..(bounds.bottom().ceil() as usize).min(h) {
                for x in bounds.left() as usize..(bounds.right().ceil() as usize).min(w) {
                    let p = pos2(x as f32 + 0.5, y as f32 + 0.5) - a.pos;
                    let v = cross(p, c.pos - a.pos) / det;
                    let u = cross(b.pos - a.pos, p) / det;
                    let z = 1. - v - u;
                    if z < 0. || v < 0. || u < 0. {
                        continue;
                    }
                    let uv = a.uv.to_vec2() * z + b.uv.to_vec2() * v + c.uv.to_vec2() * u;
                    let alpha = tex.pixels[(uv.y * tex.size[1] as f32) as usize * tex.size[0]
                        + (uv.x * tex.size[0] as f32) as usize]
                        .a() as f32
                        / 255.;
                    let col = |i: usize| {
                        alpha
                            * (a.color[i] as f32 * z
                                + b.color[i] as f32 * v
                                + c.color[i] as f32 * u)
                    };
                    for j in 0..3 {
                        let k = 54 + ((h - 1 - y) * w + x) * 3 + j;
                        bytes[k] = (col(2 - j) + bytes[k] as f32 * (1. - col(3) / 255.)) as u8;
                    }
                }
            }
        }
    }
    std::fs::write("target/preview.bmp", bytes).unwrap();
}
#[test]
fn drag_markers() {
    for (idx, from, to, want) in [
        (0, pos2(260., 126.), pos2(236., 126.), -32.),
        (1, pos2(332., 197.), pos2(356., 197.), -12.),
    ] {
        let ctx = Context::default();
        let mut values = [-28., -16., 9., 12., 180.];
        for events in [
            vec![],
            vec![
                Event::PointerMoved(from),
                Event::PointerButton {
                    pos: from,
                    button: PointerButton::Primary,
                    pressed: true,
                    modifiers: Modifiers::NONE,
                },
            ],
            vec![Event::PointerMoved(to)],
        ] {
            let _ = ctx.run_ui(
                RawInput {
                    events,
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(WIDTH, HEIGHT))),
                    ..Default::default()
                },
                |ui| {
                    draw(ui, values, [-90., -90., 0.], |i, v, _| values[i] = v);
                },
            );
        }
        assert_eq!(values[idx], want);
    }
}
#[test]
fn threshold_slider() {
    let ctx = Context::default();
    let mut v = [-45., -19., 24., 12., 180.];
    let mut frame = |events| {
        let _ = ctx.run_ui(
            RawInput {
                events,
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(WIDTH, HEIGHT))),
                ..Default::default()
            },
            |ui| draw(ui, v, [-30., -24., 6.], |i, n, _| v[i] = n),
        );
    };
    let click = |pos, pressed| {
        vec![
            Event::PointerMoved(pos),
            Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            },
        ]
    };
    frame(vec![]);

    frame(click(pos2(250., 273.), true));
    frame(click(pos2(250., 273.), false));
    assert!((v[0] + 40.46).abs() < 0.2);
}
