//! The butt: a fart. A short, chaotic laryngeal burst through a closed, low-pressure tract,
//! shaped by the cheeks (the oral tube) and the sphincter (the glottal source). Built on the
//! mammal airway the alligator uses.

use super::build::{CMH2O, fill_areas};
use super::mammal::{MammalAirway, MammalSpec, mammal_airway, mammal_noise, step_glottis};
use super::types::{CallDef, CallKey, CreatureDef, CreatureGroup, CreatureSim, ParamDef};
use crate::airway::network::{AirwayNetwork, Tube};
use crate::math::js_min;

const PITCH: usize = 0; // sphincter pitch (Hz)
const TENSION: usize = 1; // sphincter tension: 0 = loose and flappy, 1 = tight and buzzy
const PRESSURE: usize = 2; // push (cmH2O)
const CHEEKS: usize = 3; // cheek openness: 0 = clenched (high pitched), 1 = spread (deep, wet)
const FLUTTER: usize = 4; // wet sputter: amplitude and jitter
const CLENCH: usize = 5;     // 0 = relaxed, 1 = fully clenched shut
const REGULARITY: usize = 6; // 0 = sputtering and chaotic, 1 = steady
const SPEED: usize = 7;      // multiplies push: 0.3 = slow, 2 = fast

pub struct Butt {
    a: MammalAirway,
    tubes: Vec<(&'static str, Tube)>,
    velum: usize,
}

fn create(fs: f64) -> Box<dyn CreatureSim> {
    let mut a = mammal_airway(
        fs,
        MammalSpec {
            trachea: (30.0, 6.0),
            pharynx: (18.0, 7.0),
            oral: (24.0, 6.0),
            nasal: Some((26.0, 1.8)),
            wall: None,
            wall_radiation: Some(1.0),
            coarse: Some(1.3),
            nasal_radiates: None,
        },
        |_, _| {},
    );
    a.glottis_src.threshold = 1.5 * CMH2O;
    let nasal = a.nasal.expect("butt has a nasal tube");
    let velum = a.velum.expect("butt has a velum");
    let tubes = vec![("trachea", a.trachea), ("pharynx", a.pharynx), ("oral", a.oral), ("nasal", nasal)];
    Box::new(Butt { a, tubes, velum })
}

impl CreatureSim for Butt {
    fn net(&self) -> Option<&AirwayNetwork> {
        Some(&self.a.net)
    }
    fn net_mut(&mut self) -> Option<&mut AirwayNetwork> {
        Some(&mut self.a.net)
    }
    fn tubes(&self) -> &[(&'static str, Tube)] {
        &self.tubes
    }
    fn gain(&self) -> f64 {
        2.8e-7
    }
    fn control(&mut self, p: &[f64], gate: f64, _dt: f64) {
        let a = &mut self.a;
        let flutter = p[FLUTTER];

        // Tension: square-root curve, so the low and middle range closes the glottis more.
        let t = p[TENSION].sqrt();
        let clench = p[CLENCH];
        let reg = p[REGULARITY];
        let speed = p[SPEED];

        // Push: the lungs are the pressure source, scaled by the gate so it only sounds when held.
        a.net.set_fixed_pressure(a.lungs, p[PRESSURE] * speed * CMH2O * gate);

        // Sphincter: tighter = more closed, buzzier source. Looser = more airflow noise.

        let g = &mut a.glottis_src.params;
        g.f0 = p[PITCH];
        g.amplitude = 0.7 + 0.3 * t;
        // Clench goes all the way to zero abduction, so the glottis can fully close.
        g.abduction = (0.6 * (1.0 - t)) * (1.0 - clench);
        g.open_quotient = 0.35 + 0.3 * (1.0 - t) * (1.0 - clench);
        g.closure_sharpness = 0.6 + 0.4 * t + 0.4 * clench;
        g.effort = 1.0;
        // Regularity: 0 gives heavy chaos, jitter and shimmer. 1 gives almost none.
        let irregular = 1.0 - reg;
        g.chaos = 0.1 + 0.9 * irregular;
        g.jitter = 0.005 + 0.15 * irregular;
        g.shimmer = 0.02 + 0.5 * irregular;
        g.drift = 10.0;

        // Pharynx: fixed. The cheeks shape the oral tube: spread = wide and deep, clenched = narrow.
        let ph_areas = fill_areas(a.pharynx, |_| 7.0, &mut a.phar_area);
        a.net.set_tube_targets(a.pharynx, ph_areas, None, None);
        let c = p[CHEEKS];
        let or_areas = fill_areas(a.oral, |u| if u > 0.85 { 0.5 + 10.0 * c } else { 6.0 }, &mut a.oral_area);
        a.net.set_tube_targets(a.oral, or_areas, None, None);

        // Keep the nasal passage shut: a fart does not come out of the nose.
        a.net.set_port_target(self.velum, 0.05);

        mammal_noise(a, 1e-5 * (0.5 + flutter), Some(4e-6));
    }
    #[inline]
    fn sample(&mut self) -> f64 {
        step_glottis(&mut self.a);
        self.a.net.step()
    }
    fn flush_tiny(&mut self) {
        self.a.glottis_src.flush_tiny();
    }
    fn source_state(&self, out: &mut Vec<(&'static str, f64)>) {
        out.clear();
        out.push(("glottis", js_min(1.0, self.a.glottis_src.area / 1.0)));
    }
}

pub fn def() -> CreatureDef {
    let k = CallKey::new;
    CreatureDef {
        id: "butt",
        name: "Butt",
        latin: "Posterior sphincter",
        group: CreatureGroup::Mammal, // check: alligator uses Reptile; pick the closest existing group
        blurb: "A short, wet, chaotic burst from a loose sphincter, shaped by the cheeks.",
        role: "Comedy, one-shot effects",
        oversample: 2,
        gate_times: None,
        params: vec![
            ParamDef::new("pitch", "Sphincter pitch", 20.0, 2200.0, 70.0).unit("Hz").log().smooth(0.05).pitch(),
            ParamDef::new("tension", "Sphincter tension", 0.0, 1.0, 0.3).smooth(0.05),
            ParamDef::new("pressure", "Push", 3.0, 40.0, 22.0).unit("cmH₂O").smooth(0.03),
            ParamDef::new("cheeks", "Cheek spread", 0.0, 1.0, 0.6).smooth(0.05),
            ParamDef::new("flutter", "Flutter (wet sputter)", 0.0, 1.0, 0.5).smooth(0.04),
            ParamDef::new("clench", "Sphincter clench", 0.0, 1.0, 0.0).smooth(0.05),
            ParamDef::new("regularity", "Regularity", 0.0, 1.0, 0.5).smooth(0.05),
            ParamDef::new("speed", "Airflow speed", 0.3, 2.0, 1.0).smooth(0.03),
        ],
        calls: vec![
            CallDef::new(
                "toot",
                "Toot",
                "One short, clean burst",
                None,
                vec![
                    k(0.0, &[("gate", 0.0), ("flutter", 0.1), ("tension", 0.4)]),
                    k(0.02, &[("gate", 1.0)]),
                    k(0.45, &[("gate", 1.0)]),
                    k(0.55, &[("gate", 0.0)]),
                ],
            ),
            CallDef::new(
                "sputter",
                "Sputter",
                "Wet, stuttering double burst",
                None,
                vec![
                    k(0.0, &[("gate", 0.0), ("flutter", 0.9), ("tension", 0.2), ("cheeks", 0.8)]),
                    k(0.02, &[("gate", 1.0)]),
                    k(0.3, &[("gate", 0.2)]),
                    k(0.35, &[("gate", 1.0)]),
                    k(0.75, &[("gate", 0.2)]),
                    k(0.8, &[("gate", 0.0)]),
                ],
            ),
            CallDef::new(
                "squeak",
                "Squeak",
                "Tight sphincter, high and quick",
                None,
                vec![
                    k(0.0, &[("gate", 0.0), ("tension", 0.95), ("pitch", 180.0), ("cheeks", 0.1), ("flutter", 0.2)]),
                    k(0.02, &[("gate", 1.0)]),
                    k(0.28, &[("gate", 1.0)]),
                    k(0.35, &[("gate", 0.0)]),
                ],
            ),
        ],
        events: vec![],
        create,
    }
    .resolved()
}

