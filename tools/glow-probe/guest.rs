use std::cell::RefCell;

const LIMIT: usize = 65536;
const HEADER: usize = 48;

#[repr(C)]
struct Arena {
    active: usize,
    data: [u8; LIMIT],
}

thread_local! {
    static ARENA: RefCell<Arena> = const { RefCell::new(Arena { active: 0, data: [0; LIMIT] }) };
}

#[unsafe(no_mangle)]
pub fn craft_abi() -> u32 {
    1
}

#[unsafe(no_mangle)]
pub fn craft_reserve(bytes: usize) -> usize {
    ARENA.with_borrow_mut(|a| {
        if bytes == 0 || bytes > LIMIT || a.active != 0 {
            return 0;
        }
        a.active = bytes;
        a.data[..bytes].fill(0);
        a.data.as_mut_ptr() as usize
    })
}

#[unsafe(no_mangle)]
pub fn craft_release(base: usize, bytes: usize) {
    ARENA.with_borrow_mut(|a| {
        if base != a.data.as_ptr() as usize || bytes != a.active {
            core::arch::wasm32::unreachable();
        }
        a.active = 0;
    })
}

#[unsafe(no_mangle)]
pub fn craft_dispatch(base: usize, len: usize, out: usize, cap: usize) -> usize {
    ARENA.with_borrow_mut(|a| {
        if base != a.data.as_ptr() as usize
            || len != HEADER
            || out != base + HEADER
            || cap != 4
            || a.active < HEADER + cap
        {
            return 0;
        }
        let (header, rest) = a.data[..a.active].split_at_mut(HEADER);
        let (reply, bulk) = rest.split_at_mut(cap);
        let mut fields = [0usize; 12];
        for (value, word) in fields.iter_mut().zip(header.chunks_exact(4)) {
            *value = usize::from_le_bytes([word[0], word[1], word[2], word[3]]);
        }
        let [1, 1, sequence, 2, 1, src, bytes, width, 2, dst, size, 0] = fields else {
            return 0;
        };
        if !(1..=128).contains(&width)
            || src != HEADER + cap
            || size != width * 16
            || bytes != (width + 2) * 3 * 16
            || dst != src + bytes
            || bulk.len() != bytes + size
        {
            return 0;
        }
        let (input, output) = bulk.split_at_mut(bytes);
        if input
            .chunks_exact(4)
            .any(|b| !f32::from_le_bytes([b[0], b[1], b[2], b[3]]).is_finite())
        {
            return 0;
        }
        let sample = |x: usize, y: usize, c: usize| {
            let i = ((y * (width + 2) + x) * 4 + c) * 4;
            f32::from_le_bytes([input[i], input[i + 1], input[i + 2], input[i + 3]])
        };
        for (j, channel) in output.chunks_exact_mut(4).enumerate() {
            let (x, c) = (j / 4, j % 4);
            let mut v = sample(x + 1, 1, c);
            if c != 3 {
                let mut sum = 0.0;
                for y in 0..3 {
                    for dx in 0..3 {
                        sum += (sample(x + dx, y, c) - 1.0).max(0.0);
                    }
                }
                v += sum / 9.0;
            }
            if !v.is_finite() {
                return 0;
            }
            channel.copy_from_slice(&v.to_le_bytes());
        }
        reply.copy_from_slice(&sequence.to_le_bytes());
        cap
    })
}
