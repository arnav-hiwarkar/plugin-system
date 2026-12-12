mod kernel;
use kernel::*;
use std::cell::RefCell;

#[repr(C)]
struct Arena {
    header: [u32; 8],
    reply: [u32; 8],
    input: [Pixel; SRC],
    output: [Pixel; DST],
}

const _: () = assert!(size_of::<Arena>() == TOTAL as usize);
thread_local! {
    static DATA: RefCell<(u32,Arena)> = const { RefCell::new((0, Arena {
        header: [0;8], reply: [0;8], input: [[0.;4];SRC], output: [[0.;4];DST]
    })) };
}

#[unsafe(no_mangle)]
pub fn reserve(bytes: u32) -> u32 {
    DATA.with_borrow_mut(|(active, a)| {
        if *active != 0 || !matches!(bytes, SOURCE | TOTAL) {
            return 0;
        }
        *active = bytes;
        a.reply.fill(0);
        if bytes == TOTAL {
            a.output.fill([0.; 4]);
        }
        std::ptr::from_mut(a) as u32
    })
}

#[unsafe(no_mangle)]
pub fn dispatch(base: u32, len: u32, out: u32, cap: u32) -> u32 {
    DATA.with_borrow_mut(|(active, a)| {
        let [_, mode, seq, _, _, _, level, bytes] = a.header;
        if base != std::ptr::from_mut(a) as u32
            || len != HEADER
            || out != base + HEADER
            || cap != REPLY
            || *active == 0
            || *active != bytes
            || !matches!(mode, PIXELS | PLAN)
            || level > 512
            || a.header != request(seq, mode, level)
        {
            return 0;
        }
        let (threshold, gain) = params(level);
        if mode == PIXELS {
            glow(&a.input, &mut a.output, threshold, gain);
            a.reply = [1, seq, PIXELS, OUTPUT, (DST * 16) as u32, 0, 0, 0];
        } else {
            a.reply = [1, seq, PLAN, 1, threshold.to_bits(), 2, 1, gain.to_bits()];
        }
        REPLY
    })
}

#[unsafe(no_mangle)]
pub fn release(base: u32, bytes: u32) {
    DATA.with_borrow_mut(|(active, a)| {
        if *active == 0 || bytes != *active || base != std::ptr::from_mut(a) as u32 {
            core::arch::wasm32::unreachable();
        }
        *active = 0;
    });
}
