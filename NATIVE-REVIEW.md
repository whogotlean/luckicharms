# Lucki Charms native review

## Beta.3 candidate under the v4 rubric

Requested track **native-enhanced**. This is a source review and test plan. No reviewer verdict or clean gameplay receipt is claimed.

| Check | Evidence and remaining work |
| --- | --- |
| G0 | Build the public launcher from the exact tagged revision with Build-LuckiCharms.ps1. Record both the archive and extracted launcher SHA-256. The native child is generated locally. Record its hash separately. Keep all license and attribution files. |
| G1/G2 | Disclose async pipeline preparation. A pending draw can wait up to the 30 second driver limit less running job age. Timeouts and failures can still omit work. The AMD glass exclusion in render/pipelines.rs remains on RDNA2 and the Later enum variant. The RDNA3 path retains this material. The RT-off exclusion is outside the hardware RT presets. The empty structure fallback in render/structures.rs remains a risk. Report each omission category and early or unknown RT binding after world entry. Check against actual BLAS/TLAS consumers. A later build does not clear a prior miss. |
| G4 | The normal translator uses LOOP_LIMIT = 0 and emits no iteration guard. A nonzero diagnostic override is non-parity and excluded from the comparison. This changes the shader pack and may expose hangs in previously capped loops. Test a clean pack. See the dispatch audit below. |
| G3/G5 | Use the native presentation path. Check GPU fence completion before presentation. Keep raw, generated and displayed counts separate. A PresentMon CSV alone cannot establish GPU wait correctness or count omitted draws. |
| G6 | Scored entry is Play-Console.ps1 with -Console series-s or -Console series-x. Use -Preview to inspect it. Separate data and cache directories, 1920x1080 or 3840x2160 output, title scaling, hardware RT, 60 cap, desired FPS 60, sync interval 1, FG off. Confirm actual internal sizes in captures. An output setting alone does not verify them. |

### Dispatch audit for title 1.0.2.1

At the hooked direct mesh entry RVA 0x555e640, the title saves EDX at +0x555e64f and restores it at +0x555e77b. It sets R8D and R9D to one at +0x555e77d and +0x555e783 before the call through slot +0x408 at +0x555e799. The count,1,1 call in native render/recorder.rs matches this specific caller. This is not evidence of general direct mesh support for variable Y/Z. Recheck for other entry points or versions. Compute carries XYZ and indirect mesh and compute use 12-byte GPU argument records with ExecuteIndirect.

### Receipt checklist

Use a separate fresh package directory per console. Record the exact command, source revision, hashes, GPU and driver, applied settings, effective dimensions and cache state. For each console capture first use and then repeat the same route with the same package and warm cache. Record any persistent driver caches. Keep initialization and steady play distinct. Retain raw frame traces, native counters at both ends and the reviewer capture output. Investigate any omissions, incomplete RT bindings, crashes or missing counters. Do not score an incomplete capture as zero violations. No game data or saves belong in a receipt.

### Performance evidence from the previous build

Between 16:05:21.058 and 16:08:07.705 UTC on Dec 29, the recorded counters advanced by 46,741,167 indirect calls and 98,347,247 table updates. The 78 additional omissions were classified as engine null pipelines. No additional compiler wait omissions appeared in that interval. This sample gives no evidence of an FPS gain from a longer wait.

The new code resolves short indirect arguments with one first-page lookup, retains boundary checks, and packs descriptor cells into 24 bytes. It reuses known pipeline handles and reads progress from counters. Profile labels now separate FSR and DLSS lists from other auxiliary GPU lists. These include related copies. One prior slow sample spent 30.69 ms on graphics in 33.69 ms, with 1.723 ms in the combined auxiliary bucket. That bucket cannot be assigned entirely to scaling. Compare frame times above 33.33 ms, hitches, missing work and visual output before adopting changes.

### Opt-in RT sizing experiment

