//! EclipseWM's window protocol (`PLAN.md` §7).
//!
//! **Requests** are `IPC_CALL`s on the display endpoint, three words each: `w0 = op | window << 8 | arg << 24`, `w1`, `w2`. The
//! reply's first word is a status (0 or a negative error), the other two are results. The program manager's `MGR_SET_ROLE` (op 97,
//! sent by metallium-os's `progmgr`) uses the same packing.
//!
//! **Events** go the other way through the client's *session page*, shared memory the compositor makes for each program: a ring
//! of fixed-size events the compositor writes and the client reads, then a `WAKE_WORD` on [`session::W_SEQ`]. There is no
//! endpoint per client, so a client that stops reading cannot block the compositor.
//!
//! **Buffers**: each window has two buffers of `w * h` pixels (`0x00RRGGBB`), side by side, the compositor's to make and pay for.
//! The client draws into the one that is not on screen and commits it. Buffers are cut out of a few large shared objects per
//! program, *pools*, not one object per window: on Metallium-OS a task has only 32 capability slots (and 64 mappings), so an object
//! per window would limit the whole desktop to a dozen windows. A program holds the session page plus one slot per pool.
#![no_std]
#![forbid(unsafe_code)]

pub mod keymap;

pub const VERSION: u32 = 1;

/// Request ops.
pub mod op {
    /// `arg` = protocol version → `[0, session page slot, 0]`.
    pub const HELLO: u8 = 1;
    /// Leave: every window goes.
    pub const BYE: u8 = 2;
    /// `window` = the client's number for it (0..MAX_WINDOWS), `w1` = size word (the size it would like), `w2` = parent window
    /// number + 1 (0: none) → `[0, 0, 0]`; a CONFIGURE event follows.
    pub const CREATE: u8 = 3;
    pub const DESTROY: u8 = 4;
    /// The title is in the session page's scratch area, `arg` bytes of UTF-8.
    pub const SET_TITLE: u8 = 5;
    /// `w1` = minimum size word, `w2` = maximum size word (0: none).
    pub const SET_LIMITS: u8 = 6;
    /// `arg` = the configure serial → `[0, pool slot | pool id << 32, offset in pages | generation << 32]`: the window's two buffers
    /// start `offset` pages into the pool in that slot. The pool id is never reused while the compositor runs: a slot number
    /// that comes back with a different id holds a new pool (the old one was destroyed), so a cached mapping of it is stale.
    pub const ACK_CONFIGURE: u8 = 7;
    /// `arg` = buffer index (0 or 1) | [`COMMIT_FRAME`]; `w1` = damage rect word (0: all of it); `w2` = the generation drawn for.
    pub const COMMIT: u8 = 8;
    /// `arg` = a [`cursor`] shape for when the pointer is over this window.
    pub const SET_CURSOR: u8 = 9;
    /// `arg` = a [`want`]: what the window would like (the window manager decides).
    pub const WANT: u8 = 10;
    /// Change a system setting (see [`setting`](super::setting)): `arg` = the key; `w1` = the value (the accent's index, or the name's first 8 bytes, little-endian), `w2` = the name's last 4 bytes.
    /// Every client is told (a SETTING event). Any client may ask; a window manager with program identities could limit it to the Settings program.
    pub const SET_SETTING: u8 = 11;
    /// A window drawn by a command list instead of a buffer (`metallium-draw`'s wire form; see [`MAX_LIST_BYTES`]). Start a list upload: `arg` = the message's total
    /// bytes. A window needs no buffers for it (no ACK_CONFIGURE): the size to draw for is the configure's, in the session page's table.
    pub const LIST_BEGIN: u8 = 12;
    /// The next `arg` bytes of the message are in the session page's scratch area.
    pub const LIST_CHUNK: u8 = 13;
    /// The upload is complete: decode it and show it in place of whatever the window showed (buffer or list). `arg` = [`COMMIT_FRAME`] or 0. A message the compositor
    /// refuses gives E_INVAL and the window keeps what it showed. A COMMIT of a buffer later takes the window back to buffers.
    pub const LIST_COMMIT: u8 = 14;
    /// Switch the machine off (`arg` = [`power::OFF`]), restart it ([`power::RESTART`]) or restart it into the boot loader ([`power::BOOTLOADER`]). Only the settings program may ask
    /// (as `SET_SETTING`); it does not come back when it works. E_PERM: not the settings program, or the compositor does not hold the power right.
    pub const POWER: u8 = 15;
    /// Change the passphrase of the user this screen belongs to: `arg` = the current passphrase's length | the new one's length << 8 (each 1 to [`PASSPHRASE_MAX`](super::PASSPHRASE_MAX)
    /// bytes), the two passphrases one after the other at the start of the session page's scratch area (the caller clears it afterwards). Only the settings program may ask; the
    /// compositor passes it to the session service, which checks the current passphrase. E_AUTH: that one is wrong; E_PERM: not the settings program, or no session service.
    pub const PASSPHRASE: u8 = 16;
    /// Set the machine's date and time: the second word is milliseconds since 1970 (UTC). Only the settings program of an administrator's session may ask; E_PERM otherwise, or where the compositor holds no right
    /// to set the clock; E_INVAL for a time before 2024 or after 2100.
    pub const SET_TIME: u8 = 17;

