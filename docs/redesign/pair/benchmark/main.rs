mod kernel;
use bytemuck::{cast_slice, cast_slice_mut};
use kernel::*;
use std::{hint::black_box, time::Instant};
use wasmtime::{Config, Engine, Instance, Memory, Module, OptLevel, Store, TypedFunc};

const _: () = assert!(cfg!(target_endian = "little"));
const FUEL: u64 = 100_000_000;
const WARM: usize = 12;
const SAMPLES: usize = 42;
const ORDERS: [&[u8; 3]; 6] = [b"ABC", b"CBA", b"BCA", b"ACB", b"CAB", b"BAC"];

struct Guest {
    store: Store<()>,
    memory: Memory,
    reserve: TypedFunc<u32, u32>,
    dispatch: TypedFunc<(u32, u32, u32, u32), u32>,
    release: TypedFunc<(u32, u32), ()>,
}

fn validate(reply: [u32; 8], seq: u32, mode: u32) -> Option<(f32, f32)> {
    match reply {
        [1, s, PIXELS, OUTPUT, n, 0, 0, 0]
            if s == seq && mode == PIXELS && n == (DST * 16) as u32 =>
        {
            Some((0., 0.))
        }
        [1, s, PLAN, 1, t, 2, 1, g] if s == seq && mode == PLAN => {
            let (threshold, gain) = (f32::from_bits(t), f32::from_bits(g));
            (threshold == 1. && (0.0..=2.).contains(&gain)).then_some((threshold, gain))
        }
        _ => None,
    }
}

impl Guest {
    fn new(module: &Module) -> Self {
        let mut store = Store::new(module.engine(), ());
        store.set_fuel(FUEL).unwrap();
        let i = Instance::new(&mut store, module, &[]).unwrap();
        Self {
            memory: i.get_memory(&mut store, "memory").unwrap(),
            reserve: i.get_typed_func(&mut store, "reserve").unwrap(),
            dispatch: i.get_typed_func(&mut store, "dispatch").unwrap(),
            release: i.get_typed_func(&mut store, "release").unwrap(),
            store,
        }
    }

    fn invoke(
        &mut self,
        header: [u32; 8],
        src: &[Pixel],
        dst: &mut [Pixel],
        times: &mut Times,
    ) -> (f32, f32) {
        let mode = header[1];
        let total = header[7];
        self.store.set_fuel(FUEL).unwrap();
        let base = self.reserve.call(&mut self.store, total).unwrap();
        assert!(base > 0 && base.is_multiple_of(4));
        let end = base.checked_add(total).unwrap() as usize;
        assert!(end <= self.memory.data_size(&self.store));
        self.memory
            .write(&mut self.store, base as usize, cast_slice(&header))
            .unwrap();
        if mode == PIXELS {
            self.memory
                .write(&mut self.store, (base + SOURCE) as usize, cast_slice(src))
                .unwrap();
        }
        times.mark(1);
        let len = self
            .dispatch
            .call(&mut self.store, (base, HEADER, base + HEADER, REPLY))
            .unwrap();
        times.mark(2);
        assert_eq!(len, REPLY);
        assert!(end <= self.memory.data_size(&self.store));
        let mut reply = [0u32; 8];
        self.memory
            .read(
                &self.store,
                (base + HEADER) as usize,
                cast_slice_mut(&mut reply),
            )
            .unwrap();
        let pair = validate(reply, header[2], mode).unwrap();
        if mode == PIXELS {
            self.memory
                .read(&self.store, (base + OUTPUT) as usize, cast_slice_mut(dst))
                .unwrap();
        }
        self.release.call(&mut self.store, (base, total)).unwrap();
        times.fuel = FUEL - self.store.get_fuel().unwrap();
        assert!(times.fuel > 0);
        times.mark(3);
        pair
    }
}

struct Times {
    last: Instant,
    ns: [u64; 6],
    fuel: u64,
}

impl Times {
    fn mark(&mut self, index: usize) {
        let next = Instant::now();
        self.ns[index] = (next - self.last).as_nanos() as u64;
        self.last = next;
    }
}

fn finite(data: &[Pixel]) -> bool {
    data.as_flattened().iter().all(|v| v.is_finite())
}

fn run(
    path: u8,
    seq: u32,
    level: u32,
    src: &[Pixel],
    dst: &mut [Pixel],
    guest: &mut Guest,
) -> Times {
    let mut times = Times {
        last: Instant::now(),
        ns: [0; 6],
        fuel: 0,
    };
    assert!(src.len() == SRC && dst.len() == DST && finite(src) && level <= 512);
    times.mark(0);
    let pair = match path {
        b'A' => params(level),
        b'B' => guest.invoke(request(seq, PIXELS, level), src, dst, &mut times),
        b'C' => guest.invoke(request(seq, PLAN, level), src, dst, &mut times),
        _ => unreachable!(),
    };
    if path != b'B' {
        glow(src, dst, pair.0, pair.1);
        times.mark(4);
    }
    assert!(finite(black_box(dst)));
    times.mark(5);
    times
}

