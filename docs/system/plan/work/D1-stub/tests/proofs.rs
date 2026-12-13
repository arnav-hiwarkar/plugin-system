use d1_stub::{Error, Result, author::*, examples::*, host::*, negotiation::*, review::*};

fn glow() -> Entry {
    Entry::effect::<Glow>("glow")
}
fn checker() -> Entry {
    Entry::checker::<DoubledWords>("doubled-words")
}
fn package(entries: Vec<Entry>) -> Package {
    let floor = entries.iter().map(|e| e.registry_minor).max().unwrap_or(0);
    Package {
        id: "test.craft",
        digest: [1; 32],
        abi: (4, 1),
        wire_min: Version(4, floor),
        entries,
    }
}
fn route() -> Route {
    Route {
        slot: "layer",
        kind: "raster.effect",
        version: V1,
        path: Path::Graph,
        variant: Variant::Wasm,
        profile: "coverage-v1",
        features: vec![(Feature::Anim, V1)],
        depth: false,
        sinks: vec![Sink::Preview, Sink::Writer],
    }
}
fn offer() -> Offer {
    Offer {
        registry: Version(4, 0),
        known: vec![
            ("raster.effect", Path::Graph, 0),
            ("raster.effect", Path::Kernel, 0),
            ("text.checker", Path::Check, 0),
            ("asset.preset", Path::Data, 0),
        ],
        routes: vec![
            route(),
            Route {
                path: Path::Kernel,
                ..route()
            },
            Route {
                kind: "text.checker",
                path: Path::Check,
                slot: "body",
                profile: "selected-replace",
                features: vec![],
                sinks: vec![Sink::Review],
                ..route()
            },
            Route {
                kind: "asset.preset",
                path: Path::Data,
                variant: Variant::Data,
                slot: "presets",
                profile: "values",
                features: vec![],
                sinks: vec![Sink::Library],
                ..route()
            },
        ],
    }
}
fn candidate(entry: Entry) -> Candidate {
    negotiate(&package(vec![entry]), &offer()).unwrap()[0].choices[0].clone()
}
fn enabled(entry: Entry, consent: Consent) -> Installed {
    let mut installed = Installed::install(candidate(entry));
    installed.enable(consent).unwrap();
    installed
}
fn writer() -> Installed {
    enabled(checker(), Consent::SelectedReadAndPropose)
}
fn run(story: &Story, entry: &mut Installed) -> Result<Vec<Review>> {
    story.check::<DoubledWords>(entry, &())
}
fn first(story: &Story, entry: &mut Installed) -> Review {
    run(story, entry).unwrap().remove(0)
}

#[test]
fn coverage_oracle_discriminates_straight_extraction_and_max_alpha() {
    for index in 0..9 {
        let mut w = [[0.; 4]; 9];
        w[index] = [10., 0., 0., 1.];
        let expected = if index == 4 {
            [10.5, 0., 0., 1.]
        } else {
            [0.5, 0., 0., 0.5]
        };
        for p in [
            plan_sample::<Glow>(&Strength::default(), &w),
            kernel_sample::<CustomGlow>(&Strength::default(), &w),
        ] {
            assert_eq!(p, Ok(expected));
        }
        assert_eq!(
            plan_sample::<Glow>(&Strength(Unit::new(0.).unwrap()), &w),
            Ok(w[4])
        );
    }
    let mut w = [[0.; 4]; 9];
    w[4] = [0., 0., 0., 0.25];
    w[2] = [10., 0., 0., 1.];
    assert_eq!(
        plan_sample::<Glow>(&Strength::default(), &w),
        Ok([0.5, 0., 0., 0.625])
    );
    w[2] = [2., 0., 0., 0.5];
    let expected = [1. / 18., 0., 0., 0.25 + 0.75 / 18.];
    assert_eq!(plan_sample::<Glow>(&Strength::default(), &w), Ok(expected));
    assert_eq!(
        kernel_sample::<CustomGlow>(&Strength::default(), &w),
        Ok(expected)
    );
    assert_ne!(expected[0], 1.5 / 18.);
    assert_ne!(expected[3], 0.25_f32.max(expected[0]));
}