    // 32..=47: any program. 48..=63: the desktop role only. (PLAN.md §7)
    /// Read-only state for tools: `arg` = what (see `eclipse-core`).
    pub const GL_QUERY: u8 = 32;
    /// Ask the desktop role (`eclipsed`) to read the config again.
    pub const GL_RELOAD: u8 = 33;
    /// Desktop role: start a config upload (`arg` = total bytes).
    pub const GL_CONFIG_BEGIN: u8 = 48;
    /// Desktop role: the next `arg` bytes of the config are in the scratch area.
    pub const GL_CONFIG_CHUNK: u8 = 49;
    /// Desktop role: the upload is complete → `[0, 0, 0]`, or `[E_CONFIG, line, col]` (the message is in the scratch area).
    pub const GL_CONFIG_END: u8 = 50;
    /// Desktop role: send program `w1` (a task of it) a NEW_WINDOW event.
    pub const GL_NEW_WINDOW: u8 = 51;
    /// Desktop role: program `w1` (a task of it) has this id (`arg` bytes in the scratch area), for `program:` window rules.
    pub const GL_PROGRAM_NAME: u8 = 52;

    /// 96..=99 belong to the program manager (metallium-os `progmgr`).
    pub const MGR_FIRST: u8 = 96;
    pub const MGR_LAST: u8 = 99;
    /// From the manager only: `arg` = role, `w1` = the task that has it.
    pub const MGR_SET_ROLE: u8 = 97;
}

/// `COMMIT` flag: send FRAME_DONE when this frame has been shown.
pub const COMMIT_FRAME: u32 = 1 << 8;

/// Roles the manager can give (`MGR_SET_ROLE`).
pub mod role {
    pub const NONE: u32 = 0;
    pub const DESKTOP: u32 = 1;
}

/// What a window would like (`WANT`).
pub mod want {
    pub const FULLSCREEN: u32 = 1;
    pub const NOT_FULLSCREEN: u32 = 2;
    pub const FLOAT: u32 = 3;
    pub const TILE: u32 = 4;
    /// A text area was tapped: show the on-screen keyboard (it sends KEY events to the window).
    pub const TEXT_INPUT: u32 = 5;
    /// Nothing wants text any more: hide the on-screen keyboard.
    pub const NO_TEXT_INPUT: u32 = 6;
}

