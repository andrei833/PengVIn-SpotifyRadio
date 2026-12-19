# Validation results and remaining manual coverage

## Screen-sharing audio regression — 2026-12-19

All seven Linux CTest targets passed. The application-capture regression fails
against the previous audio backend at `screen sharing preserves in-game Spotify`.
The fixed backend preserves host PCM output while disconnecting direct Spotify
captures, leaving the game capture and its output route intact. Coverage includes
three sharing sessions, name and serial targets, game volume and pause controls,
normal shutdown, modern and legacy manual retargeting, SIGKILL recovery, and
expired capture endpoints. Restored captures regain Spotify's desktop volume.

These tests run fully headlessly with private PipeWire, policy-only WirePlumber
and D-Bus services. Generated audio is consumed in memory; no physical audio
devices, production Spotify session, game saves or achievement files are used.
Live Discord/desktop-portal sharing with the running game remains unverified.

## Secret-station regression — 2026-12-19

All seven Linux CTest targets passed, including 21 Rust adapter tests. The new
secret-unlock regression fails against the pre-fix registration code. Coverage
includes moved stations, unlocked silent templates, rebuilt/replaced registries,
the eight-allocation limit, live-table cleanup, write rollback and expanded wheels.

The supplied save was tested with installed PengVIn `79daa3a3` in headless
gamescope at 1280×720, with a private D-Bus/PipeWire session and Bubblewrap's
read-only host filesystem. Separate XDG directories held saves and achievements.
The game reached playable state with 23 existing unlocked stations (WKTT at slot
21), then 24 including Spotify at slot 23. Loading the other supplied save moved
Spotify to slot 22 and back to 23 as the unlocked count changed from 23 to 24;
registration remained active. Full registry replacement is covered by mocked
tests. The main achievement and configuration files retained their original
SHA-256 hashes, although the sandbox itself unlocked achievements. No production
Spotify session was connected during this test.

## Earlier validation

Main source checked: PengVIn `09d251cff52d798a21e78d4de49a16831adef5f5`,
title 1.0.2.1 (timestamp 1794606036, image size 0x0B06D000), Linux x86-64.
The package uses the ABI 2.5 prefix supported by main's ABI 2.6 loader.

The user requested headless gamescope verification. The title was run at
1280×720 with copied saves and a private D-Bus mock Spotify session on 2026-12-15.
The Spotify tile rendered in the native carousel with artwork and track text;
missing metadata restored the Spotify logo. Production Spotify audio was not
used in that visual test. Desktop/audio behavior is covered by the isolated
PipeWire regression suite; the broader manual checklist below remains pending.

All seven CTest targets passed on 2026-12-15. The launcher packaged-mod toggle's
eight tests and quick build also passed. Automated coverage:

- Station insertion preserves all unlocked broadcasts, including WKTT and secret
  stations; failed publication rolls back. Shutdown removes only the owned
  Spotify pointer from the live table, preserving later unlocks and sorting.
- The host PCM API receives processed Spotify; its desktop sink stays silent.
- Paused Spotify starts on vehicle entry; exit pauses/mutes; reentry resumes;
  explicit pause survives the title pause menu.
- Switching from Spotify to stock radio pauses once through MPRIS and silences
  captured audio; returning resumes the owned pause. Policy tests also cover
  failed/pending commands, initial stock selection and replacement players.
- Chromium cache fixtures cover exact and alternate-size album keys, native and
  Flatpak locations, malformed/truncated entries and stale-art invalidation.
  A real Spotify cached WebP loaded in a network-isolated `unshare -rn` probe.
- PengVIn's `pengvin-vk` image dependency now enables WebP. Its new memory-image
  regression test checks decoded pixels and rejects truncated input; the test
  and the PengVIn quick build passed. This host change is required for cached
  Spotify WebP covers (the previous build decoded PNG/JPEG only).

The follow-up headless run reproduced the WebP fallback in the old host build.
After earlier namespace-startup and loading failures, a subsequent headless run
on 2026-12-15 verified the real cached Spotify WebP cover in the native carousel.
- Private D-Bus/PipeWire tests cover metadata, controls, manual routing, crash
  recovery, process ownership and server restart.
