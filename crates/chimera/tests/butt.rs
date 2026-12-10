//! Behaviour tests for the `butt` creature. The generic contracts (no audio-path allocation,
//! call keys resolve) already run for every creature in `creature_realtime.rs`; these checks
//! are specific to the butt.

use chimera::creatures::{CREATURES, CreatureDef, CreatureVoice};

// Param indices, in the order they appear in `butt::def()`.
const PITCH: usize = 0;
const TENSION: usize = 1;
const PRESSURE: usize = 2;
const CHEEKS: usize = 3;
const FLUTTER: usize = 4;

fn butt() -> &'static CreatureDef {
    CREATURES
        .iter()
        .find(|d| d.id == "butt")
        .expect("the butt creature is registered in CREATURES")
}

fn rms(x: &[f32]) -> f64 {
    (x.iter().map(|&s| (s as f64) * (s as f64)).sum::<f64>() / x.len() as f64).sqrt()
}

fn render_gated(gate: f64, n: usize) -> Vec<f32> {
    let def = butt();
    let fs = 48000.0;
    let mut v = CreatureVoice::new(def, fs, &[]);
    // Warm up so the first (startup) transient is not measured.
    let mut warm = vec![0.0f32; 4096];
    v.render(&mut warm);
    v.set_gate(gate);
    let mut out = vec![0.0f32; n];
    for chunk in out.chunks_mut(256) {
        v.render(chunk);
    }
    out
}

#[test]
fn butt_is_registered_with_expected_params_and_calls() {
    let def = butt();
    let ids: Vec<&str> = def.params.iter().map(|p| p.key).collect();
    assert_eq!(ids, ["pitch", "tension", "pressure", "cheeks", "flutter"]);
    assert_eq!(def.params[PITCH].key, "pitch");
    assert_eq!(def.params[PRESSURE].key, "pressure");

    let call_ids: Vec<&str> = def.calls.iter().map(|c| c.id).collect();
    assert_eq!(call_ids, ["toot", "sputter", "squeak"]);
}

#[test]
fn param_defaults_lie_inside_their_ranges() {
    for p in &butt().params {
        assert!(
            p.min <= p.default && p.default <= p.max,
            "{}: default {} outside [{}, {}]",
            p.key,
            p.default,
            p.min,
            p.max
        );
    }
}

#[test]
fn gated_toot_is_finite_and_audible() {
    let out = render_gated(1.0, 48000);
    assert!(out.iter().all(|s| s.is_finite()), "output contains NaN or inf");
    assert!(rms(&out) > 0.0, "gated butt produced silence");
}

#[test]
fn gate_off_is_quieter_than_gate_on() {
    let on = rms(&render_gated(1.0, 24000));
    let off = rms(&render_gated(0.0, 24000));
    assert!(
        on > off * 10.0,
        "gate on RMS {on:e} should be well above gate off RMS {off:e}"
    );
}

#[test]
fn push_scales_loudness() {
    let def = butt();
    let fs = 48000.0;
    let level = |push: f64| {
        let mut v = CreatureVoice::new(def, fs, &[(PRESSURE, push)]);
        let mut warm = vec![0.0f32; 4096];
        v.render(&mut warm);
        v.set_gate(1.0);
        let mut out = vec![0.0f32; 24000];
        for chunk in out.chunks_mut(256) {
            v.render(chunk);
        }
        rms(&out)
    };
    let soft = level(def.params[PRESSURE].min);
    let hard = level(def.params[PRESSURE].max);
    assert!(hard > soft, "more push should be louder: soft {soft:e}, hard {hard:e}");
}

#[test]
fn every_call_plays_without_non_finite_output() {
    let def = butt();
    let mut v = CreatureVoice::new(def, 48000.0, &[]);
    let mut buf = vec![0.0f32; 512];
    for (ci, call) in def.calls.iter().enumerate() {
        v.play_call(ci, None, 1.0);
        for _ in 0..200 {
            v.render(&mut buf);
            assert!(buf.iter().all(|s| s.is_finite()), "{} produced non-finite output", call.id);
        }
        v.stop_call();
    }
}