/// System settings every client is told about (SETTING events, sent when a client says HELLO and whenever one changes).
pub mod setting {
    /// The accent colour: an index into the theme's palette (0..ACCENTS).
    pub const ACCENT: u32 = 1;
    /// The device name: up to [`NAME_MAX`] bytes of UTF-8.
    pub const NAME: u32 = 2;
    /// The colour scheme: [`DARK`] or [`LIGHT`].
    pub const THEME: u32 = 3;
    /// How much larger than usual text is drawn: 0 normal, 1 large, 2 larger.
    pub const TEXT_SIZE: u32 = 4;
    /// 1: no page transitions or other motion that is only decoration.
    pub const REDUCE_MOTION: u32 = 5;
    /// Seconds without input before the screen goes dark (0: never).
    pub const SCREEN_TIMEOUT: u32 = 6;
    /// 1: the clock shows 24 hours (14:05), 0: 12 hours (2:05 PM).
    pub const CLOCK_24H: u32 = 7;
    /// The time zone: minutes east of UTC plus [`ZONE_BIAS`] (so the value is never negative). See [`zone_minutes`].
    pub const TIME_ZONE: u32 = 8;
    /// 1: no grey text: everything is drawn in the foreground colour.
    pub const HIGH_CONTRAST: u32 = 9;

    pub const ACCENTS: u32 = 8;
    pub const DARK: u32 = 0;
    pub const LIGHT: u32 = 1;
    pub const TEXT_SIZES: u32 = 3;
    pub const TIMEOUT_MAX: u32 = 3600;
    /// UTC-12:00 is value 0, UTC+14:00 is the largest.
    pub const ZONE_BIAS: u32 = 12 * 60;
    pub const ZONE_MAX: u32 = ZONE_BIAS + 14 * 60;

    /// Every key, in the order a client is told them when it arrives.
    pub const KEYS: [u32; 9] = [ACCENT, NAME, THEME, TEXT_SIZE, REDUCE_MOTION, SCREEN_TIMEOUT, CLOCK_24H, TIME_ZONE, HIGH_CONTRAST];
    /// Keys are numbered below this (a table indexed by key fits).
    pub const KEY_LIMIT: usize = 10;

    /// The largest value a numeric setting takes, or `None` for a key that is not one (the name, or an unknown key).
    pub fn max(key: u32) -> Option<u32> {
        match key {
            ACCENT => Some(ACCENTS - 1),
            THEME => Some(LIGHT),
            TEXT_SIZE => Some(TEXT_SIZES - 1),
            REDUCE_MOTION | CLOCK_24H | HIGH_CONTRAST => Some(1),
            SCREEN_TIMEOUT => Some(TIMEOUT_MAX),
            TIME_ZONE => Some(ZONE_MAX),
            _ => None,
        }
    }

    /// What a numeric setting is until somebody sets it.
    pub fn default(key: u32) -> u32 {
        match key {
            CLOCK_24H => 1,
            TEXT_SIZE => 1, // Large: the normal faces are small on a phone
            TIME_ZONE => ZONE_BIAS,
            _ => 0,
        }
    }

    /// The settings the login screen draws with, for whoever logged in last: the user's files are sealed until they log in, so the desktop gives these to
    /// the session service (metallium-os `sessiond`, `LOOK`) and the greeter asks for them (`LOOK_OF`). In this order in [`unpack_look`]'s answer.
    pub const LOOK_KEYS: [u32; 4] = [ACCENT, THEME, TEXT_SIZE, HIGH_CONTRAST];

    /// [`LOOK_KEYS`] in one word: accent in bits 0..8, theme 8..12, text size 12..16, high contrast bit 16, and bit 23 set (a word with it clear is "none").
    pub fn pack_look(value: impl Fn(u32) -> u32) -> u32 {
        (value(ACCENT) & 0xFF) | (value(THEME) & 0xF) << 8 | (value(TEXT_SIZE) & 0xF) << 12 | (value(HIGH_CONTRAST) & 1) << 16 | 1 << 23
    }