#[test]
fn emission_and_nonfinite_rejected() {
    for pixel in [
        [1., 0., 0., 0.],
        [f32::INFINITY, 0., 0., 1.],
        [0., 0., 0., 1.01],
    ] {
        assert_eq!(
            plan_sample::<Glow>(&Strength::default(), &[pixel; 9]),
            Err(Error::InvalidInput)
        );
        assert_eq!(
            kernel_sample::<CustomGlow>(&Strength::default(), &[pixel; 9]),
            Err(Error::InvalidInput)
        );
    }
    assert_eq!(Unit::new(f32::NAN), Err(Error::InvalidInput));
}

#[test]
fn mixed_package_keeps_indices_old_reader_and_known_unoffered_panel() {
    let mut panel = Entry::new("designer", "ui.panel", Path::Session);
    panel.registry_minor = 2;
    let file = package(vec![panel, glow()]);
    let mut host = offer();
    let rows = negotiate(&file, &host).unwrap();
    assert_eq!(rows[0].refused, vec![("", Error::Registry)]);
    assert!(rows[0].choices.is_empty());
    assert_eq!(rows[1].index, 1);
    let mut installed = Installed::install(rows[1].choices[0].clone());
    installed.enable(Consent::InputsOnly).unwrap();
    let placement = Placement::place(&installed).unwrap();
    let mut frame = Frame::default();
    let attempt = Attempt::new(&placement);
    let sample = attempt
        .render::<Glow>(&mut installed, &placement, &frame, &Strength::default())
        .unwrap();
    attempt
        .stage(&installed, &placement, sample, &mut frame)
        .unwrap();
    assert_eq!(frame.0, Some([0.5, 0., 0., 0.5]));
    host.registry = Version(4, 2);
    host.known.push(("ui.panel", Path::Session, 2));
    let newer = negotiate(&file, &host).unwrap();
    assert_eq!(newer[0].refused, vec![("", Error::NoSlot)]);
    assert_eq!(
        newer[1].reopen(placement.pin(), "layer"),
        Ok(rows[1].choices[0].clone())
    );
}

#[test]
fn known_history_refused_and_disabled_preset_target_stays_off() {
    let mut history = Entry::effect::<Glow>("trail");
    history.required.push((Feature::Feedback, V1));
    let rows = negotiate(
        &package(vec![
            glow(),
            Entry::kernel::<CustomGlow>("direct"),
            history,
            Entry::preset("half"),
        ]),
        &offer(),
    )
    .unwrap();
    assert_eq!(rows[0].choices[0].pin().path, Path::Graph);
    assert_eq!(rows[1].choices[0].pin().path, Path::Kernel);
    assert!(rows[2].choices.is_empty());
    assert_eq!(rows[2].refused[0].1, Error::Extension(Feature::Feedback));
    let target = Installed::install(rows[0].choices[0].clone());
    let mut preset = Installed::install(rows[3].choices[0].clone());
    preset.enable(Consent::InputsOnly).unwrap();
    assert!(preset.begin().is_err());
    assert!(matches!(Placement::place(&target), Err(Error::Denied)));
}

#[test]
fn optional_extension_cannot_erase_required_depth() {
    let mut entry = glow();
    entry.optional.push((Feature::Outputs, V1));
    let mut host = offer();
    let optional = negotiate(&package(vec![entry.clone()]), &host).unwrap()[0].choices[0].clone();
    assert_eq!(optional.missing(), &[Feature::Outputs]);
    assert_eq!(optional.clone().require_depth(), Err(Error::MissingOutput));
    entry.depth_required = true;
    let required = package(vec![entry]);
    let assert_missing = |host: &Offer| {
        let rows = negotiate(&required, host).unwrap();
        assert!(rows[0].choices.is_empty());
        assert_eq!(rows[0].refused[0].1, Error::MissingOutput);
    };
    assert_missing(&host);
    host.routes[0].features.push((Feature::Outputs, V1));
    assert_missing(&host);
    host.routes[0].depth = true;
    let rows = negotiate(&required, &host).unwrap();
    let complete = &rows[0].choices[0];
    assert_eq!(complete.validate_output(true), Ok(()));
    assert_eq!(complete.validate_output(false), Err(Error::BadOutput));
    let mut plain = glow();
    plain.optional.push((Feature::Outputs, V1));
    let file = package(vec![plain]);
    let depth = negotiate(&file, &host).unwrap()[0].choices[0]
        .clone()
        .require_depth()
        .unwrap();
    let reduced = negotiate(&file, &offer()).unwrap();
    assert_eq!(
        reduced[0].reopen(depth.pin(), "layer"),
        Err(Error::MissingPin)
    );
    assert_eq!(reduced[0].reopen(optional.pin(), "layer"), Ok(optional));
}

