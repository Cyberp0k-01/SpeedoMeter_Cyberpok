//! SpeedoMeter_Cyberpok for PengVIn: a racing-game style HUD (rev dial, gear, big digital speed) in the
//! bottom-right corner. Look modelled on dx-fh4speed (fh4speed by Akkariin), GPL-3.0.
//! Gear and revs are ESTIMATED from speed; the title has no script native for them here.
//!
//! The script tick asks the game (natives) whether the player is in a vehicle and how fast it goes;
//! the overlay draws the dial. Hidden in the first-person car view (the dashboard has its own),
//! while the pause menu or phone is open, on loading and faded screens, and during cutscenes and
//! character switches where the game reports them.
//! Settings (Pause > PengVIn > Mods > SpeedoMeter_Cyberpok): on/off, mph or km/h; hotkey "Toggle
//! speedometer" (default F6, rebindable there).

use std::f32::consts::PI;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use pengvin_mod::actions::{ActionId, KeyChord};
use pengvin_mod::config::ConfigId;
use pengvin_mod::input as inp;
use pengvin_mod::overlay::Overlay;
use pengvin_mod::{Host, LogLevel, NativeMod, declare_mod};

// 64-bit native hashes for title 1.0.2.1 (same as PengVIn's cheat menu / VISE catalog).
const PLAYER_PED_ID: u64 = 0x6471_F11F_F69D_8A77;
const IS_PED_IN_ANY_VEHICLE: u64 = 0xE2DA_35F4_6685_4298;
const GET_VEHICLE_PED_IS_USING: u64 = 0xE5D1_5782_9F6B_52FE;
const GET_ENTITY_SPEED: u64 = 0x5ACC_207E_0494_5AEF;
const FIRST_PERSON_CAR_CAM: u64 = 0x7A1B_32DF_74B5_2D9A; // IS_CINEMATIC_FIRST_PERSON_VEHICLE_INTERIOR_CAM_RENDERING
const IS_SCREEN_FADED_OUT: u64 = 0x20D0_07B8_0AB8_D37F;
// resolved by name at start (hash unknown to us; skipped if the catalog doesn't know them)
const BY_NAME: [&str; 2] = ["IS_CUTSCENE_PLAYING", "IS_PLAYER_SWITCH_IN_PROGRESS"];

// Pause byte in the title image (game build 1.0.2.1; the same one PengVIn's Villain Wear reads).
/// The title's pause state: 0 running, 1 pause menu or phone, 2 loading/menu transition.
const GAME_PAUSED: usize = 0x0744_6278;

// also resolved by name; the matching indicator is left out if unknown
const EXTRA: [&str; 1] = ["GET_ENTITY_SPEED_VECTOR"];

/// Estimated top speed (m/s) of gears 1..=6.
const GEAR_TOP: [f32; 6] = [12.0, 21.0, 31.0, 43.0, 56.0, 78.0];
const REDLINE: f32 = 7.5; // on the 0..9 rev dial

const MPH_PER_MS: f32 = 2.236_936;
const KMH_PER_MS: f32 = 3.6;