    /// A word from [`pack_look`] as the values of [`LOOK_KEYS`] (each clamped to its range); none for a word without the marker bit.
    pub fn unpack_look(w: u32) -> Option<[u32; 4]> {
        if w & 1 << 23 == 0 {
            return None;
        }
        let raw = [w & 0xFF, w >> 8 & 0xF, w >> 12 & 0xF, w >> 16 & 1];
        Some(core::array::from_fn(|i| raw[i].min(max(LOOK_KEYS[i]).unwrap_or(u32::MAX))))
    }

    /// A [`TIME_ZONE`] value as minutes east of UTC.
    pub fn zone_minutes(value: u32) -> i32 {
        value.min(ZONE_MAX) as i32 - ZONE_BIAS as i32
    }

    /// Minutes east of UTC as a [`TIME_ZONE`] value (clamped to the range).
    pub fn zone_value(minutes: i32) -> u32 {
        (minutes + ZONE_BIAS as i32).clamp(0, ZONE_MAX as i32) as u32
    }
    pub const NAME_MAX: usize = 12;

    /// A name as the three words of a SETTING event (NUL padded).
    pub fn name_words(name: &str) -> [u32; 3] {
        let mut b = [0u8; NAME_MAX];
        let mut n = name.len().min(NAME_MAX);
        while !name.is_char_boundary(n) {
            n -= 1;
        }
        b[..n].copy_from_slice(&name.as_bytes()[..n]);
        [u32::from_le_bytes([b[0], b[1], b[2], b[3]]), u32::from_le_bytes([b[4], b[5], b[6], b[7]]), u32::from_le_bytes([b[8], b[9], b[10], b[11]])]
    }

    /// The bytes of a name given as three words, and how many of them are the name.
    pub fn name_bytes(w: [u32; 3]) -> ([u8; NAME_MAX], usize) {
        let mut b = [0u8; NAME_MAX];
        for (i, word) in w.iter().enumerate() {
            b[i * 4..i * 4 + 4].copy_from_slice(&word.to_le_bytes());
        }
        let n = b.iter().position(|&c| c == 0).unwrap_or(NAME_MAX);
        (b, n)
    }
}

/// Pointer shapes.
pub mod cursor {
    pub const ARROW: u32 = 0;
    pub const TEXT: u32 = 1;
    pub const HAND: u32 = 2;
    pub const MOVE: u32 = 3;
    pub const NONE: u32 = 4;
}

/// Window state bits (CONFIGURE `c`, and the window table).
pub mod state {
    /// It has the keyboard.
    pub const ACTIVATED: u32 = 1;
    /// It is a tile (its size is the window manager's, not its own).
    pub const TILED: u32 = 2;
    pub const FULLSCREEN: u32 = 4;
    /// Being resized interactively: frames are wanted fast.
    pub const RESIZING: u32 = 8;
}

/// Errors (the reply's status).
pub const E_PERM: i64 = -1;
pub const E_BADWIN: i64 = -2;
pub const E_FULL: i64 = -3;
pub const E_INVAL: i64 = -5;
/// A passphrase was wrong (`op::PASSPHRASE`).
pub const E_AUTH: i64 = -13;
pub const E_NOMEM: i64 = -8;
/// Stale: a commit for a buffer generation that has been replaced.
pub const E_AGAIN: i64 = -10;
/// GL_CONFIG_END: the config has an error.
pub const E_CONFIG: i64 = -20;

/// The longest message a list upload may have (the list's own limits are tighter: 16384 commands and 256 KiB of text and points).
/// What `op::POWER` does.
pub mod power {
    pub const OFF: u32 = 0;
    pub const RESTART: u32 = 1;
    pub const BOOTLOADER: u32 = 2;
}

/// The longest passphrase `op::PASSPHRASE` takes, in bytes.
pub const PASSPHRASE_MAX: usize = 64;

pub const MAX_LIST_BYTES: usize = 512 * 1024;

/// The largest window side.
pub const MAX_SIDE: u32 = 8192;

