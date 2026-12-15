### VAL · filmcraft 9a5b06ca4b9f apps/filmcraft-web/src/host.rs 

```rust
182     pub fn flush(&self, ctx: &egui::Context, session: &Session) {
183         let Some(host) = craft::host::Host::try_of_ctx(ctx) else { return };
184         let written = std::mem::take(&mut *self.written.borrow_mut());
190             let Some(bytes) = crate::fs::mem_bytes(&path) else {
202             match host.files().write(std::path::Path::new(&path), &bytes, intent) {
```

### VAL · filmcraft 9a5b06ca4b9f crates/engine/src/proxies.rs 

```rust
761         let output = reserve_unique_path(&proxy_dir(&path, dest.as_deref()), &stem, "_Proxy", pr.extension, &taken)?;
883                 let output = reserve_unique_path(&dir, &stem, "", pr.extension, &taken)?;
```

### STORE · photocraft f488dbacd4bb crates/engine-core/src/cmd/smart_cmds/placing.rs 

```rust
343     let bytes = encode_source(&sub)?;
344     // The encoded native document is non-SVG; match the classified render/bounds path.
345     cache_put(
```

### STORE · effectcraft 212e73e0a0af crates/engine/src/session/edit.rs 

```rust
60         // Layer styles: one Global Light per comp, whichever layer edited it.
61         effectcraft_project::styles::sync_global_light(&before, &mut p);
62         // Essential Properties of precomp layers follow their comps' Essential Graphics.
63         effectcraft_project::essential::sync_project(&before, &mut p);
```

### STORE · photocraft f488dbacd4bb crates/engine-core/src/session/execute.rs 

```rust
334     pub(crate) fn edit_with<R>(&mut self, label: &str, record: bool, f: impl FnOnce(&mut Document, &mut Option<LayerId>) -> Result<R>) -> Result<R> {
335         if record {
336             crate::actions_cmds::before_action_edit(self);
337         }
338         // Every mutation path (linked-file refresh, transform, place) re-renders smart objects
```

### SOUND · effectcraft 212e73e0a0af crates/render/src/audio.rs 

```rust
43 const MAX_PREROLL_SECONDS: f64 = 30.0;
252             LayerSource::Comp { item } => {
253                 if self.project.comp_contains(*item, self.comp_id) {
254                     return None;
255                 }
256                 let mut sub = vec![0.0f32; src_n * 2];
257                 mix_into(&AudioSources { project: self.project, footage: self.footage, expr: self.expr, rate }, *item, from, &mut sub, self.depth + 1);
258                 sub
259             }
293     fn layer_audio(&self, l: &Layer, i0: i64, n: usize) -> Vec<f32> {
294         let t = sample_tick(i0, self.rate);
295         let fx: Vec<(&str, &effectcraft_project::PropGroup, Params)> = audio_effect_groups(l).map(|(id, g)| (id, g, self.params(l, g, t))).collect();
296         if fx.is_empty() {
297             return self.layer_raw(l, i0, n, false);
298         }
299         let reversed = plays_backwards(l);
300         let pre_s: f64 = fx.iter().map(|(id, _, p)| audio_fx::preroll(id, p)).sum::<f64>().clamp(0.0, MAX_PREROLL_SECONDS);
301         let pre = (pre_s * self.rate as f64).ceil() as usize;
302         let b0 = i0 - pre as i64;
303         let mut buf = self.layer_raw(l, b0, n + pre, reversed);
304         let start = fx_clock(l, sample_tick(b0, self.rate));
305         for (id, g, p) in &fx {
306             if audio_fx::per_sample(id) && animated(g) {
307                 self.process_stepped(l, id, g, &mut buf, b0);
308             } else {
309                 audio_fx::process(id, p, &mut buf, self.rate, start);
310             }
311         }
312         buf.drain(..pre * 2);
313         buf
```

### SOUND · filmcraft 9a5b06ca4b9f crates/engine/src/mixer.rs 

```rust
865     if n >= pm::MAX_INSERTS {
866         return Err(bad("mixer.addInsert", format!("all {} effect slots are in use", pm::MAX_INSERTS)));
```

### FIRST · photocraft f488dbacd4bb crates/engine-core/src/cmd/color_cmds.rs 

