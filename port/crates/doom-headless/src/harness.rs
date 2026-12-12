//! doom-headless's [`Platform`]: a transcription of ref/harness/harness.c's
//! platform side, so the port's trace can be compared line by line with the
//! C reference's.
//!
//! The C harness keeps `frame`, `clock_ms`, `draw_index`, the key queue, the
//! 16 sound channels and the trace file as file-scope statics; here they are
//! fields of [`Harness`].

use doom::engine::Engine;
use doom::Platform;
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};

pub const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0100_0000_01b3;

/// `fnv_bytes`.
pub fn fnv_bytes(mut h: u64, data: &[u8]) -> u64 {
    for &b in data {
        h ^= b as u64;
        h = h.wrapping_mul(FNV_PRIME);
    }
    h
}

/// `fnv_i32`: a 32-bit value as four little-endian bytes.
pub fn fnv_i32(mut h: u64, v: i32) -> u64 {
    let u = v as u32;
    for i in 0..4 {
        h ^= ((u >> (8 * i)) & 0xff) as u64;
        h = h.wrapping_mul(FNV_PRIME);
    }
    h
}

/// One entry of the case file's key list.
pub struct KeyEvent {
    pub frame: i64,
    pub pressed: bool,
    pub key: u8,
}

/// `action_t`.
pub struct Action {
    pub frame: i64,
    /// 1 = save, 2 = load, 3 = exit level.
    pub kind: i32,
    pub slot: i32,
    pub desc: String,
}

pub struct Harness {
    pub frame: i64,
    pub clock_ms: u32,
    pub draw_index: i32,
    pub keys: Vec<KeyEvent>,
    keypos: usize,
    pub channel_end: [u32; 16],
    sfx_prefix: bool,
    music_playing: bool,
    pub dump_dir: Option<PathBuf>,
    trace: Vec<u8>,
}

impl Harness {
    pub fn new(dump_dir: Option<PathBuf>) -> Harness {
        Harness {
            frame: 0,
            clock_ms: 1,
            draw_index: 0,
            keys: Vec::new(),
            keypos: 0,
            channel_end: [0; 16],
            sfx_prefix: false,
            music_playing: false,
            dump_dir,
            trace: Vec::new(),
        }
    }

    pub fn line(&mut self, s: &str) {
        self.trace.extend_from_slice(s.as_bytes());
    }

    pub fn write_trace(&self, path: &str) -> std::io::Result<()> {
        let mut f = File::create(path)?;
        f.write_all(&self.trace)?;
        f.flush()
    }

    /// `finish`: the trailing `E` line and the workdir listing.
    pub fn finish(&mut self, workdir: &str) {
        let _ = write!(self.trace, "E {}\n", self.frame);
        list_files(workdir, "", &mut self.trace);
    }
}

impl Platform for Harness {
    fn draw_frame(&mut self, pixels: &[u32]) {
        let mut h = FNV_OFFSET;
        for &p in pixels {
            h = fnv_i32(h, p as i32);
        }
        let _ = write!(self.trace, "V {} {} {h:016x}\n", self.frame, self.draw_index);
        if let Some(dir) = self.dump_dir.clone() {
            let path = dir.join(format!("{:06}-{}.ppm", self.frame, self.draw_index));
            if let Ok(mut f) = File::create(&path) {
                let _ = write!(f, "P6\n{} {}\n255\n", doom::RESX, doom::RESY);
                for &p in pixels {
                    let rgb = [
                        ((p >> 16) & 0xff) as u8,
                        ((p >> 8) & 0xff) as u8,
                        (p & 0xff) as u8,
                    ];
                    let _ = f.write_all(&rgb);
                }
            }
        }
        self.draw_index += 1;
    }

    fn sleep_ms(&mut self, ms: u32) {
        self.clock_ms = self.clock_ms.wrapping_add(ms);
    }

    fn ticks_ms(&mut self) -> u32 {
        self.clock_ms
    }

    fn get_key(&mut self) -> Option<(bool, u8)> {
        while self.keypos < self.keys.len() {
            let k = &self.keys[self.keypos];
            if k.frame > self.frame {
                return None;
            }
            self.keypos += 1;
            return Some((k.pressed, k.key));
        }
        None
    }

    fn set_window_title(&mut self, title: &str) {
        let _ = write!(self.trace, "T {} {}\n", self.frame, title);
    }

    fn snd_init(&mut self, sfx_prefix: bool) -> bool {
        self.sfx_prefix = sfx_prefix;
        self.channel_end = [0; 16];
        true
    }

    fn snd_shutdown(&mut self) {}

    fn snd_update(&mut self) {}

    fn snd_update_sound_params(&mut self, channel: i32, vol: i32, sep: i32) {
        let _ = write!(
            self.trace,
            "A {} param {} {} {}\n",
            self.frame, channel, vol, sep
        );
    }