fn controls(module: &Module) {
    let mut g = Guest::new(module);
    assert_eq!(g.reserve.call(&mut g.store, TOTAL + 4).unwrap(), 0);
    let base = g.reserve.call(&mut g.store, SOURCE).unwrap();
    assert_ne!(base, 0);
    assert_eq!(g.reserve.call(&mut g.store, SOURCE).unwrap(), 0);
    let mut bad = request(1, PLAN, 256);
    bad[3] = 255;
    g.memory
        .write(&mut g.store, base as usize, cast_slice(&bad))
        .unwrap();
    assert_eq!(
        g.dispatch
            .call(&mut g.store, (base, HEADER, base + HEADER, REPLY))
            .unwrap(),
        0
    );
    g.store.set_fuel(0).unwrap();
    let err = g
        .dispatch
        .call(&mut g.store, (base, HEADER, base + HEADER, REPLY))
        .unwrap_err();
    assert_eq!(
        err.downcast_ref::<wasmtime::Trap>(),
        Some(&wasmtime::Trap::OutOfFuel)
    );
    let good = [1, 1, PLAN, 1, 1f32.to_bits(), 2, 1, 1f32.to_bits()];
    assert!(validate(good, 1, PLAN).is_some());
    for (pos, bits) in [
        (1, 2),
        (3, 4),
        (6, 2),
        (7, f32::NAN.to_bits()),
        (7, 3f32.to_bits()),
    ] {
        let mut bad = good;
        bad[pos] = bits;
        assert!(validate(bad, 1, PLAN).is_none());
    }
    assert!(
        validate(
            [1, 1, PIXELS, SOURCE, (DST * 16) as u32, 0, 0, 0],
            1,
            PIXELS
        )
        .is_none()
    );
    assert!(!finite(&[[0., 0., f32::INFINITY, 1.]]));
    let mut src = vec![[0.; 4]; SRC];
    let mut expected = vec![[0.; 4]; DST];
    src[0] = [10., 0., 0., 0.];
    src[PITCH + 1] = [-0.5, 19., 0., 0.5];
    src[SRC - 1] = [0., 0., 28., 0.];
    expected[0] = [0.5, 21., 0., 0.5];
    expected[1][1] = 2.;
    expected[EDGE][1] = 2.;
    expected[EDGE + 1][1] = 2.;
    expected[DST - 1][2] = 3.;
    for path in b"ABC" {
        let mut dst = vec![[f32::NAN; 4]; DST];
        run(*path, 42, 256, &src, &mut dst, &mut Guest::new(module));
        assert_eq!(dst, expected);
    }
}

fn main() {
    let process: u32 = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut config = Config::new();
    config
        .consume_fuel(true)
        .cranelift_opt_level(OptLevel::Speed)
        .wasm_relaxed_simd(false)
        .wasm_simd(false);
    let engine = Engine::new(&config).unwrap();
    let wasm = include_bytes!("guest.wasm");
    Module::validate(&engine, wasm).unwrap();
    let module = Module::new(&engine, wasm).unwrap();
    assert_eq!(module.imports().len(), 0);
    controls(&module);
    let mut pixels = Guest::new(&module);
    let mut plans = Guest::new(&module);
    let mut src = vec![[0.; 4]; SRC];
    let mut buffers = [(); 3].map(|_| vec![[0.; 4]; DST]);
    let mut rows = vec![];
    for i in 0..WARM + SAMPLES {
        let seq = process * 1000 + i as u32;
        let mut rng = seq;
        for p in &mut src {
            for (c, x) in p.iter_mut().enumerate() {
                rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
                *x = if c == 3 {
                    (rng >> 24) as f32 / 255.
                } else {
                    (rng >> 20) as f32 / 1024. - 0.5
                };
            }
        }
        let level = 128 + seq * 31 % 257;
        let order = ORDERS[i % ORDERS.len()];
        let measurements = order.map(|path| {
            let dst = &mut buffers[(path - b'A') as usize];
            let guest = if path == b'C' {
                &mut plans
            } else {
                &mut pixels
            };
            run(
                path,
                seq,
                black_box(level),
                black_box(&src),
                black_box(dst),
                guest,
            )
        });
        let bytes = |j: usize| -> &[u8] { cast_slice(&buffers[j]) };
        assert!(bytes(0) == bytes(1) && bytes(0) == bytes(2));
        if i >= WARM {
            let digest = bytes(0).iter().fold(0xcbf29ce484222325u64, |h, &b| {
                (h ^ b as u64).wrapping_mul(0x100000001b3)
            });
            for (path, t) in order.iter().zip(measurements) {
                rows.push((seq, level, *path, t, digest));
            }
        }
    }
    if process == 1 {
        println!(
            "process\tseq\tlevel_q8\tpath\tinput_check_ns\tprepare_write_ns\tdispatch_ns\tread_cleanup_ns\thost_kernel_ns\toutput_check_ns\ttotal_ns\tfuel\toutput_fnv64"
        );
    }
    for (seq, level, path, t, digest) in rows {
        let [a, b, c, d, e, f] = t.ns;
        let total: u64 = t.ns.iter().sum();
        println!(
            "{process}\t{seq}\t{level}\t{}\t{a}\t{b}\t{c}\t{d}\t{e}\t{f}\t{total}\t{}\t{digest:016x}",
            path as char, t.fuel
        );
    }
}