```rust
442     /// The working profile of a mode from Color Settings (the built-in default when the
443     /// setting does not resolve or cannot be both an RGB source and editing destination).
444     pub fn working(&self, mode: ColorMode) -> Arc<Profile> {
445         let space = mode_space(mode);
446         self.settings
447             .working_spec(space)
448             .and_then(|spec| resolve_profile(spec, None, Some(mode)).ok())
449             .filter(|p| {
450                 p.color_space == space
451                     && (space != ColorSpace::Rgb || (p.pcs_to_device(self.settings.intent()).is_ok() && p.device_to_pcs(self.settings.intent()).is_ok()))
452             })
453             .unwrap_or_else(|| working_profile(mode))
1834     s.edit("Convert to Profile", |doc, active| {
1870             profile_dither::convert(doc, &untagged, &dst, intent, bpc)
1871         } else {
1872             convert_document_from(doc, &untagged, &dst, intent, bpc)
1873         }
1874     })?;
1875     let d = &s.active().ok_or(EngineError::NoDocument)?.doc;
1876     Ok(json!({ "profile": dst.description, "mode": format!("{:?}", d.mode), "intent": intent.id(), "bpc": bpc, "converted": true }))
2052     if next != s.color().settings {
2053         photocraft_compose::psblend::set_text_gamma(next.text_gamma());
2054         photocraft_compose::multichannel::set_spot_dot_gain(next.spot_dot_gain);
2055         s.color_mut().settings = next;
2056         // Persisted with the preferences.
2057         s.prefs.edit(|_| ());
2058     }
```

### FC · filmcraft 9a5b06ca4b9f crates/export/src/job.rs 

```rust
130             let frame = pipe.frame(fi, sources);
131             if filmcraft_media::pending::take() {
132                 pending.store(true, Ordering::Relaxed);
133             }
134             if let Some(prepare) = prepare {
135                 let index = u64::try_from(fi - f0).unwrap_or(u64::MAX);
136                 prepare(&EncoderFrame { width: pipe.w, height: pipe.h, rgba: &frame.0, hdr: pipe.float_frames.then_some(frame.1.as_slice()), index });
137             }
613             self.venc = make_venc(&self.settings, self.pipe.w, self.pipe.h, self.pipe.rate)?.0;
```

### FC · filmcraft 9a5b06ca4b9f crates/export/src/encoders.rs 

```rust
452         match ready.filter(|(y, u, v)| y.len() == w * h && u.len() == chroma && v.len() == chroma) {
453             Some((y, u, v)) => (self.y, self.u, self.v) = (y, u, v),
555                 Box::new(H264Encoder { enc, w, h, rate, y, u, v, y16, u16, v16, signal: s.signal, ready: Default::default() }) as Box<dyn VideoEncoder>
```

### PC · photocraft f488dbacd4bb crates/format/src/atomic.rs 

```rust
576     let swap = || {
577         check()?;
578         #[cfg(windows)]
579         if validate.is_some() {
580             // A new guarded name must stay empty until the move. This also
581             // rejects a file that appeared after the last ownership check.
582             let (Some(temp_name), Some(target_name)) = (tmp.to_str(), target.to_str()) else {
583                 return Err(io::Error::new(io::ErrorKind::InvalidInput, "save path is not Unicode"));
584             };
585             return winsafe::MoveFileEx(temp_name, Some(target_name), winsafe::co::MOVEFILE::default())
586                 .map_err(|error| io::Error::from_raw_os_error(error.raw() as i32));
587         }
588         if replacing { fs.replace_existing(&tmp, &target) } else { fs.rename(&tmp, &target) }
589     };
590     if let Err(e) = retry_rename(retry, swap) {
591         let _ = fs.remove(&tmp);
```

### PC · photocraft f488dbacd4bb crates/automation/src/workspace.rs 

```rust
249         let renamed = written.and_then(|()| photocraft_format::atomic::retry_rename(RenameRetry::platform(), || rename_in(root, &tmp, &relative)));
```

### FOOT · filmcraft 9a5b06ca4b9f crates/format/src/lib.rs 

```rust
9 //! - **Versioning.** [`SCHEMA_VERSION`] is the version this build writes. Older files are upgraded on
10 //!   load by a chain of single-step migrations ([`MIGRATIONS`]: v1→v2, v2→v3, …) operating on the
11 //!   JSON document, so every historical shape only needs one small function. Newer files are refused
12 //!   with [`FormatError::TooNew`] instead of being half-read (and later overwritten with data loss).
86     pub fn migrated(&self) -> bool {
87         self.schema_version < SCHEMA_VERSION
88     }
```

