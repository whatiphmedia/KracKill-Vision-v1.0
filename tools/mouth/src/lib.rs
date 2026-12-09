//! KracKill$ Vision · mouth: the CHIMERA head's articulation without its sound.
//!
//! Only CHIMERA's (MIT, Jameson Hodge) phonetics and anatomy are used: words → phonemes (CMUdict),
//! phonemes → articulator gestures fitted to each word's start and end, the articulators'
//! dynamics, and the vocal tract's outlines for the 3D head. No airway acoustics, no synthesis.
//!
//! JS calls go through one JSON buffer: `mouth_alloc` → write UTF-8 → call → read
//! `mouth_out_ptr` / `mouth_out_len`.

use chimera::anatomy::human::{ArticKey, BodyMix, HumanArtic, HumanFrame, HumanVocalTract, NEUTRAL};
use chimera::control::articulators::ArticulatorBank;
use chimera::control::score::{Blended, GestureScore, N_CONTROL};
use chimera::phonetics::english::EnglishG2P;
use chimera::phonetics::planner::{plan_utterance, PlanOptions};
use serde::Deserialize;
use serde_json::{json, Value};

/// control rate of the articulators (the voice runs them at a similar rate)
const DT: f64 = 1.0 / 240.0;

struct State {
    g2p: EnglishG2P,
    body: BodyMix,
    tract: HumanVocalTract,
    score: GestureScore,
    artic: ArticulatorBank,
    blend: [Blended; N_CONTROL],
    t: f64,
    out: Vec<u8>,
    a: Vec<f64>,
}

static mut ST: Option<State> = None;

#[allow(static_mut_refs)]
fn st() -> &'static mut State {
    unsafe {
        if ST.is_none() {
            chimera::init();
            let body = BodyMix::MALE;
            ST = Some(State { g2p: EnglishG2P::new(), body, tract: HumanVocalTract::new(body.body()), score: GestureScore::new(), artic: ArticulatorBank::new(), blend: [Blended::default(); N_CONTROL], t: 0.0, out: Vec::new(), a: vec![0.0; 17] });
        }
        ST.as_mut().unwrap()
    }
}

fn put(v: Value) -> u32 {
    let s = st();
    s.out = serde_json::to_vec(&v).unwrap_or_default();
    s.out.len() as u32
}

#[unsafe(no_mangle)]
pub extern "C" fn mouth_alloc(n: usize) -> *mut u8 {
    let mut v = Vec::<u8>::with_capacity(n);
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn mouth_free(p: *mut u8, n: usize) {
    unsafe { drop(Vec::from_raw_parts(p, 0, n)) }
}

#[unsafe(no_mangle)]
pub extern "C" fn mouth_out_ptr() -> *const u8 {
    st().out.as_ptr()
}

#[unsafe(no_mangle)]
pub extern "C" fn mouth_out_len() -> usize {
    st().out.len()
}

unsafe fn text<'a>(p: *const u8, n: usize) -> &'a str {
    unsafe { std::str::from_utf8(std::slice::from_raw_parts(p, n)).unwrap_or("") }
}

/// CMUdict text (as CHIMERA ships it). Without it, words are spelled out by letter-to-sound rules.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mouth_dict(p: *const u8, n: usize) -> u32 {
    let s = st();
    s.g2p.load_dict(unsafe { text(p, n) });
    s.g2p.is_loaded() as u32
}

#[derive(Deserialize)]
struct Word {
    w: String,
    t0: f64,
    t1: f64,
}

#[derive(Deserialize)]
struct PlanIn {
    words: Vec<Word>,
    #[serde(default)]
    female: f64,
    #[serde(default)]
    child: f64,
}

