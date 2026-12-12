use sha2::{Digest, Sha256};
use std::io::{Cursor, Read, Write};
use std::path::Path;
use std::process::Command;
use zip::{CompressionMethod, ZipArchive, ZipWriter, write::SimpleFileOptions};

const MANIFEST: &[u8] = include_bytes!("../manifest.json");
const MODULE: &str = "wasm/halo.wasm";
const HEADER: u32 = 48;
const INPUT: u32 = HEADER + 4;
const WIDTH: usize = 9;
const HEIGHT: usize = 5;
type Pixel = [f32; 4];

fn pack(wasm: &[u8]) -> Vec<u8> {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    for (name, data) in [("manifest.json", MANIFEST), (MODULE, wasm)] {
        zip.start_file(name, options).unwrap();
        zip.write_all(data).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

fn open_fixture(bytes: &[u8], expected: &[u8]) -> Option<Vec<u8>> {
    if bytes != expected {
        return None;
    }
    let mut archive = ZipArchive::new(Cursor::new(bytes)).ok()?;
    let mut read = |name: &str| {
        let mut data = Vec::new();
        archive.by_name(name).ok()?.read_to_end(&mut data).ok()?;
        Some(data)
    };
    (read("manifest.json")? == MANIFEST).then_some(())?;
    read(MODULE)
}

fn input(x: isize, y: isize) -> Pixel {
    match (x, y) {
        (0, 0) => [10., 0., 0., 0.],
        (3, 2) => [0., 19., 0., 0.5],
        (8, 4) => [0., 0., 28., 1.],
        (4, 2) => [0., 10., 0., 1.],
        (4, 3) => [-0.5, 0., 0.25001, 1.],
        _ => [0.; 4],
    }
}

fn expected(x: isize, y: isize) -> Pixel {
    let mut px = input(x, y);
    if x.abs_diff(4) <= 1 && y.abs_diff(2) <= 1 {
        px[1] += 1.;
    }
    for (channel, (cx, cy)) in [(0, 0), (3, 2), (8, 4)].into_iter().enumerate() {
        if x.abs_diff(cx) <= 1 && y.abs_diff(cy) <= 1 {
            px[channel] += (channel + 1) as f32;
        }
    }
    px
}

fn request(seq: u32, left: isize, y: isize, width: u32) -> Vec<u8> {
    let input_len = (width + 2) * 3 * 16;
    let source_end = INPUT + input_len;
    let values = [
        1,
        1,
        seq,
        2,
        1,
        INPUT,
        input_len,
        width,
        2,
        source_end,
        width * 16,
        0,
        0,
    ];
    let mut message: Vec<u8> = values.into_iter().flat_map(u32::to_le_bytes).collect();
    for row in y - 1..=y + 1 {
        for x in left - 1..=left + width as isize {
            message.extend(input(x, row).into_iter().flat_map(f32::to_le_bytes));
        }
    }
    message.resize((source_end + width * 16) as usize, 0);
    message
}

fn check_pixels(mut run: impl FnMut(&[u8]) -> Option<Vec<u8>>) {
    let mut seq = 0;
    for step in [WIDTH + 2, 4, 1] {
        for y in -1..=HEIGHT as isize {
            for offset in (0..WIDTH + 2).step_by(step) {
                let width = step.min(WIDTH + 2 - offset);
                let left = offset as isize - 1;
                seq += 1;
                let response = run(&request(seq, left, y, width as u32)).unwrap();
                let wanted: Vec<_> = (left..left + width as isize)
                    .flat_map(|x| expected(x, y))
                    .flat_map(f32::to_le_bytes)
                    .collect();
                assert_eq!(response, wanted, "step {step}, x {left}, y {y}");
            }
        }
    }
    for (index, value) in [
        (0, 2u32),
        (3, 3),
        (5, u32::MAX),
        (6, 0),
        (7, 129),
        (9, INPUT),
        (10, 0),
    ] {
        let mut invalid = request(1000, 0, 0, 5);
        invalid[index * 4..index * 4 + 4].copy_from_slice(&value.to_le_bytes());
        assert_eq!(run(&invalid), None);
    }
    assert!(run(&request(1001, 0, 0, 128)).is_some());
    assert_eq!(run(&request(1002, 0, 0, 129)), None);
    let mut invalid = request(1003, 0, 0, 5);
    invalid.push(0);
    assert_eq!(run(&invalid), None);
    invalid.truncate(invalid.len() - 2);
    assert_eq!(run(&invalid), None);
    for pixel in [0, 8] {
        let mut invalid = request(1004, 0, 0, 5);
        let start = INPUT as usize + pixel * 16;
        invalid[start..start + 4].copy_from_slice(&f32::NAN.to_le_bytes());
        assert_eq!(run(&invalid), None);
    }
    assert!(run(&request(1005, 0, 0, 5)).is_some());
}

#[derive(Debug, PartialEq)]
enum ReplyFault {
    Rejected,
    Length,
    Sequence,
    Layout,
    NonFinite,
}

fn checked_output<'a>(
    request: &[u8],
    arena: &'a [u8],
    reply_len: u32,
) -> Result<&'a [u8], ReplyFault> {
    match reply_len {
        0 => return Err(ReplyFault::Rejected),
        4 => {}
        _ => return Err(ReplyFault::Length),
    }
    if request.len() != arena.len() || request.len() < INPUT as usize {
        return Err(ReplyFault::Layout);
    }
    if arena[HEADER as usize..INPUT as usize] != request[8..12] {
        return Err(ReplyFault::Sequence);
    }
    let width = u32::from_le_bytes(request[28..32].try_into().unwrap()) as usize;
    if !(1..=128).contains(&width) {
        return Err(ReplyFault::Layout);
    }
    let start = INPUT as usize + (width + 2) * 3 * 16;
    if start + width * 16 != arena.len() {
        return Err(ReplyFault::Layout);
    }
    let output = &arena[start..];
    if output
        .as_chunks::<4>()
        .0
        .iter()
        .any(|word| !f32::from_le_bytes(*word).is_finite())
    {
        return Err(ReplyFault::NonFinite);
    }
    Ok(output)
}