### FOOT · filmcraft 9a5b06ca4b9f crates/format/src/project_folder/editor.rs 

```rust
727     let out = EnvelopeOut { format: FORMAT_ID, schema_version: SCHEMA_VERSION, generator: crate::generator(), project: metadata, view: Some(view) };
```

### FOUND · filmcraft 9a5b06ca4b9f crates/format/src/project_folder/overlay.rs 

```rust
13     if old == new {
14         return raw.clone();
15     }
16     match (raw, old, new) {
17         (Value::Object(raw), Value::Object(old), Value::Object(new)) => Value::Object(merge_fields(raw, old, new)),
18         (Value::Array(raw), Value::Array(old), Value::Array(new)) => match (by_id(raw), by_id(old)) {
19             (Some(raw), Some(old)) => Value::Array(new.iter().map(|v| merge_element(&raw, &old, v)).collect()),
20             _ => Value::Array(new.clone()),
```

### FOUND · filmcraft 9a5b06ca4b9f crates/project/src/effect.rs 

```rust
129 #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
130 pub struct EffectInstance {
131     pub effect: String,
132     pub enabled: bool,
133     pub params: BTreeMap<String, Param>,
134     #[serde(default, skip_serializing_if = "Vec::is_empty")]
135     pub masks: Vec<Mask>,
```

### REL · effectcraft 212e73e0a0af crates/export/src/out.rs 

```rust
24                 std::fs::create_dir_all(dir).map_err(io)?;
25             }
26             Ok(Out::File(BufWriter::new(std::fs::File::create(path).map_err(io)?)))
27         }
```

### REL · effectcraft 212e73e0a0af crates/export/src/lib.rs 

```rust
388         let ks: Vec<u64> = (i..end).filter(|k| !(cx.settings.skip_existing && cx.frame_exists(&sequence_path(cx.path, f0 + *k as i64)))).collect();
389         let written: Vec<Result<u64>> = cx
390             .frames(comp, ks, |k, img| {
```

### RASTER · photocraft f488dbacd4bb crates/engine-core/src/cmd/file_cmds/save.rs 

```rust
265 pub(crate) fn encode(doc: &Document, path: &str, save: impl Into<SaveOpts>) -> Result<(Vec<u8>, Vec<String>)> {
266     crate::allocation::checkpoint("saving document")?;
267     let save = save.into();
268     let mut opts = photocraft_io::ExportOptions {
```

### RASTER · photocraft f488dbacd4bb crates/engine-core/src/cmd/file_cmds/batch_run.rs 

```rust
518             let (bytes, warnings) = encode(&d.doc, out, save)?;
519             let actual = save_unique_output(out, &bytes)?;
583     ctx.batch_before_write()?;
```

### RASTER · filmcraft 9a5b06ca4b9f crates/export/src/pipeline.rs 

```rust
297         if self.rgba8_direct
298             && let Some(pool) = pool
299         {
300             // Nothing is done to this export's picture after rendering: the renderer hands over
315                 }
316                 return (rgba, Vec::new());
317             }
```

### EC · effectcraft 212e73e0a0af crates/export/src/lib.rs 

```rust
388         let ks: Vec<u64> = (i..end).filter(|k| !(cx.settings.skip_existing && cx.frame_exists(&sequence_path(cx.path, f0 + *k as i64)))).collect();
389         let written: Vec<Result<u64>> = cx
390             .frames(comp, ks, |k, img| {
```

### EC · effectcraft 212e73e0a0af crates/render/src/fx_host.rs 

```rust
60 pub(crate) const MAX_FX_DEPTH: usize = 8;
72         if (other.id == self.layer.id && masks_and_effects) || self.r.depth > MAX_FX_DEPTH {
73             return None;
74         }
```

### EC · effectcraft 212e73e0a0af crates/render/src/pipeline.rs 

```rust
193             depth: 0,
332             depth: self.depth + 1,
441             Renderer { opts: self.nested_opts(), depth: self.depth + 1, outer, opacity_mul: opacity, collapse3d: Some(c3), through, through_lost, ..*self },
```

### EDIT-R · photocraft f488dbacd4bb crates/raster/src/lib.rs 

```rust
29 pub fn tile_storage_bytes(rect: Rect, fmt: &PixelFormat) -> u64 {
30     stored_tiles_bytes(rect.tile_count(), fmt)
31 }
32 
33 /// The bytes `tiles` whole tiles take in `fmt`.
34 pub fn stored_tiles_bytes(tiles: u64, fmt: &PixelFormat) -> u64 {
35     tiles.saturating_mul((TILE_SIZE as u64).pow(2)).saturating_mul(fmt.bytes_per_pixel() as u64)
```