#[test]
fn no_splicing_variants_or_sinks() {
    let mut e = glow();
    e.variants.push(Variant::Native);
    let mut host = offer();
    host.routes = vec![
        Route {
            sinks: vec![Sink::Preview],
            ..route()
        },
        Route {
            variant: Variant::Native,
            sinks: vec![Sink::Writer],
            ..route()
        },
    ];
    let file = package(vec![e]);
    let rows = negotiate(&file, &host).unwrap();
    assert!(rows[0].choices.is_empty());
    assert_eq!(rows[0].refused.len(), 2);
    host.routes[1].sinks.push(Sink::Preview);
    let old = negotiate(&file, &host).unwrap()[0].choices[0].clone();
    host.routes[0].sinks.push(Sink::Writer);
    let rows = negotiate(&file, &host).unwrap();
    assert_eq!(rows[0].choices[0].pin().variant, Variant::Wasm);
    assert_eq!(rows[0].reopen(old.pin(), "layer"), Ok(old.clone()));
    host.routes.pop();
    assert_eq!(
        negotiate(&file, &host).unwrap()[0].reopen(old.pin(), "layer"),
        Err(Error::MissingPin)
    );
}

#[test]
fn later_transition_is_a_registry_and_offer_addition() {
    let old = package(vec![glow()]);
    let mut host = offer();
    let before = negotiate(&old, &host).unwrap();
    let mut cut = Entry::new("cut", "raster.transition", Path::Graph);
    cut.registry_minor = 1;
    let new = package(vec![cut]);
    assert_eq!(
        negotiate(&new, &host).unwrap()[0].refused[0].1,
        Error::Registry
    );
    host.registry = Version(4, 1);
    host.known.push(("raster.transition", Path::Graph, 1));
    host.routes.push(Route {
        slot: "cut",
        kind: "raster.transition",
        profile: "two-sides",
        ..route()
    });
    assert_eq!(negotiate(&old, &host).unwrap(), before);
    assert_eq!(negotiate(&new, &host).unwrap()[0].choices[0].slot(), "cut");
}

#[test]
fn exact_abi_major_and_minimum_minor() {
    let mut file = package(vec![glow()]);
    file.abi = (4, 2);
    assert_eq!(negotiate(&file, &offer()), Err(Error::Abi));
    file.abi = (4, 1);
    let mut host = offer();
    file.entries[0].version = Version(1, 1);
    for version in [V1, Version(2, 1)] {
        host.routes[0].version = version;
        assert_eq!(
            negotiate(&file, &host).unwrap()[0].refused[0].1,
            Error::Version
        );
    }
    host.routes[0].version = Version(1, 2);
    assert_eq!(negotiate(&file, &host).unwrap()[0].choices.len(), 1);
    host.routes[0].features = vec![(Feature::Anim, Version(2, 0))];
    assert_eq!(
        negotiate(&file, &host).unwrap()[0].refused[0].1,
        Error::Extension(Feature::Anim)
    );
}

#[test]
fn invalid_manifest_is_package_fatal() {
    let mut file = package(vec![glow(), glow()]);
    assert_eq!(negotiate(&file, &offer()), Err(Error::BadManifest));
    file.entries.pop();
    file.wire_min = Version(4, 1);
    assert_eq!(negotiate(&file, &offer()), Err(Error::BadManifest));
    file.wire_min = Version(4, 0);
    file.entries[0].optional.push((Feature::Anim, V1));
    assert_eq!(negotiate(&file, &offer()), Err(Error::BadManifest));
    let unknown = Entry::new("p", "ui.panel", Path::Session);
    assert_eq!(
        negotiate(&package(vec![unknown]), &offer()),
        Err(Error::BadManifest)
    );
}