- The Rust adapter checks ABI bounds and host-stream lifetime/queue flushing.
- Radio-off detuning clears Spotify's previously injected track text on the
  first switch. The regression test reproduces the stale text before the fix,
  preserves newer native metadata, and refuses to clear replacement widgets.
  The native station label (including the generic radio-off label) is saved
  before substitution and restored on detune; native updates during carousel
  animation replace that saved value so an older station name cannot return.
  Headless gamescope verification with the radio off confirmed the first switch
  from Spotify to Afrobank FM and Worldwide FM leaves their correct station
  names with no Spotify track text; returning restores the Spotify preview.
  The 12 adapter tests, core ABI check, and strict Clippy check passed.

The radio-off UI now shows `Spotify` / `OFF` and the default Spotify logo.
Power gates both metadata and artwork independently of MPRIS snapshot success;
a cached cover cannot appear while off. Focused adapter regressions cover
on/off transitions, unchanged artwork revisions, unavailable snapshots and the
first detune to stock stations.

A subsequent requested headless gamescope run on 2026-12-15 found that cleanup
also erased the shared `OFF` song line on the first detune. Cleanup now preserves
that shared state while still removing Spotify track data. The updated adapter
regression, core ABI test and strict Clippy check pass. Visual checks with copied
saves and private mock MPRIS verified:

- Spotify shows its logo and `Spotify` / `OFF` with radio power off, including
  after previously displaying a cached album cover and track metadata.
- First switches in both directions to Afrobank FM and Worldwide FM retain
  their station name, native logo and `OFF` line. Returning restores Spotify.
- With power on, Spotify shows the cached cover and `Test track - Test artist`;
  both neighboring stations show their own songs and artists after detuning.
- Power toggled on either Spotify or a stock station is reflected correctly
  when returning to Spotify, without carrying track text across stations.

Screenshots from this run are in `/tmp/spotify-wheel-test/fixed-*.png`.
This verifies the wheel display; the headless run uses mock Spotify and muted
game audio, so it does not constitute a new desktop audio listening test.

The subsequent real-Spotify recording exposed native PipeWire streams that
publish their process identity only on their owning client. The mod now uses
that client's server-authenticated PID when the stream has no process ID,
retaining per-stream identity for bridges such as PulseAudio. The isolated audio
regression verifies capture without a node PID, rejection without an MPRIS owner,
and exclusive delivery through game output. All seven CTest targets pass.

The 103-second real desktop session recording is
`build/recordings/spotify-real-session-demo.mp4` in the source checkout. Its audio
comes only from PengVIn's output, captured together with gamescope video. The
PipeWire graph confirmed Spotify had only two stereo links to the mod's private
capture sink, with PengVIn feeding the recording sink. Sixteen recorded MPRIS
state checks matched radio power, station changes, and vehicle exit. The video
shows both neighboring stations on and off, Spotify's artwork/metadata changing
back to its default logo and `OFF`, and vehicle exit pausing Spotify. Game output
remains present after exit. The soundtrack was checked for nonzero levels and
clipping; the reviewing model could inspect frames but could not listen to audio.

The Linux mod no longer reads, imports, creates or ships an INI. The input
bindings are fixed; legacy saved `volume` overrides are ignored. Regression
coverage checks X=previous/B=next, rejects track changes outside the switcher,
and measures PCM attenuation and silence as the native volume changes.

The title's stock radio uses category 1 of `0x53a58c0` (callers `0x317c8e`
and `0x50e59b8`). The settings callback `0x57f9a20` copies the radio slider to
`0x9f15e98` and the master slider to `0x9f15eac`. Both range from 0 to 10;
the native gain is `radio * 0.01 * master`. The adapter validates those code
contracts and reads the same cached values each tick. Tests cover every slider
combination, invalid values and unreadable memory.

Live slider verification on 2026-12-15 was blocked: the headless title repeatedly
hit its GPU-wait watchdog during world loading, including with shader rewrites
disabled. The isolated audio tests verify the new gain path, but the native
slider still needs a live check after that host rendering issue is resolved.

