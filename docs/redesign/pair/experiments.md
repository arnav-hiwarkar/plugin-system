# Experiments that changed the design

12 December 2026 · Linux x86_64 · Tests of components, with no app window, production verifier or real project opened. See the [work queue](queue.md) for app-level acceptance and [cost report](cost.md) for a separate 126-trial scalar exercise.

## Does one packaged guest compute the same pixels on both engines?

Yes for [the fixed fixture](../../../tools/glow-probe/tests/pair.rs). From plugins-home with rustc 1.99.1, the wasm32-unknown-unknown target and cached dependencies, run

```sh
cd tools/glow-probe
rustfmt --edition 2024 --check guest.rs
cargo fmt --check
cargo test --offline --locked -j 2 --test pair -- --nocapture
cargo clippy --offline --locked -j 2 --all-targets -- -D warnings
```

The named test `one_local_package_renders_extended_pixels_across_tile_sizes_and_runtimes` passed. It compiles [the original Rust guest](../../../tools/glow-probe/guest.rs), packs the same module twice with a [test manifest](../../../tools/glow-probe/manifest.json), checks byte equality, writes and reopens a real ZIP file and runs the extracted code. Two local runs gave the following SHA-256 values.

| Artifact | SHA-256 |
|---|---|
| halo.craftplugin | `f59d0a8d693f6ba9479a50082beb1f05643aadf9d675e6437c61d5d701edf9c8` |
| halo.wasm | `42710f2e62ad527e8e9a7b26629dab29129c40f73dd1ab8ba7c9a93deac5ae6e` |

The reader first compares to known fixture bytes, including a one-byte negative. It does not establish safe loading of third-party archives. Test E1 must check malformed archives and independent builds without a known-good copy.

The import-free guest has no start section. It uses a **test-only** 12-word header with width in the input layout field, a four-byte sequence reply and a bounded reservation. One request supplies three rows of linear RGBA32F with a one-pixel border for one output row. For each RGB channel add the 3×3 mean of positive excess over 1 to the center and keep center alpha. This deliberately exercises **emission**. The independent oracle uses known contributions of isolated and overlapping impulses, including negative components and a non-half-precision sample.

Wasmtime 51.0.0 and wasmi 2.0.6 on the same machine each matched all 105 checked dispatches for a 9×5 source, output from (−1,−1) through (9,5) inclusive, across partitions of 11, 4+4+3 and eleven 1s per row. Width 128 and a final recovery call checked success. Width 129, seven bad header forms, truncated and surplus bytes, nonfinite halo and interior samples, oversize and outstanding reservations were rejected. These cases test the known guest. The second passing test `malformed_guest_replies_do_not_replace_the_last_good_pixels` exercises the same host reply validator using synthetic arenas. Refused, short, oversized, stale, nonfinite and truncated replies leave the last good bytes untouched. A subsequent valid reply uses the host's original layout even when the guest-side header is changed. A faulting executable in a real host remains an E3 check. The fixture uses store-level fuel. Per-turn metering, browser execution and malicious resource use remain open.