#[test]
fn revoked_running_removed_and_late_results() {
    let mut entry = Installed::install(candidate(glow()));
    assert_eq!(entry.state(), State::Disabled);
    assert!(entry.begin().is_err());
    assert!(entry.revoke().is_err());
    entry.enable(Consent::InputsOnly).unwrap();
    assert!(entry.enable(Consent::InputsOnly).is_err());
    let late = entry.begin().unwrap();
    assert_eq!(entry.state(), State::Running);
    assert!(entry.begin().is_err());
    entry.revoke().unwrap();
    assert!(entry.begin().is_err());
    let mut next = package(vec![glow()]);
    next.digest = [2; 32];
    let b = entry
        .update(negotiate(&next, &offer()).unwrap()[0].choices[0].clone())
        .unwrap();
    assert_eq!(b.state(), State::Revoked);
    entry.enable(Consent::InputsOnly).unwrap();
    let fresh = entry.begin().unwrap();
    assert_eq!(entry.finish(late), Err(Error::Retired));
    assert_eq!(entry.state(), State::Running);
    entry.finish(fresh).unwrap();
    entry.disable().unwrap();
    entry.enable(Consent::InputsOnly).unwrap();
    let last = entry.begin().unwrap();
    entry.remove().unwrap();
    assert_eq!(entry.finish(last), Err(Error::Retired));
    assert!(entry.enable(Consent::InputsOnly).is_err());
    assert!(entry.update(candidate(glow())).is_err());
    assert!(entry.remove().is_err());
}

#[test]
fn update_and_missing_recovery_cannot_switch_implementation_without_review() {
    let mut a = enabled(glow(), Consent::InputsOnly);
    let mut p = Placement::place(&a).unwrap();
    let saved = p.pin().clone();
    let mut next = package(vec![Entry::kernel::<CustomGlow>("glow")]);
    next.digest = [2; 32];
    let row = &negotiate(&next, &offer()).unwrap()[0];
    let mut b = a.update(row.choices[0].clone()).unwrap();
    assert_eq!(b.state(), State::Disabled);
    b.enable(Consent::InputsOnly).unwrap();
    assert_eq!(p.resolve(&a), Ok(()));
    assert_eq!(p.resolve(&b), Err(Error::MissingPin));
    assert_eq!(row.reopen(&saved, "layer"), Err(Error::MissingPin));
    a.remove().unwrap();
    assert_eq!(p.resolve(&a), Err(Error::MissingPin));
    assert_eq!(p.pin(), &saved);
    assert!(matches!(
        p.preview_upgrade(&b, &[]),
        Err(Error::NoMigration)
    ));
    let sources = std::slice::from_ref(&saved);
    let stale = p.preview_upgrade(&b, sources).unwrap();
    b.revoke().unwrap();
    b.enable(Consent::InputsOnly).unwrap();
    assert_eq!(p.accept_upgrade(stale, &b), Err(Error::Stale));
    assert!(p.undo().is_err());
    let review = p.preview_upgrade(&b, sources).unwrap();
    let old = p.preview_upgrade(&b, sources).unwrap();
    p.accept_upgrade(review, &b).unwrap();
    assert_eq!(p.resolve(&b), Ok(()));
    assert_eq!(p.pin().path, Path::Kernel);
    p.undo().unwrap();
    assert_eq!(p.pin(), &saved);
    assert_eq!(p.accept_upgrade(old, &b), Err(Error::Stale));
    let mut restored = Installed::install(candidate(glow()));
    assert_eq!(p.resolve(&restored), Err(Error::Denied));
    restored.enable(Consent::InputsOnly).unwrap();
    assert_eq!(p.resolve(&restored), Ok(()));
    b.revoke().unwrap();
    p.redo().unwrap();
    assert_eq!(p.resolve(&b), Err(Error::Denied));
}

#[test]
fn checker_uses_byte_ranges_and_respects_both_clipped_edges() {
    let mut entry = writer();
    let story = Story::new("été été");
    let result = first(&story, &mut entry);
    assert_eq!(result.finding().evidence.bytes(), 0..11);
    assert_eq!(result.finding().fix.at.bytes(), 5..11);
    assert_eq!(result.finding().fix.with, "");
    for (input, span) in [("the theater", 0..7), ("breathe the", 4..11)] {
        let mut story = Story::new(input);
        story.select(span).unwrap();
        assert!(run(&story, &mut entry).unwrap().is_empty());
    }
    for input in ["the\tthe", "the  the", "the — the", "the the.", "a a"] {
        assert!(run(&Story::new(input), &mut entry).unwrap().is_empty());
    }
    let mut story = Story::new("😀 The the שלום שלום");
    assert!(story.select(1..4).is_err());
    assert_eq!(run(&story, &mut entry).unwrap().len(), 2);
    let mut story = Story::new("prefix The the suffix");
    story.select(6..15).unwrap();
    let reviewed = first(&story, &mut entry);
    story.accept(&entry, reviewed, |_| Ok(())).unwrap();
    assert_eq!(story.text(), "prefix The suffix");
}