The subsequent real-Spotify headless run on 2026-12-15 loaded successfully and
verified the volume correction. Spotify's effective PipeWire gain is held at
unity while captured, without changing its stored client-slider value; the
original limits are restored on shutdown and journal recovery. Automated audio
tests cover slider changes including zero, exclusive game output, restoration
and crash recovery. All seven CTest targets passed; the added crash-volume
recovery assertion also passed in a subsequent focused audio-suite run.

At unchanged native radio/master settings, ten-second game-output captures
measured Spotify at -22.5 LUFS (client full), -23.1 LUFS (client zero) and
-23.1 LUFS (client 20%). Stock Afrobank, Country and Worldwide captures measured
-23.4, -22.0 and -21.7 LUFS. Spotify captures replayed the same track segment;
stock broadcasts contain different programmes. These are calibration samples,
not a guarantee of identical loudness for every song. No capture clipped.
The Linux normalization target is applied before the native volume gain.

Record the PengVIn revision, GPU/driver, desktop (Wayland/X11), PipeWire and
WirePlumber versions, output device, and package SHA-256 with the results.
For manual desktop acceptance, run the title using `pengvin run`.
Keep before/after images of visible wheel changes and the mod log.

- [ ] Start Spotify desktop playing a track. Launch with the package enabled.
      Confirm initialization succeeds while a stock station is selected.
      Confirm one more unlocked broadcast station than the save originally had
      (23 on a baseline save), including original WKTT and the separate
      Spotify Radio station. Select Spotify Radio. Only PengVIn's audio output
      should carry Spotify; other applications keep their existing outputs.
- [ ] Open the wheel. Verify the Spotify Radio label, title, artist, long UTF-8
      metadata, and live refresh after track changes without closing the wheel.
      Switch to another station: its label and metadata must remain untouched.
- [ ] With the wheel open, test J/L and X/B (Square/Circle) once per press.
      Outside the wheel, those keys must not change tracks. Test Ctrl+Alt+K
      for play/pause and the game audio settings for volume. Change focus: queued controls must not execute.
- [ ] Enter/exit multiple vehicles. Verify interior stereo,
      vehicle-exit pausing/muting and playback on reentry, engine/radio power-off,
      retuning, dialogue/cinematic ducking, and
      switching back to a stock station. WKTT must retain its stock audio.
- [ ] On foot, exercise native headphone selection and Ctrl+Shift+H fallback.
      Detune, power off, enter a vehicle, and return on foot; no stale receiver
      may remain audible.
- [ ] Exercise native portable-speaker selection and Ctrl+Shift+P fallback.
      Test placement, moving away, Low/Medium/Loud, on/off prompts, and controller
      power. Check both supported English and Spanish prompt parsing if available.
- [ ] Open pause and map screens while Spotify is playing. Audio must mute
      promptly even if script ticks stop. Resume should play only a session paused
      by the mod. Manually pause Spotify, then pause/resume the title: it must stay paused.
- [ ] Restart Spotify; restart PipeWire/WirePlumber; change/disconnect the output
      device. Verify recovery without duplicate playback or commanding an old owner.
- [ ] Move Spotify manually in the audio mixer. Capture must suspend and preserve
      the chosen route on shutdown. Restart the mod to opt back into capture.
- [ ] Shut down normally. Verify workers stop and owned routes restore. Legacy INI and
      saved mod-volume files must be ignored; no new INI should be created.
- [ ] Kill the title process. The private capture node must disappear and
      WirePlumber must allow normal fallback. Restart: the journal must restore
      the prior explicit target when its server/stream identity still matches.
      An intervening manual route must win over the journal.

Any failed byte/layout validation must leave the module disabled and desktop
routing untouched. Capture `.pengvin/logs/spotify-radio.log` in the mods folder for failures on current PengVIn.
The launcher change is in `apps/pengvin/src/gui/mods/library.rs` in the main
checkout; it exposes packaged-mod enable/disable switches without renaming libraries.
