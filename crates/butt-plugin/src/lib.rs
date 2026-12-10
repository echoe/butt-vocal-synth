//! The butt as a plugin: MIDI notes hold a fart, or fire a call. A separate CLAP/VST3/AU
//! from CHIMERA, so its parameters and saved state are its own.

use std::sync::Arc;

use chimera::creatures::{CREATURES, CreatureDef, CreatureVoice};
use chimera::math::midi_to_hz;
use nih_plug::prelude::*;
use nih_plug::plugin::vst3::Vst3Plugin;
use nih_plug::wrapper::vst3::subcategories::Vst3SubCategory;
use nih_plug_egui::{create_egui_editor, egui, EguiState};

/// Below this the airway may be unstable; stay silent rather than fail the scan.
/// (Chosen to match CHIMERA's core. Lower it only after checking the butt at that rate.)
const MIN_SAMPLE_RATE: f64 = 32000.0;
const BUTT_ID: &str = "butt";

// Indices into the butt's `params`, in the order `butt::def()` lists them. Must match butt.rs.
const PITCH: usize = 0;
const TENSION: usize = 1;
const PRESSURE: usize = 2;
const CHEEKS: usize = 3;
const FLUTTER: usize = 4;
const CLENCH: usize = 5;
const REGULARITY: usize = 6;
const SPEED: usize = 7;

/// Notes below this fire calls; notes at or above it hold a fart at that pitch.
const SPLIT: u8 = 04; // the lowest notes
const CALLS: [(u8, &str); 3] = [(01, "toot"), (02, "sputter"), (03, "squeak")];

fn knob(name: &str, min: f32, max: f32, default: f32) -> FloatParam {
    FloatParam::new(name, default, FloatRange::Linear { min, max }).with_smoother(SmoothingStyle::Linear(20.0))
}

#[derive(Params)]
pub struct ButtParams {
    #[persist = "editor-state"]
    pub editor_state: Arc<EguiState>,
    #[id = "gain"]
    pub gain: FloatParam,
    #[id = "pitch"]
    pub pitch: FloatParam,
    #[id = "tension"]
    pub tension: FloatParam,
    #[id = "pressure"]
    pub pressure: FloatParam,
    #[id = "cheeks"]
    pub cheeks: FloatParam,
    #[id = "flutter"]
    pub flutter: FloatParam,
    #[id = "clench"]
    pub clench: FloatParam,
    #[id = "regularity"]
    pub regularity: FloatParam,
    #[id = "speed"]
    pub speed: FloatParam,
}

impl Default for ButtParams {
    fn default() -> Self {
        Self {
            editor_state: EguiState::from_size(440, 560),
            gain: FloatParam::new("Gain", 0.0, FloatRange::Linear { min: -30.0, max: 12.0 })
                .with_smoother(SmoothingStyle::Linear(20.0))
                .with_unit(" dB"),
            pitch: FloatParam::new("Sphincter Pitch", 70.0, FloatRange::Skewed { min: 20.0, max: 2200.0, factor: FloatRange::skew_factor(-1.0) })
                .with_smoother(SmoothingStyle::Linear(20.0))
                .with_unit(" Hz"),
            tension: knob("Sphincter Tension", 0.0, 1.0, 0.3),
            pressure: knob("Push", 3.0, 40.0, 22.0).with_unit(" cmH2O"),
            cheeks: knob("Cheek Spread", 0.0, 1.0, 0.6),
            flutter: knob("Flutter", 0.0, 1.0, 0.5),
            clench: knob("Sphincter Clench", 0.0, 1.0, 0.0),
            regularity: knob("Regularity", 0.0, 1.0, 0.5),
            speed: knob("Airflow Speed", 0.3, 2.0, 1.0),
        }
    }
}

/// The butt's parameter values, by index into its `params`.
fn controls(p: &ButtParams, sounding: Option<u8>) -> [(usize, f64); 8] {
    let pitch = sounding.map_or(p.pitch.value() as f64, |n| midi_to_hz(n as f64));
    [
        (PITCH, pitch),
        (TENSION, p.tension.value() as f64),
        (PRESSURE, p.pressure.value() as f64),
        (CHEEKS, p.cheeks.value() as f64),
        (FLUTTER, p.flutter.value() as f64),
        (CLENCH, p.clench.value() as f64),
        (REGULARITY, p.regularity.value() as f64),
        (SPEED, p.speed.value() as f64),
    ]
}