Inspired by [Tequila 6c821b9a6](https://github.com/recompdev/tequila/commit/6c821b9a6). Set SUSPECT_NATIVE_RT_SIZE_CACHE to verify for driver comparisons, 1 for reuse, or leave unset for the original path. Verification always returns the driver's answer and stops caching on a mismatch. Reuse mode skips the driver on exact hits. Each device has 1,024 slots. Contended slots and descriptions over 32 geometries use the driver. No build, update, trace, or geometry is removed.

The native debug subset passed 40 tests. Six pack-dependent tests were ignored. D3D12 returned matching result, scratch and update sizes across 256 synthetic descriptions repeated in each mode. The repeated inputs intentionally create hits. They cannot predict driving hit rate. For a future comparison, check the RT size cache counters in verify mode first. Compare off against 1 on matching routes at identical settings, tracking native frame times above 33.33 ms and inspecting geometry. This does not establish G2 coverage.

## Historical baseline

Review baseline 1178e08, Windows native. This is engineering evidence for re-testing. Only actiVIty can award a pass. New presets, counters, argument range changes and test requirements belong to this branch, not beta.1.

## Which path ships?

apps/suspect/src/main.rs:393 calls native::start. apps/suspect/src/native.rs:6-11 describes local preparation and the render pack. native/apps/game/Cargo.toml links suspect-pc. Short renderer paths below are relative to native/crates/suspect-pc/src/render. The shader translator used to prepare the pack still matters even though live submission is native.

| Gate | Evidence and remaining risk |
| --- | --- |
| G0 | Keep GPL, CREDITS, NOTICE and third-party notices. SHA-256 below identifies the checked beta.1 download only. A match identifies bytes, not a reproducible source build. |
| G1a | recorder.rs:1543-1572 and programs.rs:182-230 use a dedicated masked variant for ordinary masked draws. A zero mask covers no pixels. The optional raw RR variant is created for compute shaders only (programs.rs:165). Failed, late or missing programs can still omit work. start.rs:44,122,207,242 gives a five-second default pipeline wait and advances the watchdog during waits. The separate crates/suspect-gpu/src/pipeline/make.rs:750 defines a 500 ms budget. |
| G1a glass | pipelines.rs:924-931,1413 excludes cad3ecfdcdcf2a7d on RDNA2 and Later, while RDNA3 retains it. light.rs:59-66 also excludes a glass pass without rays. These are real limitations. Keep the driver safeguard until a replacement is validated on affected cards. |
| G1b | start.rs:111 opens the render pack and optionally accepts PC_RENDER_SWAP. The comparison script removes that override from the child environment. |
| G2 | structures.rs:142-162 uses a miss-only structure when the named one has no build. structures_tests.rs:158 onward checks misses and subsequent hits, including the AMD workaround path. An early reference can still lose a visible hit. This binding path does not discard an entire dispatch. |
| G3 | crates/suspect-gpu/src/queue.rs:584 contains drain_held(true). Native presents through screen.rs:962. Please identify any call chain from this executable to that drain. Native still has GPU synchronization. |
| G4 | hooks.rs:235 takes one direct count, so direct mesh is X,1,1. Lines 238 and 241 issue indirect kind 3. recorder.rs:283-286,1315-1339 uses a dispatch-mesh signature and ExecuteIndirect. This branch requests 16/20/12/12 bytes for draw/indexed/compute/mesh respectively and shares these sizes with crash capture. Counters separate issued calls, missing mappings and null pipeline inputs. Beta 2 checks the full record before diagnostic copies and dispatch. Issued calls alone cannot establish correct pixels. |
| G4 loops | crates/suspect-shader/src/emit/lower.rs:16769-16785 applies 128/256/4096 limits to guarded loops. The source records device loss at larger limits. counted.rs describes exemptions. Still open. Identify affected shaders and validate termination before relaxing a limit. |
| G5 | Comparison disables frame generation and frame warp. The normal menu stays configurable. No change to the original conditional verdict. |
| G6 | Play-Console.ps1 explicitly chooses Series X 3840x2160 or S 1920x1080, 16:9, 30 cap, 100% population and distance, full textures, hardware rays and no host upscaler or generated frames. apps/suspect/src/native.rs:190-202 forwards the console. crates/suspect-hle/src/settings/tools.rs:817 honors the resolution override. These are proposed output profiles, not proof of exact console internal resolution. Other settings can still be inherited. Use a clean profile and confirm actual output, RT support and reviewer requirements before scoring. |

## Reproduce

From the native directory in PowerShell, run the following with a DXR-capable device and shader compiler. The flag makes a missing DXR scene fail instead of silently returning. The AMD variant exercises a software branch on the same device.

~~~powershell
$env:LUCKI_REQUIRE_DXR_TESTS='1'
cargo test --locked -p suspect-pc --lib -- the_engine_is_told lucki_ the_quad_mask some_of_amds_cards rays_hit_what_the_engine_described the_last_good_value_counts a_list_says_how_long --test-threads=1 --nocapture
~~~

The command above passed 12 tests. Adding the_titles_own_memory_is_seen_from_both_sides and draws_of_every_kind_make_the_picture_they_should passed 14 total, including GPU readback of a 12-byte record at a mapping boundary. Both comparison previews passed in Windows PowerShell and PowerShell 7. Preview and parser tests do not exercise the packaged launch. Next capture both presets on the same route, check output and compare glass, masked pixels, early RT references and mesh counters. Report slow frames and omissions even if averages improve.

## Bedrock comparison

[Bedrock depth bias](https://github.com/sanzaru-js/Bedrock/blob/420813ba6/crates/larp-gpu/src/pipeline/d16_bias.rs) converts a 16-bit integer step to a 24-bit step. Native formats.rs:53 uses D32_FLOAT_S8X24_UINT for 118. A read-only scan of the existing local created and drawn pipeline caches found 994 and 270 records respectively with format 118, all with zero constant DepthBias in rasterizer subobject 10. The two sets may overlap. Multiplying those zeros cannot change the result. This says nothing about slope bias or uncached draws.

[Bedrock pipeline creation](https://github.com/sanzaru-js/Bedrock/blob/420813ba6/crates/larp-gpu/src/pipeline/make.rs) also waits for pipeline readiness. Native already waits by default. Bedrock's reported 1.67 ms flight gain from changing frame synchronization is not a measurement of Native. No third-party code or binaries were imported.

## Checked beta.1 SHA-256

~~~text
21b3cb8a516cc386d61c94d5697fc40b29aa66db8f8c55a425457915cba7cc7f  luckicharms.exe
c7f463d40f209b55f8f050b92a9b0586d09edadb0f3a36e82f8e9af08df50581  LuckiCharms-0.1.0-beta.1-win64.zip
~~~