#[test]
fn malformed_guest_replies_do_not_replace_the_last_good_pixels() {
    let original = request(47, 0, 0, 1);
    let mut valid = original.clone();
    valid[HEADER as usize..INPUT as usize].copy_from_slice(&47u32.to_le_bytes());
    let start = valid.len() - 16;
    valid[start..start + 4].copy_from_slice(&0.5f32.to_le_bytes());
    let mut stale = valid.clone();
    stale[HEADER as usize] = 46;
    let mut invalid = valid.clone();
    invalid[start..start + 4].copy_from_slice(&f32::NAN.to_le_bytes());
    let mut forged = valid.clone();
    forged[16..44].fill(0xff);
    let mut published = vec![7; 16];
    for (arena, n, fault) in [
        (&valid[..], 0, ReplyFault::Rejected),
        (&valid[..], 3, ReplyFault::Length),
        (&valid[..], u32::MAX, ReplyFault::Length),
        (&stale[..], 4, ReplyFault::Sequence),
        (&invalid[..], 4, ReplyFault::NonFinite),
        (&valid[..start], 4, ReplyFault::Layout),
    ] {
        let publish =
            checked_output(&original, arena, n).map(|bytes| published.copy_from_slice(bytes));
        assert_eq!(publish, Err(fault));
        assert_eq!(published, [7; 16]);
    }
    published.copy_from_slice(checked_output(&original, &forged, 4).unwrap());
    assert_eq!(published, valid[start..]);
}

