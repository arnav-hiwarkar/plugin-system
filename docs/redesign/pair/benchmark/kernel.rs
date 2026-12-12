pub const EDGE: usize = 256;
pub const PITCH: usize = EDGE + 2;
pub const SRC: usize = PITCH * PITCH;
pub const DST: usize = EDGE * EDGE;
pub type Pixel = [f32; 4];
pub const PIXELS: u32 = 1;
pub const PLAN: u32 = 2;
pub const HEADER: u32 = 32;
pub const REPLY: u32 = 32;
pub const SOURCE: u32 = HEADER + REPLY;
pub const OUTPUT: u32 = SOURCE + (SRC * 16) as u32;
pub const TOTAL: u32 = OUTPUT + (DST * 16) as u32;

pub fn request(seq: u32, mode: u32, level: u32) -> [u32; 8] {
    [
        1,
        mode,
        seq,
        EDGE as u32,
        EDGE as u32,
        1,
        level,
        if mode == PIXELS { TOTAL } else { SOURCE },
    ]
}

pub fn params(level: u32) -> (f32, f32) {
    (1., level as f32 / 256.)
}

#[inline(never)]
pub fn glow(input: &[Pixel], output: &mut [Pixel], threshold: f32, strength: f32) {
    assert_eq!(input.len(), SRC);
    assert_eq!(output.len(), DST);
    for (i, result) in output.iter_mut().enumerate() {
        let start = i / EDGE * PITCH + i % EDGE;
        let center = input[start + PITCH + 1];
        for c in 0..3 {
            let mut sum = 0.;
            for dy in 0..3 {
                for dx in 0..3 {
                    sum += (input[start + dy * PITCH + dx][c] - threshold).max(0.);
                }
            }
            result[c] = center[c] + sum / 9. * strength;
        }
        result[3] = center[3];
    }
}