pub struct Butt {
    params: Arc<ButtParams>,
    voice: Option<CreatureVoice>,
    /// pitched keys held, oldest first; the newest one sets the pitch
    held: Vec<u8>,
    /// the voice produced a non-finite sample: silent until re-activated
    faulted: bool,
}

impl Default for Butt {
    fn default() -> Self {
        Self { params: Arc::new(ButtParams::default()), voice: None, held: Vec::with_capacity(128), faulted: false }
    }
}

/// Look up the butt once, from the registry; `CREATURES` lives for the whole program.
fn butt_def() -> &'static CreatureDef {
    chimera::creatures::init();
    CREATURES.iter().find(|d| d.id == BUTT_ID).expect("the butt creature is registered")
}

/// Set a param from a drag. Begin and end each frame so the host sees a gesture.
fn set(setter: &ParamSetter, p: &FloatParam, v: f32, lo: f32, hi: f32) {
    setter.begin_set_parameter(p);
    setter.set_parameter(p, v.clamp(lo, hi));
    setter.end_set_parameter(p);
}

/// The drawing, with drag handles that match the web ButtPad:
/// sphincter (tension and pitch), left and right cheeks (spread), crack (push and flutter).
fn butt_pad(ui: &mut egui::Ui, p: &ButtParams, s: &ParamSetter) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(360.0, 240.0), egui::Sense::hover());
    let painter = ui.painter_at(rect);
    let c = rect.center();
    let spread = 6.0 + p.cheeks.value() * 20.0;
    let skin = egui::Color32::from_rgb(232, 162, 124);
    let cheek = egui::Color32::from_rgb(240, 184, 152);
    let line = egui::Stroke::new(2.0_f32, egui::Color32::from_rgb(122, 74, 51));

    // Body and cheeks
    painter.rect_filled(egui::Rect::from_center_size(c, egui::vec2(260.0, 170.0)), 80.0, skin);
    let left_c = c + egui::vec2(-50.0 - spread, 0.0);
    let right_c = c + egui::vec2(50.0 + spread, 0.0);
    painter.circle_filled(left_c, 60.0, cheek);
    painter.circle_filled(right_c, 60.0, cheek);
    painter.line_segment([c + egui::vec2(0.0, -80.0), c + egui::vec2(0.0, 80.0)], line);

    // Left cheek: dragging left spreads it
    let r = ui.interact(
        egui::Rect::from_center_size(left_c, egui::vec2(120.0, 120.0)),
        ui.id().with("left_cheek"),
        egui::Sense::drag(),
    );
    if r.dragged() {
        let v = p.cheeks.value() - r.drag_delta().x / 150.0;
        set(s, &p.cheeks, v, 0.0, 1.0);
    }

    // Right cheek: dragging right spreads it
    let r = ui.interact(
        egui::Rect::from_center_size(right_c, egui::vec2(120.0, 120.0)),
        ui.id().with("right_cheek"),
        egui::Sense::drag(),
    );
    if r.dragged() {
        let v = p.cheeks.value() + r.drag_delta().x / 150.0;
        set(s, &p.cheeks, v, 0.0, 1.0);
    }

    // Crack: up/down is push, sideways is flutter
    let r = ui.interact(
        egui::Rect::from_center_size(c, egui::vec2(24.0, 170.0)),
        ui.id().with("crack"),
        egui::Sense::drag(),
    );
    if r.dragged() {
        let d = r.drag_delta();
        set(s, &p.pressure, p.pressure.value() - d.y * 0.1, 3.0, 40.0);
        set(s, &p.flutter, p.flutter.value() + d.x / 150.0, 0.0, 1.0);
    }

    // Sphincter handle: sideways is tension, up/down is pitch on a log scale
    let handle = c + egui::vec2(0.0, 0.0);
    let r = ui.interact(
        egui::Rect::from_center_size(handle, egui::vec2(28.0, 28.0)),
        ui.id().with("sphincter"),
        egui::Sense::drag(),
    );
    painter.circle_filled(handle, 9.0, egui::Color32::from_rgb(192, 80, 77));
    if r.dragged() {
        let d = r.drag_delta();
        set(s, &p.tension, p.tension.value() + d.x / 200.0, 0.0, 1.0);
        let hz = p.pitch.value() * (-d.y * 0.01).exp();
        set(s, &p.pitch, hz, 20.0, 2200.0);
    }

    painter.text(
        rect.left_bottom() + egui::vec2(8.0, -8.0),
        egui::Align2::LEFT_BOTTOM,
        format!("{:.0} Hz  push {:.0}", p.pitch.value(), p.pressure.value()),
        egui::FontId::proportional(12.0),
        egui::Color32::from_gray(200),
    );
}