pub const fn w0(op: u8, window: u8, arg: u32) -> u64 {
    op as u64 | (window as u64) << 8 | (arg as u64) << 24
}
pub const fn split_w0(w0: u64) -> (u8, u8, u32) {
    (w0 as u8, (w0 >> 8) as u8, (w0 >> 24) as u32)
}
pub const fn size_word(w: u32, h: u32) -> u64 {
    (w as u64 & 0xFFFF) | (h as u64 & 0xFFFF) << 16
}
pub const fn split_size(v: u64) -> (u32, u32) {
    ((v & 0xFFFF) as u32, ((v >> 16) & 0xFFFF) as u32)
}
/// `x | y << 16 | w << 32 | h << 48`, 16 bits each (x and y unsigned: rectangles inside a buffer).
pub const fn rect_word(x: u32, y: u32, w: u32, h: u32) -> u64 {
    (x as u64 & 0xFFFF) | (y as u64 & 0xFFFF) << 16 | (w as u64 & 0xFFFF) << 32 | (h as u64 & 0xFFFF) << 48
}
pub const fn split_rect(v: u64) -> (u32, u32, u32, u32) {
    ((v & 0xFFFF) as u32, ((v >> 16) & 0xFFFF) as u32, ((v >> 32) & 0xFFFF) as u32, ((v >> 48) & 0xFFFF) as u32)
}

/// Pages a `w` x `h` window's two buffers take in a pool.
pub const fn buffer_pages(w: u32, h: u32) -> usize {
    (2 * w as usize * h as usize).div_ceil(1024)
}

/// The largest pool (`SHM_CREATE` takes at most 16384 pages: 64 MiB; two 1080 x 2340 phone buffers are 4936 pages, two 1920 x 1080 ones 4050).
pub const MAX_POOL_PAGES: usize = 16384;
/// The most pools a program has at once.
pub const MAX_POOLS: usize = 6;

/// The session page: words of 32 bits.
pub mod session {
    pub const PAGES: usize = 4;
    pub const WORDS: usize = PAGES * 1024;
    pub const MAGIC: u32 = 0x4C47_4C47; // "GLGL"
    pub const W_MAGIC: usize = 0;
    pub const W_VERSION: usize = 1;
    /// Bumped (and woken) whenever events were added: a client waits on it.
    pub const W_SEQ: usize = 2;
    /// Events written so far (the compositor's), and read so far (the client's). Free-running; the slot is `n % RING_EVENTS`.
    pub const W_HEAD: usize = 3;
    pub const W_TAIL: usize = 4;
    /// [`FLAG_OVERFLOW`]: events were dropped because the ring was full (the window table still has every window's configure).
    pub const W_FLAGS: usize = 5;
    pub const FLAG_OVERFLOW: u32 = 1;
    pub const W_SCREEN_W: usize = 6;
    pub const W_SCREEN_H: usize = 7;

    /// The window table: [`WIN_WORDS`] words for each window number.
    pub const W_WINDOWS: usize = 16;
    pub const MAX_WINDOWS: usize = 64;
    pub const WIN_WORDS: usize = 12;
    /// The pool id the window's buffers are in (0: none yet), and where in it (pages).
    pub const WIN_POOL: usize = 0;
    pub const WIN_OFFSET: usize = 1;
    /// Size of each of its two buffers.
    pub const WIN_W: usize = 2;
    pub const WIN_H: usize = 3;
    pub const WIN_GENERATION: usize = 4;
    /// The latest configure: serial, size, state (a client that missed the event finds it here).
    pub const WIN_CONF_SERIAL: usize = 5;
    pub const WIN_CONF_W: usize = 6;
    pub const WIN_CONF_H: usize = 7;
    pub const WIN_CONF_STATE: usize = 8;

    /// Scratch: titles going in, config text going in, error messages coming out.
    pub const W_SCRATCH: usize = 1024;
    pub const SCRATCH_BYTES: usize = 2048;

    /// The event ring.
    pub const W_RING: usize = 1536;
    pub const RING_EVENTS: usize = 256;
    pub const EVENT_WORDS: usize = 8;