macro_rules! exercise {
    ($instance:ident, $store:ident) => {{
        let memory = $instance.get_memory(&mut $store, "memory").unwrap();
        let abi = $instance
            .get_typed_func::<(), u32>(&mut $store, "craft_abi")
            .unwrap();
        let reserve = $instance
            .get_typed_func::<u32, u32>(&mut $store, "craft_reserve")
            .unwrap();
        let dispatch = $instance
            .get_typed_func::<(u32, u32, u32, u32), u32>(&mut $store, "craft_dispatch")
            .unwrap();
        let release = $instance
            .get_typed_func::<(u32, u32), ()>(&mut $store, "craft_release")
            .unwrap();
        assert_eq!(abi.call(&mut $store, ()).unwrap(), 1);
        assert_eq!(reserve.call(&mut $store, 65537).unwrap(), 0);
        check_pixels(|request| {
            let total = u32::try_from(request.len()).unwrap();
            let base = reserve.call(&mut $store, total).unwrap();
            assert_ne!(base, 0);
            assert_eq!(reserve.call(&mut $store, 64).unwrap(), 0);
            let end = base.checked_add(total).unwrap() as usize;
            assert!(end <= memory.data(&$store).len());
            memory.write(&mut $store, base as usize, request).unwrap();
            let n = dispatch
                .call(&mut $store, (base, HEADER, base + HEADER, 4))
                .unwrap();
            let arena = &memory.data(&$store)[base as usize..end];
            let output = match checked_output(request, arena, n) {
                Ok(bytes) => Some(bytes.to_vec()),
                Err(ReplyFault::Rejected) => None,
                Err(fault) => panic!("unexpected guest reply: {fault:?}"),
            };
            release.call(&mut $store, (base, total)).unwrap();
            output
        });
    }};
}

fn desktop(wasm: &[u8]) {
    let mut config = wasmtime::Config::new();
    config.consume_fuel(true);
    let engine = wasmtime::Engine::new(&config).unwrap();
    let module = wasmtime::Module::new(&engine, wasm).unwrap();
    assert_eq!(module.imports().count(), 0);
    let mut store = wasmtime::Store::new(&engine, ());
    store.set_fuel(50_000_000).unwrap();
    let instance = wasmtime::Instance::new(&mut store, &module, &[]).unwrap();
    exercise!(instance, store);
}

fn interpreter(wasm: &[u8]) {
    let mut config = wasmi::Config::default();
    config.consume_fuel(true);
    config.compilation_mode(wasmi::CompilationMode::Eager);
    let engine = wasmi::Engine::new(&config);
    let module = wasmi::Module::new(&engine, wasm).unwrap();
    assert_eq!(module.imports().count(), 0);
    let mut store = wasmi::Store::new(&engine, ());
    store.set_fuel(50_000_000).unwrap();
    let instance = wasmi::Linker::new(&engine)
        .instantiate_and_start(&mut store, &module)
        .unwrap();
    exercise!(instance, store);
}

#[test]
fn one_local_package_renders_extended_pixels_across_tile_sizes_and_runtimes() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let guest = dir.join("halo.wasm");
    let status = Command::new("rustc")
        .args([
            "--edition=2024",
            "--crate-type=cdylib",
            "--target",
            "wasm32-unknown-unknown",
            "-C",
            "opt-level=2",
            "-C",
            "panic=abort",
            "-C",
            "strip=symbols",
            "-D",
            "warnings",
            "guest.rs",
            "-o",
        ])
        .arg(&guest)
        .status()
        .unwrap();
    assert!(status.success());
    let wasm = std::fs::read(guest).unwrap();
    let bundle = pack(&wasm);
    assert_eq!(bundle, pack(&wasm));
    let file = dir.join("halo.craftplugin");
    std::fs::write(&file, &bundle).unwrap();
    let bytes = std::fs::read(&file).unwrap();
    let code = open_fixture(&bytes, &bundle).unwrap();
    assert_eq!(code, wasm);
    for item in wasmparser::Parser::new(0).parse_all(&code) {
        assert!(!matches!(
            item.unwrap(),
            wasmparser::Payload::StartSection { .. }
        ));
    }
    let mut changed = bytes.clone();
    changed[64] ^= 1;
    assert!(open_fixture(&changed, &bundle).is_none());
    println!(
        "{} {:x}, module {:x}",
        file.display(),
        Sha256::digest(&bundle),
        Sha256::digest(&wasm)
    );
    desktop(&code);
    interpreter(&code);
}