/// Cheap, repeatable pseudo-random value in 0..1 for particle `x`. No rand crate needed.
fn hash(x: f32) -> f32 {
    (x.sin() * 43758.547).fract().abs()
}

/// A plume of particles that comes out of the butt. Its count, speed, spread and wobble
/// follow the knobs, so it changes as you turn them.
fn wind(ui: &mut egui::Ui, p: &ButtParams) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(360.0, 90.0), egui::Sense::hover());
    let painter = ui.painter_at(rect);
    let t = ui.input(|i| i.time) as f32;
    ui.ctx().request_repaint(); // keep the animation running

    let push = ((p.pressure.value() - 3.0) / 37.0).clamp(0.0, 1.0);
    let flutter = p.flutter.value();
    let tension = p.tension.value();
    let regular = p.regularity.value();
    let speed = p.speed.value();

    let spread = 4.0 + 30.0 * (1.0 - tension); // loose sphincter fans out
    let wobble = (1.0 - regular) * flutter * 10.0; // irregular airflow jitters
    let count = 20 + (push * 80.0) as usize;
    let rate = (0.3 + push) * speed * 0.5; // how fast particles travel
    let origin = egui::pos2(rect.left() + 10.0, rect.center().y);

    for i in 0..count {
        let seed = i as f32 + 1.0;
        // Each particle has a life from 0 (leaving the butt) to 1 (faded out).
        let life = (hash(seed) + t * rate).fract();
        let x = origin.x + life * (rect.width() - 20.0);
        let y = origin.y
            + (hash(seed * 2.3) - 0.5) * spread * life
            + (t * 8.0 + seed).sin() * wobble * life;
        let alpha = ((1.0 - life) * 200.0) as u8;
        let radius = 1.5 + 2.5 * life;
        painter.circle_filled(
            egui::pos2(x, y),
            radius,
            egui::Color32::from_rgba_unmultiplied(220, 235, 255, alpha),
        );
    }
}

/// A rotary knob. named dial to not interfere with prev knob. Drag up or down to change the value. Dragging is one undoable gesture,
/// so the host records it as a single change.
fn dial(ui: &mut egui::Ui, setter: &ParamSetter, p: &FloatParam, label: &str) {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(72.0, 96.0), egui::Sense::drag());
    let center = rect.center_top() + egui::vec2(0.0, 30.0);

    if resp.drag_started() {
        setter.begin_set_parameter(p);
    }
    if resp.dragged() {
        let n = (p.unmodulated_normalized_value() - resp.drag_delta().y / 150.0).clamp(0.0, 1.0);
        setter.set_parameter_normalized(p, n);
    }
    if resp.drag_stopped() {
        setter.end_set_parameter(p);
    }

    let painter = ui.painter_at(rect);
    painter.circle_filled(center, 24.0, egui::Color32::from_gray(60));
    painter.circle_stroke(center, 24.0, egui::Stroke::new(1.5_f32, egui::Color32::from_gray(160)));

    // The needle sweeps 270 degrees, from 7 o'clock (min) to 5 o'clock (max).
    let angle = (-135.0 + 270.0 * p.unmodulated_normalized_value()).to_radians();
    let dir = egui::vec2(angle.sin(), -angle.cos());
    painter.line_segment(
        [center + dir * 6.0, center + dir * 20.0],
        egui::Stroke::new(3.0_f32, egui::Color32::WHITE),
    );

    painter.text(
        rect.center_bottom() - egui::vec2(0.0, 2.0),
        egui::Align2::CENTER_BOTTOM,
        format!("{label}\n{:.2}", p.value()),
        egui::FontId::proportional(11.0_f32),
        egui::Color32::from_gray(200),
    );
}