### EDIT-R · effectcraft 212e73e0a0af crates/engine/src/history.rs 

```rust
283     pub fn goto_history(&mut self, id: &str) -> bool {
284         let a = Arena::build(&self.history, &self.project);
285         let Some(target) = a.state.iter().position(|s| state_id(s) == id) else { return false };
286         if target == a.current {
287             return true;
288         }
354         let k = new_line.iter().position(|&i| i == target).unwrap_or(0);
355         let undo: Vec<(String, Arc<Project>)> = (0..k).map(|i| (a.label[new_line[i + 1]].clone(), a.state[new_line[i]].clone())).collect();
356         let redo: Vec<(String, Arc<Project>)> = new_line[k + 1..].iter().rev().map(|&i| (a.label[i].clone(), a.state[i].clone())).collect();
357         let edited = crate::commands::text_edit::active_editor_snapshot(self);
358         let probe = crate::commands::kept_crypto_probe(self);
359         let cur = std::mem::replace(&mut self.project, a.state[target].clone());
360         self.keep_view_settings(&cur);
```

### PEER-R · filmcraft 9a5b06ca4b9f crates/render/src/vfx/color.rs 

```rust
267     let Some(env) = cx.env else { return };
268     let Some(matte) = env.track(idx - 1) else { return };
269     apply_matte(img, &matte, &env.layer_to_output(), chv(e, "composite") == 1, bv(e, "reverse"));
270 }
```

### GEN-R · photocraft f488dbacd4bb crates/engine-core/src/cmd/edit_cmds.rs 

```rust
708     let canvas = d.doc.bounds();
709     let fmt = d.doc.pixel_format();
710     let shift = board_shift(&clip, &d.doc, d.active_layer, p, true);
711     let board = shift.map(|(_, _, b)| b);
712     let selection = if !in_place && mode.is_none() && clip.layers.is_none() && clip.svg.is_none() {
713         d.doc.selection.as_ref().map(Surface::content_bounds).filter(|bounds| !bounds.is_empty())
725     let surf = if moved.format() == target { moved } else { moved.convert(target) };
726     let id = s.edit("Paste", |doc, active| {
727         let mut l = Layer::raster(doc.next_layer_name("Layer"), target);
728         *crate::pixels_mut(&mut l)? = surf;
729         let id = crate::layer_place::insert_new(doc, *active, l, crate::layer_place::Place::AutoEditable);
```

### SIG-R · effectcraft 212e73e0a0af crates/project/src/settings.rs 

```rust
246 
247 impl ProjectSettings {
248     /// Working Gamma is 2.4 (anything else reads as 2.2).
249     pub fn working_gamma_24(&self) -> bool {
250         (self.working_gamma - 2.4).abs() < 0.05
251     }
252 }
```

### OWNER · photocraft f488dbacd4bb crates/engine-core/src/cmd/extra_cmds.rs 

```rust
1077             let r = s.edit("Rasterize Smart Object", |doc, _| {
1078                 let snapshot = doc.clone();
1079                 let mut snap = doc.layer(id).cloned().ok_or(EngineError::NoLayer(id))?;
1080                 if matches!(snap.content, LayerContent::Smart(ref sm) if sm.cache.is_none()) {
1081                     let _ = crate::smart_cmds::refresh_layer(&snapshot, &mut snap);
1082                 }
1083                 let fmt = snapshot.pixel_format();
1084                 let surface = match &mut snap.content {
1085                     LayerContent::Smart(sm) => match sm.cache.take() {
1086                         Some(c) => c,
1094                 l.psd_blocks.retain(|(k, _)| k != b"SoLd" && k != b"SoLE" && k != b"PlLd");
```

### SURFACE · photocraft f488dbacd4bb crates/raster/src/lib.rs 

```rust
490             SampleType::U8 => {
491                 for (d, v) in dst.iter_mut().zip(src) {
492                     *d = (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
493                 }
494             }
495             SampleType::U16 => {
496                 for (d, v) in dst.as_chunks_mut::<2>().0.iter_mut().zip(src) {
497                     let q = (v.clamp(0.0, 1.0) * 65535.0 + 0.5) as u16;
498                     d.copy_from_slice(&q.to_ne_bytes());
499                 }
```