    fn snd_start_sound(&mut self, name: &[u8], channel: i32, vol: i32, sep: i32, duration_ms: u32) -> i32 {
        let name = String::from_utf8_lossy(
            &name[..name.iter().position(|&c| c == 0).unwrap_or(name.len())],
        );
        let _ = write!(
            self.trace,
            "A {} start {} {} {} {}\n",
            self.frame, name, channel, vol, sep
        );
        if (0..16).contains(&channel) {
            self.channel_end[channel as usize] =
                self.clock_ms.wrapping_add(duration_ms);
        }
        channel
    }

    fn snd_stop_sound(&mut self, channel: i32) {
        let _ = write!(self.trace, "A {} stop {}\n", self.frame, channel);
        if (0..16).contains(&channel) {
            self.channel_end[channel as usize] = 0;
        }
    }

    fn snd_sound_is_playing(&mut self, channel: i32) -> bool {
        match usize::try_from(channel) {
            Ok(c) if c < 16 => self.clock_ms < self.channel_end[c],
            _ => false,
        }
    }

    fn snd_cache_sounds(&mut self) {}

    fn mus_init(&mut self) -> bool {
        self.music_playing = false;
        true
    }

    fn mus_shutdown(&mut self) {}

    fn mus_set_music_volume(&mut self, volume: i32) {
        let _ = write!(self.trace, "A {} mvol {}\n", self.frame, volume);
    }

    fn mus_pause(&mut self) {
        let _ = write!(self.trace, "A {} mpause\n", self.frame);
    }

    fn mus_resume(&mut self) {
        let _ = write!(self.trace, "A {} mresume\n", self.frame);
    }

    fn mus_register_song(&mut self, data: &[u8]) -> i32 {
        let h = fnv_bytes(FNV_OFFSET, data);
        let _ = write!(self.trace, "A {} mreg {} {h:016x}\n", self.frame, data.len());
        0
    }

    fn mus_unregister_song(&mut self, _handle: i32) {
        let _ = write!(self.trace, "A {} munreg\n", self.frame);
    }

    fn mus_play_song(&mut self, _handle: i32, _looping: bool) {
        let _ = write!(self.trace, "A {} mplay 0\n", self.frame);
        self.music_playing = true;
    }

    fn mus_stop_song(&mut self) {
        let _ = write!(self.trace, "A {} mstop\n", self.frame);
        self.music_playing = false;
    }

    fn mus_music_is_playing(&mut self) -> bool {
        self.music_playing
    }

    fn mus_poll(&mut self) {}

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

/// `list_files`: every regular file under `dir`, depth first, names sorted
/// byte-wise, as `G <relpath> <size> <fnv>`.
fn list_files(dir: &str, rel: &str, out: &mut Vec<u8>) {
    let base = Path::new(dir).join(rel);
    let entries = match std::fs::read_dir(&base) {
        Ok(e) => e,
        Err(_) => return,
    };
    let mut names: Vec<String> = entries
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| n != "." && n != "..")
        .collect();
    names.sort();
    for name in names {
        let sub = if rel.is_empty() {
            name.clone()
        } else {
            format!("{rel}/{name}")
        };
        let full = base.join(&name);
        let meta = match std::fs::metadata(&full) {
            Ok(m) => m,
            Err(_) => continue,
        };
        if meta.is_dir() {
            list_files(dir, &sub, out);
        } else if meta.is_file() {
            match std::fs::read(&full) {
                Ok(data) => {
                    let h = fnv_bytes(FNV_OFFSET, &data);
                    let _ = write!(out, "G {} {} {h:016x}\n", sub, data.len());
                }
                Err(_) => {}
            }
        }
    }
}