struct Glyph {
    w: f32, // size in 1080p layout units
    h: f32,
    png: &'static [u8],
}
// order: speed digits 0-9, gears 1-6 N R, dial digits 0-9, KMH MPH ABS HBK
const GLYPHS: [Glyph; 32] = [
    Glyph { w: 85.0, h: 105.7, png: include_bytes!("../assets/d0.png") },
    Glyph { w: 55.0, h: 102.3, png: include_bytes!("../assets/d1.png") },
    Glyph { w: 79.0, h: 103.7, png: include_bytes!("../assets/d2.png") },
    Glyph { w: 79.3, h: 105.3, png: include_bytes!("../assets/d3.png") },
    Glyph { w: 72.7, h: 102.3, png: include_bytes!("../assets/d4.png") },
    Glyph { w: 77.3, h: 104.0, png: include_bytes!("../assets/d5.png") },
    Glyph { w: 82.0, h: 105.3, png: include_bytes!("../assets/d6.png") },
    Glyph { w: 64.3, h: 102.3, png: include_bytes!("../assets/d7.png") },
    Glyph { w: 83.0, h: 105.7, png: include_bytes!("../assets/d8.png") },
    Glyph { w: 81.3, h: 105.3, png: include_bytes!("../assets/d9.png") },
    Glyph { w: 26.0, h: 39.3, png: include_bytes!("../assets/g1.png") },
    Glyph { w: 34.3, h: 39.7, png: include_bytes!("../assets/g2.png") },
    Glyph { w: 34.7, h: 40.0, png: include_bytes!("../assets/g3.png") },
    Glyph { w: 35.0, h: 39.3, png: include_bytes!("../assets/g4.png") },
    Glyph { w: 35.3, h: 39.7, png: include_bytes!("../assets/g5.png") },
    Glyph { w: 35.7, h: 40.0, png: include_bytes!("../assets/g6.png") },
    Glyph { w: 35.3, h: 39.3, png: include_bytes!("../assets/gN.png") },
    Glyph { w: 35.3, h: 39.3, png: include_bytes!("../assets/gR.png") },
    Glyph { w: 16.7, h: 23.7, png: include_bytes!("../assets/t0.png") },
    Glyph { w: 11.3, h: 23.3, png: include_bytes!("../assets/t1.png") },
    Glyph { w: 16.0, h: 23.3, png: include_bytes!("../assets/t2.png") },
    Glyph { w: 16.0, h: 23.7, png: include_bytes!("../assets/t3.png") },
    Glyph { w: 16.3, h: 23.3, png: include_bytes!("../assets/t4.png") },
    Glyph { w: 16.7, h: 23.7, png: include_bytes!("../assets/t5.png") },
    Glyph { w: 16.7, h: 23.7, png: include_bytes!("../assets/t6.png") },
    Glyph { w: 13.3, h: 23.3, png: include_bytes!("../assets/t7.png") },
    Glyph { w: 16.0, h: 23.7, png: include_bytes!("../assets/t8.png") },
    Glyph { w: 16.7, h: 23.7, png: include_bytes!("../assets/t9.png") },
    Glyph { w: 51.0, h: 23.3, png: include_bytes!("../assets/KMH.png") },
    Glyph { w: 49.7, h: 23.3, png: include_bytes!("../assets/MPH.png") },
    Glyph { w: 34.7, h: 19.7, png: include_bytes!("../assets/ABS.png") },
    Glyph { w: 36.0, h: 19.7, png: include_bytes!("../assets/HBK.png") },
];
const G_SPEED: usize = 0;
const G_GEAR: usize = 10;
const G_N: usize = 16;
const G_R: usize = 17;
const G_DIAL: usize = 18;
const G_KMH: usize = 28;
const G_MPH: usize = 29;
const G_ABS: usize = 30;
const G_HBK: usize = 31;

/// Draws a glyph into the box; (re)loads it if the host doesn't have it cached.
fn glyph(o: &Overlay, i: usize, x: f32, y: f32, w: f32, h: f32, tint: [f32; 4]) {
    let key = 0x5350_4545_444F_0000u64 + i as u64;
    if !o.image_draw_memory(key, x, y, w, h, tint, false) && o.image_load_memory(key, GLYPHS[i].png).is_some() {
        o.image_draw_memory(key, x, y, w, h, tint, false);
    }
}

#[derive(Clone, Copy, Default)]
struct Car {
    speed_ms: f32,
    reverse: bool,
    handbrake: bool,
    braking: bool,
}

#[derive(Default)]
struct Shown {
    car: Car,
    gear: usize, // 0..6 index into GEAR_TOP
    rpm: f32,    // smoothed, dial units 0..9
    visible: bool,
    at: Option<Instant>, // last script tick; the title stops ticking while paused
    needle: f32, // smoothed, in display units
}

