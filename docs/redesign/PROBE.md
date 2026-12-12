# Can two runtimes accept the same Rust-built guest?

**Yes, for this small control-flow fixture.** On Linux x86_64, rustc 1.99.1 produced a single import-free `wasm32-unknown-unknown` module with SHA-256 `b44b95bac40b6bed6ea375dd9872a170582512f62df427ea7492ea93b0fd0609`. Wasmtime 51.0.0 and wasmi 2.0.6 each completed two fresh instantiations. Each instance preserved all bits of five unsigned values in one request, accepted a second call with the response, returned the expected byte reversal and trapped on fuel exhaustion in a deliberate infinite loop. No app, GPU, native helper, browser, real bundle or timing comparison was involved. This tests the idea of returning to the host between turns, not the complete proposed ABI.

The probe built, passed a second `cargo run --locked --offline -j 2` and passed `cargo clippy --locked --offline -j 2 --all-targets -- -D warnings`. The first attempt mixed wasmi 2.0.3 with internal crates at 2.0.6 and failed to compile. Using a consistent 2.0.6 set and explicitly enabling `validate` fixed it. Pin and test the resolved engine graph. Keep validation mandatory. The shared fuel value below exists only to terminate the fixture, with no equivalence claim between engines. [Earlier SIMD and large-reply evidence](../run-1129/S-SPIKE.md) covers different binaries and engine versions.

The later [spatial guest and host experiments](pair/experiments.md) cover a larger guest and a runtime configuration issue this small fixture missed.

## Reproduction

Use an empty scratch directory, with the wasm32 target installed. Save the three blocks under the indicated paths. Run `rustc --edition=2024 --target wasm32-unknown-unknown --crate-type=cdylib -C opt-level=2 -C panic=abort guest.rs -o guest.wasm` and then `cargo run -j 2`. A fresh dependency resolution can differ from this run. For the production fixture retain the full lockfile and replace the diagnostic string check with typed per-engine traps.

### Cargo.toml

```toml
[package]
name = "portability-probe"
edition = "2024"
version = "0.0.0"
publish = false

[dependencies]
wasmtime = {version = "=51.0.0", default-features = false, features = ["runtime", "cranelift", "std"]}
wasmi = {version = "=2.0.6", default-features = false, features = ["std", "validate"]}

[profile.dev]
debug = 0
```

### guest.rs

```rust
#![no_std]

#[panic_handler]
fn failed(_: &core::panic::PanicInfo) -> ! {
    core::arch::wasm32::unreachable()
}

#[unsafe(no_mangle)]
pub extern "C" fn step(mode: u32, value: u32) -> u64 {
    match mode {
        0 => (1_u64 << 32) | u64::from(value),
        1 => (2_u64 << 32) | u64::from(value.swap_bytes()),
        2 => loop {
            core::hint::spin_loop()
        },
        _ => core::arch::wasm32::unreachable(),
    }
}
```

### src/main.rs

```rust
use std::error::Error;

type Check = Result<(), Box<dyn Error>>;

fn check_turns(mut step: impl FnMut(u32, u32) -> Result<u64, String>) -> Check {
    for input in [0, 1, 0x12345678, 0x80000000, u32::MAX] {
        let request = step(0, input)?;
        assert_eq!(request >> 32, 1);
        assert_eq!(request as u32, input);
        let result = step(1, request as u32)?;
        assert_eq!(result >> 32, 2);
        assert_eq!(result as u32, input.swap_bytes());
    }
    let Err(error) = step(2, 0) else {
        return Err("unbounded loop succeeded".into());
    };
    if !error.contains("fuel") {
        return Err(error.into());
    }
    Ok(())
}

fn desktop(bytes: &[u8]) -> Check {
    let mut config = wasmtime::Config::new();
    config.consume_fuel(true);
    let engine = wasmtime::Engine::new(&config).map_err(|error| error.to_string())?;
    let module = wasmtime::Module::new(&engine, bytes).map_err(|error| error.to_string())?;
    assert_eq!(module.imports().count(), 0);
    let mut store = wasmtime::Store::new(&engine, ());
    store.set_fuel(10000).map_err(|error| error.to_string())?;
    let instance =
        wasmtime::Instance::new(&mut store, &module, &[]).map_err(|error| error.to_string())?;
    let step = instance
        .get_typed_func::<(u32, u32), u64>(&mut store, "step")
        .map_err(|error| error.to_string())?;
    check_turns(|mode, value| {
        step.call(&mut store, (mode, value))
            .map_err(|error| format!("{error:#}"))
    })
}

fn interpreter(bytes: &[u8]) -> Check {
    let mut config = wasmi::Config::default();
    config.consume_fuel(true);
    let engine = wasmi::Engine::new(&config);
    let module = wasmi::Module::new(&engine, bytes)?;
    assert_eq!(module.imports().count(), 0);
    let mut store = wasmi::Store::new(&engine, ());
    store.set_fuel(10000)?;
    let instance = wasmi::Linker::new(&engine).instantiate_and_start(&mut store, &module)?;
    let step = instance.get_typed_func::<(u32, u32), u64>(&store, "step")?;
    check_turns(|mode, value| {
        step.call(&mut store, (mode, value))
            .map_err(|error| error.to_string())
    })
}

fn main() -> Check {
    let bytes = include_bytes!("../guest.wasm");
    for _ in 0..2 {
        desktop(bytes)?;
        interpreter(bytes)?;
    }
    println!("Both engines passed request, reply, fuel exhaustion and fresh restart");
    Ok(())
}
```