/// Starts the engine and drives it the way `run_mode` does.
pub fn run_mode(case: &str, out: &str, workdir: &str) -> std::process::ExitCode {
    use std::process::ExitCode;

    let text = match std::fs::read_to_string(case) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("doom-headless: cannot open case {case}: {e}");
            return ExitCode::from(1);
        }
    };

    let mut iwad: Option<String> = None;
    let mut frames: i64 = 0;
    let mut args: Vec<String> = Vec::new();
    let mut keys: Vec<KeyEvent> = Vec::new();
    let mut actions: Vec<Action> = Vec::new();

    let need = |what: String| -> std::process::ExitCode {
        eprintln!("doom-headless: {what}");
        ExitCode::from(2)
    };

    for raw in text.split('\n') {
        let line = raw.trim_end_matches(|c| c == '\n' || c == '\r');
        let sp = spans(line);
        let Some(&(t0, _)) = sp.first() else { continue };
        let tok = &line[t0..sp[0].1];
        if tok.starts_with('#') || tok == "mode" {
            continue;
        }
        match tok {
            "iwad" => {
                let Some(&(a, b)) = sp.get(1) else { return need("iwad needs a name".to_string()) };
                let name = &line[a..b];
                iwad = crate::iwad_path(name);
                if iwad.is_none() {
                    return need("bad iwad name".to_string());
                }
            }
            "arg" => {
                let Some(&(a, _)) = sp.get(1) else { return need("arg needs a value".to_string()) };
                args.push(line[a..].to_string());
            }
            "frames" => {
                if let Some(&(a, b)) = sp.get(1) {
                    frames = crate::strtoll(&line[a..b]);
                }
            }
            "key" => {
                let (Some(&(fa, fb)), Some(&(da, db)), Some(&(ca, cb))) =
                    (sp.get(1), sp.get(2), sp.get(3))
                else {
                    return need("bad key line".to_string());
                };
                let f = crate::strtoll(&line[fa..fb]);
                let pressed = &line[da..db] == "down";
                let code = crate::strtoll(&line[ca..cb]);
                if !keys.is_empty() && f < keys.last().unwrap().frame {
                    return need("key lines must be in frame order".to_string());
                }
                keys.push(KeyEvent { frame: f, pressed, key: code as u8 });
            }
            "save" | "load" | "exitlevel" => {
                let Some(&(fa, fb)) = sp.get(1) else { return need("action needs a frame".to_string()) };
                let frame = crate::strtoll(&line[fa..fb]);
                let mut a = Action { frame, kind: 1, slot: 0, desc: String::new() };
                if tok == "exitlevel" {
                    a.kind = 3;
                } else {
                    let Some(&(sa, sb)) = sp.get(2) else { return need("save/load needs a slot".to_string()) };
                    let slot = crate::atoi(&line.as_bytes()[sa..sb]);
                    if !(0..=5).contains(&slot) {
                        return need("slot must be 0..5".to_string());
                    }
                    a.slot = slot;
                    if tok == "save" {
                        a.kind = 1;
                        if let Some(&(da, _)) = sp.get(3) {
                            a.desc = line[da..].to_string();
                        }
                    } else {
                        a.kind = 2;
                    }
                }
                actions.push(a);
            }
            _ => return need(format!("unknown case line {tok}")),
        }
    }

    let iwad = match iwad {
        Some(w) => w,
        None => return need("case has no iwad line".to_string()),
    };

    let dump_dir = std::env::var("DOOMREF_DUMP_DIR")
        .ok()
        .filter(|d| !d.is_empty())
        .map(PathBuf::from);
    let real = std::fs::canonicalize(workdir).unwrap_or_else(|_| PathBuf::from(workdir));
    if std::env::set_current_dir(&real).is_err() {
        return need("bad workdir".to_string());
    }

    let mut argv: Vec<String> = vec!["doom".into(), "-iwad".into(), iwad];
    argv.extend(args);

    let mut harness = Harness::new(dump_dir);
    harness.keys = keys;
    let mut eng = Engine::new(Box::new(harness));

    // frame = 0; draw_index = 0; run_actions(); doomgeneric_Create(argc, argv);
    run_actions(&mut eng, &actions, 0);
    doom::d_main::doomgeneric_create(&mut eng, &argv);
    let sh = crate::state::state_hash(&eng);
    take_harness(&mut eng).line(&format!("S 0 {sh:016x}\n"));

    for f in 1..=frames {
        // `for (frame = 1; frame <= case_frames; frame++) { draw_index = 0;
        // run_actions(); doomgeneric_Tick(); ... }` (harness.c).
        {
            let h = take_harness(&mut eng);
            h.frame = f;
            h.draw_index = 0;
        }
        run_actions(&mut eng, &actions, f);
        doom::d_main::doomgeneric_tick(&mut eng);
        let sh = crate::state::state_hash(&eng);
        take_harness(&mut eng).line(&format!("S {f} {sh:016x}\n"));
    }

    let h = take_harness(&mut eng);
    h.finish(workdir);
    if let Err(e) = h.write_trace(out) {
        eprintln!("doom-headless: cannot write {out}: {e}");
        return ExitCode::from(1);
    }
    ExitCode::SUCCESS
}

/// `run_actions`: the actions whose frame is `frame`.
fn run_actions(eng: &mut Engine, actions: &[Action], frame: i64) {
    for a in actions.iter().filter(|a| a.frame == frame) {
        match a.kind {
            1 => doom::g_game::g_save_game(eng, a.slot, &a.desc),
            2 => doom::g_game::g_load_game(eng, a.slot),
            3 => doom::g_game::g_exit_level(eng),
            _ => {}
        }
    }
}

/// Takes the harness back out of the engine so the trace can be finished.
pub fn take_harness(eng: &mut Engine) -> &mut Harness {
    eng.platform
        .as_any_mut()
        .downcast_mut::<Harness>()
        .expect("engine platform is not a Harness")
}

/// Byte spans of the whitespace-separated tokens of a line.
fn spans(line: &str) -> Vec<(usize, usize)> {
    let b = line.as_bytes();
    let mut v = Vec::new();
    let mut i = 0;
    while i < b.len() {
        while i < b.len() && b[i] == b' ' {
            i += 1;
        }
        if i >= b.len() {
            break;
        }
        let s = i;
        while i < b.len() && b[i] != b' ' {
            i += 1;
        }
        v.push((s, i));
    }
    v
}
