use nice_plug::prelude::*;
use nice_plug_egui::{EguiEditor, EguiEditorState, RepaintNotifier, create_egui_editor};
use std::sync::Arc;
mod dsp;
mod editor;

use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
#[derive(Params)]
struct Parameters {
    #[id = "gate"]
    low: FloatParam,
    #[id = "high"]
    high: FloatParam,
    #[id = "lift"]
    lift: FloatParam,
    #[id = "cut"]
    cut: FloatParam,
    #[id = "speed"]
    speed: FloatParam,
    meters: [AtomicU32; 3],
}
impl Default for Parameters {
    fn default() -> Self {
        let db = |name, v, min, max| {
            FloatParam::new(name, v, FloatRange::Linear { min, max })
                .with_step_size(0.1)
                .with_unit(" dB")
        };
        Self {
            low: db("Reduce below", -45., -60., -3.),
            high: db("Cut above", -19., -54., -3.),
            lift: db("Max lift", 24., 0., 24.),
            cut: db("Max cut", 12., 0., 24.),
            speed: FloatParam::new(
                "Response",
                180.,
                FloatRange::Linear {
                    min: 20.,
                    max: 800.,
                },
            )
            .with_step_size(1.)
            .with_unit(" ms"),
            meters: [(-90f32), -90., 0.].map(|v| AtomicU32::new(v.to_bits())),
        }
    }
}
impl Parameters {
    fn values(&self) -> [&FloatParam; 5] {
        [&self.low, &self.high, &self.lift, &self.cut, &self.speed]
    }
    fn publish(&self, m: [f32; 3]) {
        for (p, v) in self.meters.iter().zip(m) {
            p.store(v.to_bits(), Relaxed);
        }
    }
}
#[derive(Default)]
struct FreeLevel {
    params: Arc<Parameters>,
    engine: Option<dsp::Engine>,
}
impl Plugin for FreeLevel {
    const NAME: &'static str = "FreeLevel";
    const VENDOR: &'static str = "FreeTone";
    const URL: &'static str = "";
    const EMAIL: &'static str = "";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");
    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[
        AudioIOLayout {
            main_input_channels: NonZeroU32::new(2),
            main_output_channels: NonZeroU32::new(2),
            ..AudioIOLayout::const_default()
        },
        AudioIOLayout {
            main_input_channels: NonZeroU32::new(1),
            main_output_channels: NonZeroU32::new(1),
            ..AudioIOLayout::const_default()
        },
    ];
    type Editor = EguiEditor<editor::Panel>;
    type SysExMessage = ();
    type BackgroundTask = ();
    const SAMPLE_ACCURATE_AUTOMATION: bool = true;
    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }
    fn editor(&mut self, _: AsyncExecutor<Self>) -> Option<Self::Editor> {
        create_egui_editor(
            EguiEditorState::from_size(
                nice_plug::editor::dpi::LogicalSize::new(editor::WIDTH, editor::HEIGHT),
                1.,
            ),
            RepaintNotifier::new(),
            Default::default(),
            editor::Panel::new(self.params.clone()),
        )
    }
    fn activate(
        &mut self,
        _layout: &AudioIOLayout,
        b: &BufferConfig,
        c: &mut impl ActivateContext<Self>,
    ) -> bool {
        c.set_latency_samples(0);
        self.engine = Some(dsp::Engine::new(b.sample_rate));
        true
    }
    fn reset(&mut self) {
        if let Some(engine) = &mut self.engine {
            engine.reset();
            self.params.publish([-90., -90., 0.]);
        }
    }
    fn process(
        &mut self,
        buffer: &mut Buffer,
        _: &mut AuxiliaryBuffers,
        _: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        if let Some(engine) = &mut self.engine {
            let levels = engine.process(buffer.as_slice(), self.params.values().map(|p| p.value()));
            self.params.publish(levels);
        }
        ProcessStatus::Normal
    }
}
impl Vst3Plugin for FreeLevel {
    const VST3_CLASS_ID: [u8; 16] = *b"FreeLevelFx00001";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] =
        &[Vst3SubCategory::Fx, Vst3SubCategory::Dynamics];
}
nice_export_vst3!(FreeLevel);