The small [control probe](../PROBE.md) did not expose a debug stack overflow seen on the larger guest using wasmi with only `std,validate`. Enabling `portable-dispatch` let the same exercise complete. The checked fixture also uses eager translation. This is a configuration observation, with no isolated root cause or speed inference. EffectCraft already uses portable dispatch. Test each resolved feature set and worker stack separately. See [wasmi's dispatch discussion](https://github.com/wasmi-labs/wasmi/issues/2039) and [Wasmtime's security model](https://docs.wasmtime.dev/security.html).

## Will those pixels survive placement?

**Both tested compositors drop radiance at zero alpha.** A foreground pixel [1,0,0,a] was placed over [0.25,0.5,0.75,1] at x=0 and x=1. The reference adds premultiplied foreground to background times (1−a), including light at a=0. Such pixels can represent emission under the [OpenEXR conventions](https://openexr.com/en/latest/TechnicalIntroduction.html).

| a | Reference RGBA | Actual RGBA in both hosts at both x positions |
|---|---|---|
| 0 | 1.25, 0.5, 0.75, 1 | 0.25, 0.5, 0.75, 1 |
| 0.5 | 1.125, 0.25, 0.375, 1 | 1.125, 0.25, 0.375, 1 |
| 1 | 1, 0, 0, 1 | 1, 0, 0, 1 |

The executed functions were EC `crates/raster/src/warp.rs::composite_warp_changed` using default options and FC `crates/render/src/blend.rs::composite_at` using Normal. They establish a limit of these paths. No inference about every mode or accelerator. This is why the first live operation has [coverage semantics](README.md) and fixed output. Until emission separately passes placement, flattening, masks and output, refuse that requirement. A pre-composite pixel comparison alone would have missed the problem.

**Follow-up control.** I implemented the [coverage equation](README.md) as a scratch Rust function and fed its output through both of the actual placement paths above. The neighboring sample [0.5,0,0,0.5] produced [0.5,0,0,1] over black and [1,0.5,0.5,1] over white in both. The math checks also passed for the highlight center, zero strength, a partially covered neighbor and refusal of emission. This verifies the proposed arithmetic and two placements on these samples. It does not measure or exercise a packaged coverage guest.

## Will an older project reader preserve plugin state?

No for both tested typed records. Inject `plugin: {entry: "halo", state: 1, blob: [1,2,3]}` into EC `PropGroup` and FC `EffectInstance`. The real deserializers accepted them. Both serializers retained the existing effect ID `x` and dropped the new field. This is a typed round trip only. The [format gates](formats.md) must also exercise entire documents, recovery and interchange.

## Will the framework keep a missing panel?

Yes **if a host placeholder stays registered**. At craft-libs `10b2df659eae8a3be83c52cd13114c821bfb8873` an owned string key opened alongside an inspector. A locked close and a protected close were both refused without changing serialized bytes. JSON reload followed by `Workspace::reconcile` retained both positions byte-for-byte when both keys were registered. With only the host registered, the **visible** result was just the inspector. A further reload and re-registration left the extra panel hidden. An explicit `set_visible` reopened it with exactly the original serialized bytes. Reconcile retains a bounded hidden location. Re-registration alone does not reshow an ordinary closable tab. The separate three-case binding predicate below illustrates how a built-in can keep its dock key. That predicate is test logic. The test covers neither rendering nor real authorization. See [panel identity](panels.md).

## Reproduce the source-level checks

Create two scratch Rust projects using the blocks below, substituting an absolute workspace path for `<ROOT>`. EC was at `c365cc90aa69966e73eee78e0e95263078dd5b40` and FC at `05825bc05f5a007b2925fc7d830aa86eacabacdc`. With the matching checkouts, run `cargo run -j 2 --bin placement` and `cargo run -j 2 --bin records` inside placement, then `cargo run -j 2` inside dock. On rerun use `--locked --offline` with a populated cache. Fresh transitive resolution may differ. Use an on-disk target directory. The FC modules are linked directly through `#[path]` to isolate their actual behavior. Avoid recursive formatting of linked sources.

### placement/Cargo.toml

```toml
[package]
name="placement"
edition="2024"
version="0.1.0"
[dependencies]
effectcraft-raster={path="<ROOT>/plugins-effectcraft/crates/raster"}
effectcraft-geom={path="<ROOT>/plugins-effectcraft/crates/geom"}
filmcraft-color={path="<ROOT>/plugins-filmcraft/crates/color"}
filmcraft-geom={path="<ROOT>/plugins-filmcraft/crates/geom"}
rayon="1"
filmcraft-frame={path="<ROOT>/plugins-filmcraft/crates/frame"}
filmcraft-project={path="<ROOT>/plugins-filmcraft/crates/project"}
effectcraft-project={path="<ROOT>/plugins-effectcraft/crates/project"}
serde_json="1"
```

### placement/src/main.rs

```rust
#[path = "<ROOT>/plugins-filmcraft/crates/render/src/blend.rs"]
pub mod blend;
#[path = "<ROOT>/plugins-filmcraft/crates/render/src/image.rs"]
pub mod image;
use effectcraft_geom::{Mat3, vec2};
use effectcraft_raster::{Image, WarpOpts, composite_warp_changed};
fn main() {
    coverage_controls();
    let background = [0.25, 0.5, 0.75, 1.0];
    for alpha in [0.0, 0.5, 1.0] {
        let fore = [1., 0., 0., alpha];
        let mut reference = background.map(|v| v * (1. - alpha));
        reference[0] += 1.;
        reference[3] += alpha;
        for shift in [0, 1] {
            let mut dst = Image::new(3, 1);
            dst.data.fill(background);
            let mut src = Image::new(1, 1);
            src.data[0] = fore;
            composite_warp_changed(
                &mut dst,
                &src,
                &Mat3::translate(vec2(shift as f64, 0.)),
                &WarpOpts::default(),
                None,
            );
            let mut target = image::Image::filled(3, 1, background);
            blend::composite_at(
                &mut target,
                &image::Image::filled(1, 1, fore),
                shift,
                0,
                1.,
                blend::Blend::Normal,
            );
            let ec = dst.data[shift];
            let fc = target.get(shift, 0);
            println!("a={alpha} x={shift} expected={reference:?} EC={ec:?} FC={fc:?}");
            assert_eq!(ec, fc);
            assert_eq!(ec == reference, alpha > 0.);
        }
    }
}
fn coverage(input: &[[f32; 4]; 9], strength: f32) -> Option<[f32; 4]> {
    if !(0.0..=1.0).contains(&strength)
        || input.iter().any(|p| {
            !p.iter().all(|v| v.is_finite())
                || !(0.0..=1.0).contains(&p[3])
                || (p[3] == 0.0 && p[..3] != [0.0; 3])
        })
    {
        return None;
    }
    let mut out = input[4];
    let mut peak = 0.0_f32;
    for c in 0..3 {
        let excess = input.iter().map(|p| (p[c] - 1.0).max(0.0)).sum::<f32>();
        let light = strength * excess / 9.0;
        out[c] += light;
        peak = peak.max(light);
    }
    out[3] += (1.0 - out[3]) * peak.min(1.0);
    out.iter().all(|v| v.is_finite()).then_some(out)
}
fn coverage_controls() {
    let mut samples = [[0.0; 4]; 9];
    samples[4] = [10., 0., 0., 1.];
    assert_eq!(coverage(&samples, 0.5), Some([10.5, 0., 0., 1.]));
    samples.swap(4, 3);
    assert_eq!(coverage(&samples, 0.), Some([0.; 4]));
    let neighbor = coverage(&samples, 0.5).unwrap();
    assert_eq!(neighbor, [0.5, 0., 0., 0.5]);
    for b in [0.0, 1.0] {
        let bg = [b, b, b, 1.];
        let expected = [0.5 + 0.5 * b, 0.5 * b, 0.5 * b, 1.];
        let mut ec = Image::new(3, 1);
        ec.data.fill(bg);
        let mut src = Image::new(1, 1);
        src.data[0] = neighbor;
        composite_warp_changed(
            &mut ec,
            &src,
            &Mat3::translate(vec2(1., 0.)),
            &WarpOpts::default(),
            None,
        );
        let mut fc = image::Image::filled(3, 1, bg);
        blend::composite_at(
            &mut fc,
            &image::Image::filled(1, 1, neighbor),
            1,
            0,
            1.,
            blend::Blend::Normal,
        );
        assert_eq!(ec.data[1], expected);
        assert_eq!(fc.get(1, 0), expected);
        assert_eq!(ec.data[0], bg);
        assert_eq!(fc.get(2, 0), bg);
        println!("coverage b={b} EC={:?} FC={:?}", ec.data[1], fc.get(1, 0));
    }
    samples[4] = [0., 0., 0., 0.5];
    assert_eq!(coverage(&samples, 0.5), Some([0.5, 0., 0., 0.75]));
    samples[3][3] = 0.;
    assert!(coverage(&samples, 0.5).is_none());
}
```

### placement/src/bin/records.rs

```rust
use serde_json::{from_value, json, to_value};
fn main() {
    let state = json!({"entry":"halo","state":1,"blob":[1,2,3]});
    let ec = json!({"uid":7,"match":"fx","name":"Glow","kind":{"kind":"Effect","effect":"x"},"enabled":true,"plugin":state});
    let fc = json!({"effect":"x","enabled":true,"params":{},"plugin":state});
    let a = to_value(from_value::<effectcraft_project::props::PropGroup>(ec).unwrap()).unwrap();
    let b = to_value(from_value::<filmcraft_project::EffectInstance>(fc).unwrap()).unwrap();
    println!("ec {a} fc {b}");
    assert_eq!(a["kind"]["effect"], "x");
    assert_eq!(b["effect"], "x");
    for value in [a, b] {
        assert!(value.get("plugin").is_none());
    }
}
```

### dock/Cargo.toml

```toml
[package]
name="dock-check"
edition="2024"
version="0.1.0"
[dependencies]
craft-behavior={path="<ROOT>/plugins-craft-libs/crates/behavior"}
serde_json="1"
```

### dock/src/main.rs

```rust
use craft_behavior::dock::{Layout, Node, Permissions, Workspace};
use serde_json::{from_slice, to_vec};
fn main() {
    let host = String::from("inspector");
    let extra = String::from("example.halo/levels");
    let base = Workspace::new(Layout::new(Some(Node::tabs(vec![host.clone()], 0)), vec![]));
    let mut live = base.clone();
    let allow = |_: &String| Permissions::ALL;
    live.set_visible(extra.clone(), true, Some(host.clone()), false, allow)
        .unwrap();
    live.validate().unwrap();
    let bytes = to_vec(&live).unwrap();
    assert_eq!(live.layout().panels(), [&host, &extra]);
    assert!(
        live.set_visible(extra.clone(), false, None, true, allow)
            .is_err()
    );
    assert!(
        live.set_visible(host.clone(), false, None, false, |_| Permissions::PROTECTED)
            .is_err()
    );
    assert_eq!(bytes, to_vec(&live).unwrap());
    let mut saved: Workspace<String> = from_slice(&bytes).unwrap();
    saved.reconcile(|id| id == &host || id == &extra, allow, &base);
    assert_eq!(bytes, to_vec(&saved).unwrap());
    let bind = |digest: &str, granted: bool| {
        if digest == "A" && granted {
            "alternate"
        } else {
            "builtin"
        }
    };
    assert_eq!(bind("A", true), "alternate");
    assert_eq!(bind("A", false), "builtin");
    assert_eq!(bind("B", true), "builtin");
    let mut dropped = saved.clone();
    dropped.reconcile(|id| id == &host, allow, &base);
    dropped.validate().unwrap();
    assert_eq!(dropped.layout().panels(), [&host]);
    println!(
        "kept {:?}, dropped {:?}",
        saved.layout().panels(),
        dropped.layout().panels()
    );
    let mut reopened: Workspace<String> = from_slice(&to_vec(&dropped).unwrap()).unwrap();
    reopened.reconcile(|_| true, allow, &base);
    assert_eq!(reopened.layout().panels(), [&host]);
    reopened
        .set_visible(extra.clone(), true, None, false, allow)
        .unwrap();
    assert_eq!(reopened.layout().panels(), [&host, &extra]);
    assert_eq!(bytes, to_vec(&reopened).unwrap());
}
```