impl Plugin for Butt {
    const NAME: &'static str = "Butt";
    const VENDOR: &'static str = "CHIMERA";
    const URL: &'static str = "https://github.com/jamesondh/chimera-vocal-synth";
    const EMAIL: &'static str = "";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[AudioIOLayout {
        main_input_channels: None,
        main_output_channels: NonZeroU32::new(1),
        ..AudioIOLayout::const_default()
    }];
    const MIDI_INPUT: MidiConfig = MidiConfig::Basic;
    const SAMPLE_ACCURATE_AUTOMATION: bool = false;

    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        let params = self.params.clone();
        create_egui_editor(
            self.params.editor_state.clone(),
            (),
            |_, _| {},
            move |ctx, setter, _| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    butt_pad(ui, &params, setter);
                    wind(ui, &params);
                    ui.horizontal_wrapped(|ui| {
                        dial(ui, setter, &params.pitch, "Pitch");
                        dial(ui, setter, &params.tension, "Tension");
                        dial(ui, setter, &params.pressure, "Push");
                        dial(ui, setter, &params.cheeks, "Cheeks");
                        dial(ui, setter, &params.flutter, "Flutter");
                        dial(ui, setter, &params.clench, "Clench");
                        dial(ui, setter, &params.regularity, "Regularity");
                        dial(ui, setter, &params.speed, "Speed");
                        dial(ui, setter, &params.gain, "Gain");
                    });
                });
            },
        )
    }

    // Runs on activation, off the audio thread. Allocates, which is allowed here.
    fn initialize(&mut self, _layout: &AudioIOLayout, config: &BufferConfig, _context: &mut impl InitContext<Self>) -> bool {
        let fs = config.sample_rate as f64;
        self.voice = (fs >= MIN_SAMPLE_RATE).then(|| CreatureVoice::new(butt_def(), fs, &controls(&self.params, None)));
        self.faulted = false;
        self.held.clear();
        true
    }

    fn reset(&mut self) {
        self.held.clear();
        if let Some(v) = self.voice.as_mut() {
            v.set_gate(0.0);
            v.stop_call();
        }
    }

    fn process(&mut self, buffer: &mut Buffer, _aux: &mut AuxiliaryBuffers, context: &mut impl ProcessContext<Self>) -> ProcessStatus {
        let n = buffer.samples();
        let out = buffer.as_slice();
        let mono = &mut out[0][..n];
        let params = self.params.clone();
        let Self { voice, held, faulted, .. } = self;

        let Some(voice) = voice.as_mut().filter(|_| !*faulted) else {
            mono.fill(0.0);
            return ProcessStatus::KeepAlive;
        };

        voice.set_params(&controls(&params, held.last().copied()));

        // Split the block at each note, so it starts on its sample.
        let mut at = 0;
        while let Some(ev) = context.next_event() {
            let t = (ev.timing() as usize).min(n);
            if t > at {
                voice.render(&mut mono[at..t]);
                at = t;
            }
            match ev {
                NoteEvent::NoteOn { note, .. } if note < SPLIT => {
                    if let Some((_, id)) = CALLS.iter().find(|(k, _)| *k == note) {
                        voice.play_call_id(id, None, 1.0);
                    }
                }
                NoteEvent::NoteOn { note, .. } => {
                    held.retain(|&k| k != note);
                    held.push(note);
                    voice.set_gate(1.0);
                    voice.set_params(&controls(&params, held.last().copied()));
                }
                NoteEvent::NoteOff { note, .. } if note >= SPLIT => {
                    held.retain(|&k| k != note);
                    if held.is_empty() {
                        voice.set_gate(0.0);
                    } else {
                        voice.set_params(&controls(&params, held.last().copied()));
                    }
                }
                _ => {}
            }
        }
        if at < n {
            voice.render(&mut mono[at..n]);
        }

        // Non-finite output means the airway went unstable: silence for good, not NaN on the bus.
        if !mono.iter().all(|x| x.is_finite()) {
            *faulted = true;
            mono.fill(0.0);
            return ProcessStatus::KeepAlive;
        }
        for x in mono.iter_mut() {
            *x *= util::db_to_gain_fast(params.gain.smoothed.next());
        }
        ProcessStatus::KeepAlive
    }
}

impl ClapPlugin for Butt {
    const CLAP_ID: &'static str = "com.github.jamesondh.butt";
    const CLAP_DESCRIPTION: Option<&'static str> = Some("A fart, from the CHIMERA airway");
    const CLAP_MANUAL_URL: Option<&'static str> = Some(Self::URL);
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[ClapFeature::Instrument, ClapFeature::Synthesizer, ClapFeature::Mono];
}

impl Vst3Plugin for Butt {
    const VST3_CLASS_ID: [u8; 16] = *b"ButtVocalSynth01";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = &[Vst3SubCategory::Instrument, Vst3SubCategory::Synth];
}

nih_export_clap!(Butt);

#[cfg(not(target_os = "macos"))]
#[allow(semicolon_in_expressions_from_macros)]
nih_export_vst3!(Butt);

#[cfg(target_os = "macos")]
clap_wrapper::export_vst3!();

#[cfg(target_os = "macos")]
clap_wrapper::export_auv2!();