    pub const fn win(num: usize, field: usize) -> usize {
        W_WINDOWS + num * WIN_WORDS + field
    }
}

// The session page's parts fit, in order, without overlapping.
const _: () = assert!(session::win(session::MAX_WINDOWS, 0) <= session::W_SCRATCH);
const _: () = assert!(session::W_SCRATCH + session::SCRATCH_BYTES / 4 <= session::W_RING);
const _: () = assert!(session::W_RING + session::RING_EVENTS * session::EVENT_WORDS <= session::WORDS);

/// Event kinds (the first word of an event).
pub mod ev {
    /// `a` = width, `b` = height, `c` = state bits: draw at this size and ACK_CONFIGURE `serial`.
    pub const CONFIGURE: u32 = 1;
    /// The user wants the window closed (`killactive`, Alt+F4).
    pub const CLOSE_REQUEST: u32 = 2;
    /// `a` = 1 focus in, 0 focus out.
    pub const FOCUS: u32 = 3;
    /// `a` = key number, `b` = 0 up / 1 down / 2 repeat, `c` = modifiers (`keymap::mods`), `d` = the character (0: none).
    pub const KEY: u32 = 4;
    /// `a`, `b` = position in the client area.
    pub const POINTER_ENTER: u32 = 5;
    pub const POINTER_LEAVE: u32 = 6;
    pub const POINTER_MOTION: u32 = 7;
    /// `a` = button (1 left, 2 right, 3 middle), `b` = 1 down / 0 up, `c`, `d` = position.
    pub const POINTER_BUTTON: u32 = 8;
    /// `a` = clicks (signed).
    pub const POINTER_WHEEL: u32 = 9;
    /// The frame committed with `COMMIT_FRAME` is on screen: draw the next one.
    pub const FRAME_DONE: u32 = 10;
    /// Open another window (`exec` of a program that already runs).
    pub const NEW_WINDOW: u32 = 11;
    /// For the desktop role: start this program; its id (up to 16 bytes, NUL padded) is in `a`..`d` ([`unpack_id`]).
    pub const EXEC: u32 = 12;
    /// For the desktop role: read the config again.
    pub const RELOAD: u32 = 13;
    /// A system setting: `a` = the key ([`setting`](super::setting)), `b` = the value (a number) or, for the name, `b`, `c`, `d` = its 12 bytes.
    pub const SETTING: u32 = 14;
    /// The shell hid the on-screen keyboard (Back, Home, another page): the page's text field has lost the keyboard, so finish what it was editing.
    pub const TEXT_INPUT_END: u32 = 15;
}

/// One event in the ring.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Event {
    pub kind: u32,
    /// The window's number (the client's).
    pub window: u32,
    pub serial: u32,
    /// Milliseconds (the low 32 bits of the compositor's clock).
    pub time: u32,
    pub a: u32,
    pub b: u32,
    pub c: u32,
    pub d: u32,
}

impl Event {
    pub fn to_words(&self) -> [u32; session::EVENT_WORDS] {
        [self.kind, self.window, self.serial, self.time, self.a, self.b, self.c, self.d]
    }
    pub fn from_words(w: &[u32]) -> Event {
        Event { kind: w[0], window: w[1], serial: w[2], time: w[3], a: w[4], b: w[5], c: w[6], d: w[7] }
    }
}

/// The largest config upload.
pub const MAX_CONFIG_BYTES: usize = 64 * 1024;

/// A program id (up to 16 bytes) as four words, for an event's `a`..`d`.
pub fn pack_id(id: &str) -> [u32; 4] {
    let mut b = [0u8; 16];
    let n = id.len().min(16);
    b[..n].copy_from_slice(&id.as_bytes()[..n]);
    core::array::from_fn(|i| u32::from_le_bytes([b[i * 4], b[i * 4 + 1], b[i * 4 + 2], b[i * 4 + 3]]))
}