struct Speedo {
    host: Host,
    on: AtomicBool,
    kmh: AtomicBool,
    by_name: [AtomicU32; 2], // low/high halves don't matter: store as index into `hashes`
    hashes: Mutex<[u64; 2]>,
    extra: Mutex<[u64; 1]>,
    shown: Mutex<Shown>,
    last_reason: AtomicU32,
    demo: Mutex<Option<f32>>, // `<data dir>/demo` = a speed in mph to show (screenshots/tests)
}

impl Speedo {
    fn call1(&self, hash: u64, args: &[u64]) -> Option<u64> {
        // SAFETY: called from `tick`, i.e. on the title's script thread; args are plain values.
        unsafe { self.host.natives().call::<1>(hash, args) }.map(|r| r[0])
    }
    fn call2(&self, hash: u64, args: &[u64]) -> Option<[u64; 2]> {
        // SAFETY: as in `call1`.
        unsafe { self.host.natives().call::<2>(hash, args) }
    }
    fn flag(&self, hash: u64, args: &[u64]) -> bool {
        hash != 0 && self.call1(hash, args).is_some_and(|r| r & 0xff != 0)
    }

    fn paused(&self) -> bool {
        let base = self.host.title_base();
        if base == 0 {
            return false;
        }
        let mem = self.host.memory();
        let mut b = [0u8; 1];
        mem.read(base + GAME_PAUSED, &mut b) && b[0] != 0
    }

    /// What the HUD should show this frame: `Ok(car)` or `Err(reason it's hidden)`.
    fn sample(&self) -> Result<Car, u32> {
        if !self.on.load(Ordering::Relaxed) {
            return Err(1);
        }
        if self.paused() {
            return Err(2);
        }
        let ped = self.call2(PLAYER_PED_ID, &[]).ok_or(3u32)?;
        if !self.flag(IS_PED_IN_ANY_VEHICLE, &[ped[0], ped[1], 0, 0, 0]) {
            return Err(4);
        }
        let veh = self.call2(GET_VEHICLE_PED_IS_USING, &[ped[0], ped[1], 0]).ok_or(5u32)?;
        if veh == [0, 0] {
            return Err(5);
        }
        if self.flag(FIRST_PERSON_CAR_CAM, &[]) {
            return Err(6);
        }
        if self.flag(IS_SCREEN_FADED_OUT, &[]) {
            return Err(7);
        }
        let named = *self.hashes.lock().unwrap();
        if named.iter().any(|&h| self.flag(h, &[])) {
            return Err(8);
        }
        let speed = self.call1(GET_ENTITY_SPEED, &[veh[0], veh[1]]).map_or(0.0, |r| f32::from_bits(r as u32));
        let speed_ms = if speed.is_finite() { speed.abs() } else { 0.0 };

        let [vector_hash] = *self.extra.lock().unwrap();
        // relative speed vector: three 8-byte cells, y is forward
        let forward = (vector_hash != 0)
            // SAFETY: as in `call1`.
            .then(|| unsafe { self.host.natives().call::<3>(vector_hash, &[veh[0], veh[1], 1]) })
            .flatten()
            .map(|r| f32::from_bits(r[1] as u32));
        let reverse = forward.is_some_and(|y| y < -0.5);

        // handbrake and brake come from the default controls (the lamps follow your input)
        let input = self.host.input();
        let pad = input.pad_state(0).unwrap_or_default();
        let handbrake = input.is_key_down(inp::VK_SPACE) || pad.buttons & inp::PAD_RIGHT_SHOULDER != 0;
        let braking = !reverse && speed_ms > 2.0 && (input.is_key_down(inp::VK_S) || pad.left_trigger > 0.2);

        Ok(Car { speed_ms, reverse, handbrake, braking })
    }

