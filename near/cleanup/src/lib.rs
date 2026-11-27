//! Deployed over `rein-desk.near` at shutdown so the account's locked storage NEAR can be withdrawn while the account
//! itself is kept. Keeping the name matters: the oracles' attester address is derived from it, so a re-registered
//! name would get the same signing address. This contract has no state and never calls the MPC signer.
//!
//! It is `no_std` on the raw host functions so the deployed code stays a few hundred bytes; near-sdk and serde
//! would make it about 84 KB, locking about 0.84 NEAR of the storage it exists to free.
//!
//! `clean` takes borsh `Vec<Vec<u8>>`: a little-endian u32 key count, then each key as a u32 length and its bytes.
#![no_std]

use near_sys as sys;

const INPUT_MAX: usize = 64 * 1024;
const ACCOUNT_MAX: usize = 64;
static mut INPUT: [u8; INPUT_MAX] = [0; INPUT_MAX];

fn fail(message: &str) -> ! {
    unsafe { sys::panic_utf8(message.len() as u64, message.as_ptr() as u64) }
}

/// Copies register `id` into `buf`, returning the filled part.
fn read(id: u64, buf: &mut [u8]) -> &[u8] {
    let len = unsafe { sys::register_len(id) } as usize;
    if len > buf.len() {
        fail("input too large");
    }
    unsafe { sys::read_register(id, buf.as_mut_ptr() as u64) };
    &buf[..len]
}

fn u32_at(input: &[u8], at: usize) -> usize {
    match input.get(at..at + 4) {
        Some(b) => u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize,
        None => fail("bad input"),
    }
}

/// Removes the given storage keys. Only the account itself can call it.
#[no_mangle]
pub extern "C" fn clean() {
    let (mut me, mut caller) = ([0u8; ACCOUNT_MAX], [0u8; ACCOUNT_MAX]);
    unsafe {
        sys::current_account_id(0);
        sys::predecessor_account_id(1);
    }
    if read(0, &mut me) != read(1, &mut caller) {
        fail("only the account itself");
    }
    unsafe { sys::input(2) };
    #[allow(static_mut_refs)]
    let input = read(2, unsafe { &mut INPUT });
    let count = u32_at(input, 0);
    let mut at = 4;
    for _ in 0..count {
        let len = u32_at(input, at);
        let key = input
            .get(at + 4..at + 4 + len)
            .unwrap_or_else(|| fail("bad input"));
        unsafe { sys::storage_remove(len as u64, key.as_ptr() as u64, 3) };
        at += 4 + len;
    }
    if at != input.len() {
        fail("trailing input");
    }
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    fail("panic")
}