/// The id back from [`pack_id`]'s words (into `out`; the bytes up to the first NUL).
pub fn unpack_id(w: [u32; 4], out: &mut [u8; 16]) -> &str {
    for (i, x) in w.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&x.to_le_bytes());
    }
    let n = out.iter().position(|b| *b == 0).unwrap_or(16);
    core::str::from_utf8(&out[..n]).unwrap_or("")
}

/// Write `bytes` into the scratch area of a session page (as many as fit; returns how many).
pub fn scratch_write(page: &mut [u32], bytes: &[u8]) -> usize {
    let n = bytes.len().min(session::SCRATCH_BYTES);
    for (i, chunk) in bytes[..n].chunks(4).enumerate() {
        let mut w = [0u8; 4];
        w[..chunk.len()].copy_from_slice(chunk);
        page[session::W_SCRATCH + i] = u32::from_le_bytes(w);
    }
    n
}

/// Read `n` bytes from the scratch area (at most `SCRATCH_BYTES`) into `out`; returns the slice filled.
pub fn scratch_read<'a>(page: &[u32], n: usize, out: &'a mut [u8; session::SCRATCH_BYTES]) -> &'a [u8] {
    let n = n.min(session::SCRATCH_BYTES);
    for i in 0..n.div_ceil(4) {
        let w = page[session::W_SCRATCH + i].to_le_bytes();
        let end = (i * 4 + 4).min(n);
        out[i * 4..end].copy_from_slice(&w[..end - i * 4]);
    }
    &out[..n]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_table() {
        for k in setting::KEYS {
            assert!((k as usize) < setting::KEY_LIMIT);
            if k != setting::NAME {
                let m = setting::max(k).expect("numeric");
                assert!(setting::default(k) <= m, "key {k}");
            }
        }
        assert_eq!(setting::max(setting::NAME), None);
        assert_eq!(setting::max(99), None);
        assert_eq!(setting::zone_minutes(setting::zone_value(-5 * 60)), -300);
        assert_eq!(setting::zone_minutes(setting::zone_value(330)), 330);
        assert_eq!(setting::zone_value(-24 * 60), 0);
        assert_eq!(setting::zone_minutes(setting::default(setting::TIME_ZONE)), 0);
        // the login screen's look survives the trip through one word, and nothing is not a look
        let v = |k: u32| match k {
            setting::ACCENT => 5,
            setting::THEME => 1,
            setting::TEXT_SIZE => 2,
            setting::HIGH_CONTRAST => 1,
            _ => 0,
        };
        assert_eq!(setting::unpack_look(setting::pack_look(v)), Some([5, 1, 2, 1]));
        assert_eq!(setting::unpack_look(0), None);
        assert_eq!(setting::unpack_look(setting::pack_look(|_| 0) | 0xF << 12).map(|l| l[2]), Some(setting::TEXT_SIZES - 1), "clamped");
    }

    #[test]
    fn packing() {
        assert_eq!(split_w0(w0(op::COMMIT, 7, 1 | COMMIT_FRAME)), (op::COMMIT, 7, 1 | COMMIT_FRAME));
        // the manager's word, as progmgr writes it
        assert_eq!(split_w0(97 | 1 << 24), (op::MGR_SET_ROLE, 0, role::DESKTOP));
        assert_eq!(split_size(size_word(1024, 768)), (1024, 768));
        assert_eq!(split_rect(rect_word(1, 2, 3, 4)), (1, 2, 3, 4));
        assert_eq!(buffer_pages(1024, 768), 1536);
        let e = Event { kind: ev::KEY, window: 3, serial: 9, time: 1, a: 30, b: 1, c: 0, d: 'a' as u32 };
        assert_eq!(Event::from_words(&e.to_words()), e);
    }

    #[test]
    fn scratch_round_trip() {
        let mut page = [0u32; session::WORDS];
        assert_eq!(scratch_write(&mut page, "héllo, title".as_bytes()), 13);
        let mut buf = [0u8; session::SCRATCH_BYTES];
        assert_eq!(scratch_read(&page, 13, &mut buf), "héllo, title".as_bytes());
    }
}