/// `{words:[{w,t0,t1}], female, child}` → each word's phonemes planned to fill its own span.
/// Returns the phoneme timeline (for labels) as JSON.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mouth_plan(p: *const u8, n: usize) -> u32 {
    let s = st();
    let inp: PlanIn = match serde_json::from_str(unsafe { text(p, n) }) {
        Ok(v) => v,
        Err(e) => return put(json!({ "error": e.to_string() })),
    };
    let body = BodyMix::new(inp.female, inp.child);
    if body != s.body {
        s.body = body;
        s.tract = HumanVocalTract::new(body.body());
    }
    s.score.clear();
    let mut segs_out = Vec::new();
    for w in inp.words.iter() {
        let span = w.t1 - w.t0;
        if !(span > 0.02) {
            continue;
        }
        let segs = s.g2p.word(&w.w, true);
        if segs.is_empty() {
            continue;
        }
        // natural length at the default rate, then the rate that fits the word's own span
        let o = PlanOptions { body, t0: 0.0, ..Default::default() };
        let nat = plan_utterance(&segs, &o).end;
        let rate = if nat > 0.0 { (nat / span).clamp(0.35, 4.0) } else { 1.0 };
        let plan = plan_utterance(&segs, &PlanOptions { body, t0: w.t0, rate: Some(rate), ..Default::default() });
        s.score.add_all(&plan.gestures);
        for g in plan.segments {
            segs_out.push(json!([g.ipa, g.t0, g.t1]));
        }
    }
    s.t = -1.0;
    put(json!({ "gestures": s.score.size(), "segments": segs_out }))
}

fn reset(s: &mut State) {
    s.artic = ArticulatorBank::new();
    // the mouth at rest: closed, as between words
    let mut rest = chimera::anatomy::human::ArticPatch::default();
    rest.set(ArticKey::Jaw, 0.0);
    rest.set(ArticKey::LipAp, 0.0);
    s.artic.snap(&rest);
}

/// The articulators at time `t` (s). Played forward they run their own dynamics step by step;
/// a seek replays the last 0.6 s so the motion arrives as it would have.
/// Returns the 17 articulator values (CHIMERA's ArticKey order) at `mouth_artic_ptr`.
#[unsafe(no_mangle)]
pub extern "C" fn mouth_step(t: f64) -> u32 {
    let s = st();
    if s.t < 0.0 || t < s.t || t - s.t > 0.6 {
        reset(s);
        s.t = (t - 0.6).max(-0.6);
    }
    while s.t + DT <= t {
        s.t += DT;
        if s.score.size() > 0 {
            s.score.blend_all(s.t, &mut s.blend);
            s.artic.step(DT, Some(&s.blend[..]), 0.05);
        } else {
            s.artic.step(DT, None, 1.0);
        }
    }
    for k in ArticKey::ALL {
        s.a[k.index()] = s.artic.x.get(k);
    }
    17
}

#[unsafe(no_mangle)]
pub extern "C" fn mouth_artic_ptr() -> *const f64 {
    st().a.as_ptr()
}

/// The head's outlines for the current articulators, `jaw_gain` scaling the jaw opening (the
/// vocal level's say), as CHIMERA's HumanFrame JSON.
#[unsafe(no_mangle)]
pub extern "C" fn mouth_frame(jaw_gain: f64) -> u32 {
    let s = st();
    let mut a: HumanArtic = s.artic.x;
    a.jaw *= jaw_gain;
    let f: HumanFrame = s.tract.compute_new(&a);
    put(json!({ "frame": f, "artic": a }))
}

/// The head's outlines for any articulation (JSON, CHIMERA's HumanArtic): the renderer's rest pose.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mouth_frame_for(p: *const u8, n: usize) -> u32 {
    let s = st();
    let a: HumanArtic = match serde_json::from_str(unsafe { text(p, n) }) {
        Ok(v) => v,
        Err(e) => return put(json!({ "error": e.to_string() })),
    };
    let f: HumanFrame = s.tract.compute_new(&a);
    put(json!({ "frame": f }))
}

/// The neutral articulators and the body, for the renderer's rest pose.
#[unsafe(no_mangle)]
pub extern "C" fn mouth_rest() -> u32 {
    let s = st();
    let f: HumanFrame = s.tract.compute_new(&NEUTRAL);
    put(json!({ "frame": f, "artic": NEUTRAL, "body": s.tract.body }))
}