#[test]
fn too_many_findings_fails_without_truncation() {
    let mut entry = writer();
    let input = vec!["the"; 129].join(" ");
    assert_eq!(run(&Story::new(&input), &mut entry).unwrap().len(), 128);
    let story = Story::new(&(input + " the"));
    assert!(matches!(run(&story, &mut entry), Err(Error::TooLarge)));
    assert_eq!(entry.state(), State::Enabled);
}

#[test]
fn acceptance_bound_to_reviewed_generation_grant_and_selection() {
    let mut entry = Installed::install(candidate(checker()));
    assert_eq!(entry.enable(Consent::SelectedRead), Err(Error::Denied));
    let mut story = Story::new("the the");
    assert!(matches!(run(&story, &mut entry), Err(Error::Denied)));
    entry.enable(Consent::SelectedReadAndPropose).unwrap();
    let review = first(&story, &mut entry);
    story.select(0..3).unwrap();
    story.select(0..7).unwrap();
    assert_eq!(story.accept(&entry, review, |_| Ok(())), Err(Error::Stale));
    let review = first(&story, &mut entry);
    entry.revoke().unwrap();
    entry.enable(Consent::SelectedReadAndPropose).unwrap();
    assert_eq!(story.accept(&entry, review, |_| Ok(())), Err(Error::Stale));
    let review = first(&story, &mut entry);
    assert_eq!(
        story.accept(&writer(), review, |_| Ok(())),
        Err(Error::Stale)
    );
    assert_eq!(story.text(), "the the");
    assert!(story.undo().is_err());
}

#[test]
fn overlapping_reviews_one_undo_and_failed_reflow() {
    let mut entry = writer();
    let mut story = Story::new("the the the");
    let denied = first(&story, &mut entry);
    assert_eq!(
        story.accept(&entry, denied, |draft| {
            assert_eq!(draft, "the the");
            Err(Error::DraftFailed)
        }),
        Err(Error::DraftFailed)
    );
    assert_eq!(story.text(), "the the the");
    assert!(story.undo().is_err());
    let mut reviews = run(&story, &mut entry).unwrap();
    assert_eq!(reviews.len(), 2);
    let across_undo = first(&story, &mut entry);
    story.accept(&entry, reviews.remove(0), |_| Ok(())).unwrap();
    assert_eq!(story.text(), "the the");
    assert_eq!(
        story.accept(&entry, reviews.remove(0), |_| Ok(())),
        Err(Error::Stale)
    );
    story.undo().unwrap();
    assert_eq!(story.text(), "the the the");
    assert_eq!(
        story.accept(&entry, across_undo, |_| Ok(())),
        Err(Error::Stale)
    );
    assert!(story.undo().is_err());
    story.protect(4..5).unwrap();
    let review = first(&story, &mut entry);
    assert_eq!(
        story.accept(&entry, review, |_| Ok(())),
        Err(Error::Protected)
    );
    assert!(story.undo().is_err());
}

#[test]
fn dependent_rows_cannot_use_an_opaque_sibling() {
    let mut panel = Entry::new("designer", "ui.panel", Path::Session);
    panel.registry_minor = 2;
    let mut dependent = glow();
    dependent.requires_entry = Some("designer");
    let mut file = package(vec![dependent, panel]);
    let rows = negotiate(&file, &offer()).unwrap();
    assert!(rows[0].choices.is_empty());
    assert!(rows[0].refused.contains(&("", Error::Dependency)));
    file.entries[1].requires_entry = Some("glow");
    assert_eq!(negotiate(&file, &offer()), Err(Error::BadManifest));
    file.entries[1].requires_entry = Some("absent");
    assert_eq!(negotiate(&file, &offer()), Err(Error::BadManifest));
}