    fn draw(&self, o: &Overlay) {
        let kmh = self.kmh.load(Ordering::Relaxed);
        if self.paused() {
            return;
        }
        let mut st = self.shown.lock().unwrap();
        let fresh = st.at.is_some_and(|t| t.elapsed() < Duration::from_millis(250));
        if !st.visible || !fresh {
            st.needle = 0.0;
            st.rpm = 0.0;
            return;
        }
        let car = st.car;
        let per = if kmh { KMH_PER_MS } else { MPH_PER_MS };
        st.needle += (car.speed_ms * per - st.needle) * 0.25; // ease so it doesn't jitter
        let lo = if st.gear == 0 { 0.0 } else { GEAR_TOP[st.gear - 1] };
        let part = ((car.speed_ms - lo) / (GEAR_TOP[st.gear] - lo)).clamp(0.0, 1.0);
        let base = if st.gear == 0 { 0.2 } else { 0.45 };
        let previous = st.rpm;
        st.rpm += ((base + (0.97 - base) * part) * 9.0 - st.rpm) * 0.2;
        let (rpm, gear, value) = (st.rpm, st.gear, st.needle.round().clamp(0.0, 999.0) as u32);
        drop(st);

        // layout units are the original CSS pixels (zoom 0.8 on a 1080p screen),
        // measured from the right and bottom edges
        let k = 0.8 * o.height / 1080.0;
        let at = |right: f32, bottom: f32| (o.width - right * k, o.height - bottom * k);
        let (cx, cy) = at(224.0, 224.0);
        // rev dial: 0 at lower left, 230 degrees clockwise to 9
        let polar = |v: f32, r: f32| {
            let a = (240.0 - 230.0 * v / 9.0) * PI / 180.0;
            (cx + r * k * a.cos(), cy - r * k * a.sin())
        };
        let white = [1.0, 1.0, 1.0, 1.0];
        let faint = [1.0, 1.0, 1.0, 0.6];
        let dim = [1.0, 1.0, 1.0, 0.5];
        let shadow = [0.0, 0.0, 0.0, 0.35];
        let green = [63.0 / 255.0, 249.0 / 255.0, 165.0 / 255.0, 1.0];
        let red = [235.0 / 255.0, 30.0 / 255.0, 76.0 / 255.0, 1.0];

        // red zone, then the arc and ticks
        let zone = [242.0 / 255.0, 83.0 / 255.0, 108.0 / 255.0, 0.9];
        for i in 0..24 {
            let v0 = REDLINE + (9.0 - REDLINE) * i as f32 / 24.0;
            let v1 = REDLINE + (9.0 - REDLINE) * (i + 1) as f32 / 24.0;
            let (a, b) = (polar(v0, 130.0), polar(v1, 130.0));
            let (c, d) = (polar(v1, 116.0), polar(v0, 116.0));
            o.triangle(a.0, a.1, b.0, b.1, c.0, c.1, zone);
            o.triangle(a.0, a.1, c.0, c.1, d.0, d.1, zone);
        }
        for i in 0..90 {
            let (a, b) = (polar(i as f32 / 10.0, 130.0), polar((i + 1) as f32 / 10.0, 130.0));
            o.line(a.0, a.1, b.0, b.1, faint, 1.5 * k);
        }
        for i in 0..=36 {
            let v = i as f32 / 4.0;
            let (len, th) = if i % 4 == 0 { (14.0, 3.0) } else { (8.0, 1.5) };
            let (a, b) = (polar(v, 130.0), polar(v, 130.0 - len));
            o.line(a.0, a.1, b.0, b.1, faint, th * k);
        }
        for n in 0..=9 {
            let g = &GLYPHS[G_DIAL + n];
            let (x, y) = polar(n as f32, 100.0);
            glyph(o, G_DIAL + n, x - g.w * k / 2.0, y - g.h * k / 2.0, g.w * k, g.h * k, faint);
        }
        // needle with a short motion trail
        for (v, alpha) in [(rpm - (rpm - previous) * 3.0, 0.2), (rpm - (rpm - previous) * 1.5, 0.4), (rpm, 1.0)] {
            let v = v.clamp(0.0, 9.0);
            let (a, b) = (polar(v, 40.0), polar(v, 132.0));
            o.line(a.0, a.1, b.0, b.1, [1.0, 1.0, 1.0, alpha], 3.0 * k);
        }

        // gear in its ring
        let (ring, text) = if car.reverse || car.speed_ms < 0.5 {
            (white, if car.reverse { G_R } else { G_N })
        } else {
            (if rpm > REDLINE { red } else { green }, G_GEAR + gear)
        };
        o.circle(cx, cy, 40.0 * k, [1.0, 1.0, 1.0, 0.15], 2.0 * k);
        o.circle(cx, cy, 31.0 * k, ring, 3.0 * k);
        let g = &GLYPHS[text];
        glyph(o, text, cx - g.w * k / 2.0, cy - g.h * k / 2.0, g.w * k, g.h * k, ring);

        // big speed: three digits, leading zeros greyed
        let digits = [value / 100 % 10, value / 10 % 10, value % 10];
        for (i, right) in [200.0, 140.0, 80.0].into_iter().enumerate() {
            let lit = value >= [100, 10, 1][i];
            let n = G_SPEED + digits[i] as usize;
            let g = &GLYPHS[n];
            let (x, y) = at(right + g.w, 82.0 + g.h);
            let (w, h) = (g.w * k, g.h * k);
            if lit {
                glyph(o, n, x + 2.0 * k, y + 2.0 * k, w, h, [green[0], green[1], green[2], 0.35]);
            }
            glyph(o, n, x, y, w, h, if lit { white } else { dim });
        }

        // labels and lamps
        let label = |i: usize, right: f32, bottom: f32, tint: [f32; 4]| {
            let g = &GLYPHS[i];
            let (x, y) = at(right + g.w, bottom + g.h);
            glyph(o, i, x + k, y + k, g.w * k, g.h * k, shadow);
            glyph(o, i, x, y, g.w * k, g.h * k, tint);
        };
        label(if kmh { G_KMH } else { G_MPH }, 73.0, 203.0, faint);
        label(G_ABS, 366.0, 229.0, if car.braking { [241.0 / 255.0, 26.0 / 255.0, 26.0 / 255.0, 1.0] } else { dim });
        label(G_HBK, 364.0, 204.0, if car.handbrake { green } else { dim });
    }
}

