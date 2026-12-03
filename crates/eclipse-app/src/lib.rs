//! The program side of the shell's window protocol on Metallium-OS system calls ([`OsTransport`]); the compositor's side is in `eclipse-shell`.
//!
//! This is the one crate here with `unsafe`: memory the kernel mapped at an address is turned into a slice. That memory is shared with the compositor, which may
//! write to it at any time; everything here reads and writes whole words only.
#![no_std]
extern crate alloc;

use alloc::vec::Vec;
use metallium_driver_rt::{call, svc, CAP_REVOKE, MEM_MAP};

const WAIT_WORD: u64 = 32;
const SHM_INFO: u64 = 38;

/// The display endpoint's slot in a program with `permission = display` (metallium-os `docs/PROGRAMS.md`).
pub const DISPLAY_SLOT: u64 = 2;

struct Mapping {
    slot: u64,
    addr: usize,
    words: usize,
}

/// A memory object the kernel mapped at `addr`, `words` 32-bit words long, as a slice.
///
/// # Safety
/// `addr` must be the address `MEM_MAP` returned for a writable mapping of at least `words` words that stays mapped for `'a`, and no other Rust reference to that
/// memory may be live during `'a`.
unsafe fn words<'a>(addr: usize, words: usize) -> &'a mut [u32] {
    // SAFETY: the caller's contract: a live, writable, word-aligned (page-aligned) mapping of that length, not otherwise borrowed.
    unsafe { core::slice::from_raw_parts_mut(addr as *mut u32, words) }
}

/// A program's side: `IPC_CALL` on the display endpoint, and the session page and pools mapped where the kernel chooses.
pub struct OsTransport {
    pub display: u64,
    maps: Vec<Mapping>,
}

impl OsTransport {
    pub fn new(display_slot: u64) -> OsTransport {
        OsTransport { display: display_slot, maps: Vec::new() }
    }
}

impl Default for OsTransport {
    fn default() -> Self {
        OsTransport::new(DISPLAY_SLOT)
    }
}

impl eclipse_client::Transport for OsTransport {
    fn call(&mut self, w: [u64; 3]) -> [u64; 3] {
        let (st, r) = call(self.display, w);
        if st < 0 {
            [st as u64, 0, 0]
        } else {
            r
        }
    }

    fn shm(&mut self, slot: u32) -> Option<&mut [u32]> {
        if !self.maps.iter().any(|m| m.slot == slot as u64) {
            let pages = svc(SHM_INFO, slot as u64, 0, 0, 0, 0)[0] as i64;
            if pages <= 0 {
                return None;
            }
            let addr = svc(MEM_MAP, slot as u64, 0, 1, 0, 0)[0] as i64;
            if addr <= 0 {
                return None;
            }
            self.maps.push(Mapping { slot: slot as u64, addr: addr as usize, words: (pages as u64 & 0xFFFF_FFFF) as usize * 1024 });
        }
        let m = self.maps.iter().find(|m| m.slot == slot as u64)?;
        // SAFETY: the kernel mapped `words` words at `addr` for the capability in this slot, writable; the entry is dropped (`unmap`, `forget`, both `&mut self`)
        // before the slot is given back or found to hold another object, so the slice, which borrows `self`, cannot outlive the mapping. The compositor writes to
        // the same memory concurrently, word by word.
        Some(unsafe { words(m.addr, m.words) })
    }

    fn unmap(&mut self, slot: u32) {
        self.forget(slot);
        // our copy goes, and its mapping (the compositor's object is not affected)
        svc(CAP_REVOKE, slot as u64, 1, 0, 0, 0);
    }

    fn forget(&mut self, slot: u32) {
        self.maps.retain(|m| m.slot != slot as u64);
    }

    fn wait(&mut self, slot: u32, word: usize, value: u32, timeout_ms: u64) {
        let Some(addr) = self.maps.iter().find(|m| m.slot == slot as u64).map(|m| m.addr + word * 4) else { return };
        // WAIT_WORD takes ticks (100 a second); 0 = no limit
        let ticks = if timeout_ms == 0 { 0 } else { timeout_ms.div_ceil(10) };
        svc(WAIT_WORD, addr as u64, value as u64, ticks, 0, 0);
    }
}