#[derive(Default)]
struct Frame(Option<Pixel>);
impl RasterHost for Frame {
    fn window(&self) -> Result<Window> {
        let mut w = [[0.; 4]; 9];
        w[0] = [10., 0., 0., 1.];
        Ok(w)
    }
    fn stage(&mut self, pixel: Pixel) -> Result<()> {
        self.0 = Some(pixel);
        Ok(())
    }
}
#[test]
fn writer_rejects_an_earlier_placement_and_a_retired_grant() {
    let mut frame = Frame::default();
    let mut entry = enabled(glow(), Consent::InputsOnly);
    let first = Placement::place(&entry).unwrap();
    let last = Placement::place(&entry).unwrap();
    let attempt = Attempt::new(&last);
    let wrong = attempt
        .render::<Glow>(&mut entry, &first, &frame, &Strength::default())
        .unwrap();
    let strength = Strength(Unit::new(0.25).unwrap());
    let stale = attempt
        .render::<Glow>(&mut entry, &last, &frame, &strength)
        .unwrap();
    assert_eq!(
        attempt.stage(&entry, &last, wrong, &mut frame),
        Err(Error::Stale)
    );
    assert_eq!(
        Attempt::new(&last).stage(&entry, &last, stale, &mut frame),
        Err(Error::Stale)
    );
    let attempt = Attempt::new(&last);
    let revoked = attempt
        .render::<Glow>(&mut entry, &last, &frame, &strength)
        .unwrap();
    entry.revoke().unwrap();
    entry.enable(Consent::InputsOnly).unwrap();
    assert_eq!(
        attempt.stage(&entry, &last, revoked, &mut frame),
        Err(Error::Stale)
    );
    assert!(frame.0.is_none());
    let attempt = Attempt::new(&last);
    let current = attempt
        .render::<Glow>(&mut entry, &last, &frame, &strength)
        .unwrap();
    attempt.stage(&entry, &last, current, &mut frame).unwrap();
    assert_eq!(frame.0, Some([0.25, 0., 0., 0.25]));
}

#[test]
fn forged_checker_and_out_of_evidence_fix_refused() {
    struct Rogue;
    impl TextChecker for Rogue {
        type Params = ();
        fn check(_: &(), p: Paragraph<'_>) -> Result<Vec<Finding>> {
            Ok(vec![Finding {
                rule: "r",
                message_key: "m",
                evidence: p.anchor(0..3)?,
                fix: Replace {
                    at: p.anchor(4..7)?,
                    with: String::new(),
                },
            }])
        }
    }
    let story = Story::new("the the");
    assert!(matches!(
        story.check::<Rogue>(&mut writer(), &()),
        Err(Error::Denied)
    ));
    let mut e = enabled(
        Entry::checker::<Rogue>("rogue"),
        Consent::SelectedReadAndPropose,
    );
    assert!(matches!(
        story.check::<Rogue>(&mut e, &()),
        Err(Error::BadOutput)
    ));
}

#[test]
fn unknown_optional_schema_is_not_an_unoffered_feature() {
    let mut entry = glow();
    entry.optional.push((Feature::Outputs, Version(9, 0)));
    assert_eq!(
        negotiate(&package(vec![entry]), &offer()),
        Err(Error::BadManifest)
    );
}

#[test]
fn odd_tile_halo_and_untouched_output() {
    let mut pixels = [[0.; 4]; 35];
    pixels[2 * 7 + 4] = [10., 0., 0., 1.];
    let mut all = [[0.; 4]; 15];
    let p = Strength::default();
    kernel_tile::<CustomGlow>(&p, &pixels, 5, &mut all).unwrap();
    let mut separate = Vec::new();
    for (x, width) in [(0, 3), (3, 2)] {
        let input: Vec<_> = pixels
            .chunks(7)
            .flat_map(|row| row[x..x + width + 2].iter().copied())
            .collect();
        let mut out = vec![[0.; 4]; width * 3];
        kernel_tile::<CustomGlow>(&p, &input, width, &mut out).unwrap();
        separate.push(out);
    }
    for y in 0..3 {
        assert_eq!(&separate[0][3 * y..3 * y + 3], &all[5 * y..5 * y + 3]);
        assert_eq!(&separate[1][2 * y..2 * y + 2], &all[5 * y + 3..5 * y + 5]);
    }
    assert_eq!(all[7], [0.5, 0., 0., 0.5]);
    assert_eq!(
        kernel_tile::<CustomGlow>(&p, &pixels[..34], 5, &mut all),
        Err(Error::InvalidInput)
    );
    struct Short;
    impl RasterKernel for Short {
        type Params = ();
        fn run(_: &(), tile: Tile<'_>) -> Result<()> {
            tile.into_parts().2[0] = [0.; 4];
            Ok(())
        }
    }
    assert_eq!(
        kernel_tile::<Short>(&(), &pixels, 5, &mut all),
        Err(Error::BadOutput)
    );
}