impl NativeMod for Speedo {
    const HAS_OVERLAY: bool = true;

    fn init(host: Host) -> Result<Self, String> {
        host.log(LogLevel::Info, "SpeedoMeter_Cyberpok loaded");
        Ok(Self {
            host,
            on: AtomicBool::new(true),
            kmh: AtomicBool::new(false),
            by_name: [AtomicU32::new(0), AtomicU32::new(0)],
            hashes: Mutex::new([0; 2]),
            extra: Mutex::new([0; 1]),
            shown: Mutex::new(Shown::default()),
            last_reason: AtomicU32::new(u32::MAX),
            demo: Mutex::new(None),
        })
    }

    fn register(&self, host: Host) -> Result<(), String> {
        let user = std::ptr::from_ref(self) as usize;
        let cfg = host.config();
        if let Some(id) = cfg.register_bool("show", "Show speedometer", "The HUD while you drive.", true, Some(on_show), user) {
            self.on.store(cfg.get_bool(id), Ordering::Relaxed);
        }
        if let Some(id) = cfg.register_choice("units", "Units", "Miles or kilometres per hour.", &["mph", "km/h"], 0, Some(on_units), user) {
            self.kmh.store(cfg.get_choice(id) == 1, Ordering::Relaxed);
        }
        if host
            .actions()
            .action("toggle-speedometer", "Toggle speedometer")
            .description("Shows or hides the speedometer.")
            .default_key(KeyChord::new(inp::VK_F6, 0))
            .on_trigger(on_toggle, user)
            .is_none()
        {
            host.log(LogLevel::Warn, "couldn't register the Toggle speedometer hotkey");
        }
        let natives = host.natives();
        let mut h = self.hashes.lock().unwrap();
        for (i, name) in BY_NAME.iter().enumerate() {
            match natives.resolve(name) {
                Some(x) if natives.exists(x) => {
                    h[i] = x;
                    self.by_name[i].store(1, Ordering::Relaxed);
                }
                _ => host.log(LogLevel::Info, &format!("{name} unknown; not used")),
            }
        }
        let mut e = self.extra.lock().unwrap();
        for (i, name) in EXTRA.iter().enumerate() {
            match natives.resolve(name) {
                Some(x) if natives.exists(x) => e[i] = x,
                _ => host.log(LogLevel::Info, &format!("{name} unknown; not used")),
            }
        }
        Ok(())
    }

    fn tick(&self, frame: u32, _dt: f64, player_ready: bool) {
        if frame % 30 == 0 {
            let f = PathBuf::from(self.host.data_dir()).join("demo");
            let v = std::fs::read_to_string(&f).ok().and_then(|t| t.trim().parse::<f32>().ok());
            *self.demo.lock().unwrap() = v;
        }
        let demo = *self.demo.lock().unwrap();
        let res = match (player_ready, demo) {
            (false, _) => Err(9),
            (true, Some(mph)) if self.on.load(Ordering::Relaxed) && !self.paused() => {
                Ok(Car { speed_ms: mph / MPH_PER_MS, ..Car::default() })
            }
            (true, _) => self.sample(),
        };
        let reason = match res { Ok(_) => 0, Err(r) => r };
        if self.last_reason.swap(reason, Ordering::Relaxed) != reason {
            let why = ["shown", "turned off", "pause menu", "no player", "on foot", "no vehicle", "first-person car view", "screen faded", "cutscene/switch", "not in the world"];
            self.host.log(LogLevel::Info, &format!("speedometer: {}", why.get(reason as usize).unwrap_or(&"?")));
        }
        let mut st = self.shown.lock().unwrap();
        st.at = Some(Instant::now());
        match res {
            Ok(car) => {
                st.visible = true;
                let v = car.speed_ms;
                while st.gear < 5 && v > GEAR_TOP[st.gear] {
                    st.gear += 1;
                }
                // 2 m/s of hysteresis so the gear doesn't flicker at a shift point
                while st.gear > 0 && v < GEAR_TOP[st.gear - 1] - 2.0 {
                    st.gear -= 1;
                }
                st.car = car;
            }
            Err(_) => st.visible = false,
        }
    }

    fn overlay(&self, surface: &Overlay) {
        self.draw(surface);
    }
}

fn with(user: usize, f: impl FnOnce(&Speedo)) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if user != 0 {
            // SAFETY: `user` is the live mod registered in `register`.
            f(unsafe { &*(user as *const Speedo) })
        }
    }));
}
unsafe extern "C" fn on_show(user: usize, _id: ConfigId, value: bool) {
    with(user, |m| m.on.store(value, Ordering::Relaxed));
}
unsafe extern "C" fn on_units(user: usize, _id: ConfigId, index: u32) {
    with(user, |m| m.kmh.store(index == 1, Ordering::Relaxed));
}
unsafe extern "C" fn on_toggle(user: usize, _id: ActionId) {
    with(user, |m| {
        let now = !m.on.fetch_xor(true, Ordering::Relaxed);
        m.host.log(LogLevel::Info, if now { "speedometer on (hotkey)" } else { "speedometer off (hotkey)" });
    });
}

declare_mod!(Speedo);
