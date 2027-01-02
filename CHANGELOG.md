# Changelog

## [1.9.0] — UNRELEASED

### Added

- Strings for what an AACS disc says about itself, for `freemkv info -v` (`disc.aacs_*`): the copy control flags, the content certificate, the revocation lists and the serial number of a pressed disc, in every locale.
- `error.mux_incomplete`, for a title whose mux ended unfinished though nobody stopped it, in every locale.
- Strings for a finished copy with blank parts that could not be decrypted (`rip.undecrypted_blank`), for a drive FreeBSD denies access to (`error.E1001_freebsd`), and for the library's remux queue: a queue file that cannot be written (`server.library.queue_unsaved`, `server.library.queue_unsaved_hint`), a crashed remux (`server.library.panicked`), a new MKV the share cannot put in place (`server.library.unpublished`) and a new file with loss (`server.library.lossy_kept_old`, `server.library.lossy_not_replaced`), translated in every locale.

### Changed

- The help text for the "damaged" exit code (`usage.exit_code.damaged`) offers `--multipass` for an `iso://` output only, in every locale.

### Removed

- 85 keys that no freemkv code looks up, from every locale: the old `verify` and `rip` command output, most of `remux`, and a few unused `gui`, `error`, `usage` and `drive` texts. No other text changes.

## [1.8.15] — 2026-12-30

### Added

- Strings for the desktop app's Show Log File (`gui.menu.show_log_file`, `gui.alert.log_off_title`, `gui.alert.log_off_body`, `gui.alert.log_turn_on`, `gui.log.log_file_on`, `gui.log.log_file_stale`, `gui.log.log_file_failed`), translated in every locale.
- `usage.close_window`, for the Windows command line started by a double-click, in every locale.

### Fixed

- Error texts no longer start with their own "Error:", in every locale: the front ends put it in front of them, so it was shown twice.

## [1.8.14] — 2026-12-28

### Added

- Messages for the key-service errors E7035–E7041 and for the key-service test's result (`gui.log.keyserver_accepted`, `gui.log.keyserver_unconfirmed`, `gui.log.keyserver_failed`), translated in every locale.

### Changed

- The E7028 message says the connection failed or was cut off, and what to check.

### Removed

- `gui.log.keyserver_valid`: the test no longer only checks the URL.

## [1.8.13] — 2026-12-25

### Added

- Strings for the desktop app's TMDB matching: the search window, the match line, the key test and the file name preview (`gui.tmdb.*`, `gui.details.saves_as*`, `gui.set.tmdb_auto`, `gui.set.tmdb_test`), in every locale with English copy.
- Strings for a disc folder that cannot be read (`gui.log.folder_unreadable`) and for a language the CLI does not know (`error.option_language_unknown`), in every locale with English copy.

### Fixed

- The count-of-one log lines and notes (titles opened, unreadable sectors, tracks left out) are singular in the languages that inflect them.

## [1.8.12] — 2026-12-18

### Added

- Strings for the default output audio language setting and CLI flag (`gui.set.default_audio_language`, `gui.set.default_audio_disc_default`, `usage.flag.default_audio_language`) across all 29 locales.

### Changed

- The README points translators to [Weblate](https://hosted.weblate.org/engage/freemkv/) (freemkv#109).
- Updated French (`fr`) translations from Weblate.

### Fixed

- The locked serde_json is 1.0.157, for RUSTSEC-2026-0649, -0650 and -0659.

## [1.8.11] — 2026-11-21

### Added

- Strings for the Open Folder action, the Automatic title mode, the drive list labels, per-title progress captions and the `--source-names` usage line.
- Singular and plural forms of the title, sector, stream and track count strings.

### Changed

- English copy: menu items are title-cased, labels drop the space before the colon, the Output tab gains its missing colons, the presentation-language label is shorter with the blank hint in its own string, the Settings notes are plain sentences, and the home status no longer repeats its heading (`no_disc` is removed).

## [1.8.10] — 2026-11-17

### Added

- Numeric stream-selection diagnostics and E9087 catalog entries across all shipped locales; English CLI help describes both positions and languages.

### Testing

- Verify that E9087 preserves the caller's track/count detail in every shipped locale.

## [1.8.9] — 2026-11-11

### Added

- Keys for freemkv's title picks and TV numbers (`error.titles.*`, `error.title.*`, `error.plan.pick_mismatch`, `error.plan.action.confirm_episodes`, `error.plan.action.repick`), the roster review marks (`gui.review.*`), the disc details form (`gui.details.*`), title track counts (`server.titles.*`), the layer-break file notes (`rip.layer_break_file`, `rip.layer_break_file_failed`), `gui.set.organize_library` and `gui.log.bad_number_detail`, in every locale with English copy.
- `server.titles.subtitle_track`, the singular of `server.titles.subtitle_tracks`, so a title with one subtitle track reads "1 subtitle", in every locale with English copy.

### Removed

- `error.plan.later_disc_start` and `error.plan.action.roster`, which freemkv no longer renders.

## [1.8.8] — 2026-11-01

### Changed

- Carry the 1.8.8 unified release version; no code changes.

## [1.8.7] — 2026-10-31

### Changed

- `rip.aacs_key_file_kept` and `rip.aacs_key_file_kept_retry` in every locale: a decrypted copy now renames its AACS folder to SCAA (no longer `AACS/Unit_Key_RO.inf` to `Unit_Key_RO.bak`), so the note names the kept AACS folder and the retry names SCAA.

## [1.8.6] — 2026-10-29

### Added

- Texts for everything new in freemkv 1.8.6, in every locale: the ready screen's drive list and startup drive choice, the combined film / episodes selection, the optional desktop TMDB key, TV season and episode controls, separate progress lines for preparing a title and saving its file, and the note that a decrypted copy keeps `AACS/Unit_Key_RO.inf` (`rip.aacs_key_file_kept`, `rip.aacs_key_file_kept_retry`).

## [1.8.5] — 2026-10-19

### Changed

- Carry the 1.8.5 unified release version; no text changes.

## [1.8.4] — 2026-10-11

### Added

- `gui.set.group_*` (13 Settings section headings) and `gui.menu.shortcuts` in every locale; the English notes for minimum length, languages, lost seconds, raw output and decrypt threads are reworded.
- **Texts for everything new in freemkv 1.8.4, in every locale**: presentation language (the `--presentation-language` help and usage lines, and its error), title-selection review (E9086 and one reason text per engine review reason), the Library's Change match, TV remux and retire messages, queue and folder holds, staging-folder and listing errors, delivery retry hints, Reboot refusals (no service manager, too soon), the unlocker line in `info`, and the Review-hold save failure.

### Changed

- Hints quote English-only UI labels ("Retry", "Change match", …) verbatim, so they match the buttons in every locale. German uses the formal register throughout.
- The test that every engine selection-review reason has a text now runs in CI against freemkv-engine's source.

### Removed

- Keys no app reads any more (`gui.item.play_all`, `server.library.episode_alone` and the retired selection-review keys).

## [1.8.3] — 2026-10-08

### Changed

- Carry the 1.8.3 unified release version; no independent runtime changes.

## [1.8.2] — 2026-10-08

### Changed

- Released with freemkv 1.8.2 so every component reports the same version. No changes.

## [1.8.1] — 2026-10-07

### Changed

- The freemkv key-drift check skips `#[cfg(test)] #[path]` test side files, as it skipped inline test modules. Unit tests live in side files. No catalogue change.

## [1.8.0] — 2026-10-05

### Added

- `error.E7109` (an AACS key block of a class freemkv cannot process) in all 29 locales.
- `gui.item.*` and `gui.col.item`/`lang`/`notes`: the title tree's item names (Title, Chapters, Chapter N, Play all, Forced) and its Item, Language and Notes columns, in all 29 locales.
- `error.E9077`–`error.E9084` (libfreemkv's remux verify, incomplete mux, staging path, staged copy size, lost copy/verify worker, multipass-requires-raw, unknown stream language and remux target exists codes) in all 29 locales.
- 36 keys freemkv looked up with an English fallback, translated in all 29 locales: `gui.log.*` (eject, folder/URL/file-chooser and scan failures), `gui.menu.cut`/`paste`, `gui.btn.show_folder`, `gui.notify.rip_finished_title`, `gui.set.notify_when_rip_finished`, `disc.capture_*`, `drive.share_image_note`/`structure_unreadable`/`submit_affirmative`, four `error.*`, `mux.undelivered_header`, `share.*`.
- CI `freemkv-key-drift`: fails when a freemkv fallback key is missing from en.json or its English differs.
- `gui.lang.<code>`: the names of the 38 languages freemkv's preferred-language pickers offer, in all 29 locales. The key-drift test reads them from freemkv's `PICKER_LANGUAGES` table.
- GUI texts freemkv showed in English under every locale, in all 29 locales: `gui.set.language_auto`, the keydb status line (`gui.set.keydb_found`, `keydb_not_found`, `keydb_age_*`), the progress caption's output words (`gui.progress.word_*`), and the keydb-update and update-check log lines (`gui.log.keydb_*`, `gui.log.update_*`, `gui.log.eject_worker_stopped`).
- `gui.col.duration` and `gui.col.size`, the headers of the title tree's Length and Size columns, in all 29 locales.

### Changed

- `drive.share_desc` and `usage.flag.share` describe `--share` on disc://, iso:// and dir:// (no longer disc:// only).

### Removed

- `drive.zip_failed`; freemkv uses `share.zip_failed`.

## [1.7.7] — 2026-09-26

### Maintenance

- Replace comment-overflow documentation with concise source contracts and README instructions; enforce the shared comment policy in CI.

## [1.7.6] — 2026-09-26

### Changed

- Version aligned to 1.7.6 for the unified release. No functional changes to this crate; the release is driven by the freemkv 1.7.6 Linux desktop shell (GTK4 + libadwaita) and the rip-finished desktop notification (issue #56).

## [1.7.5] — 2026-09-23

### Changed

- Version aligned to 1.7.5 for the unified release. No functional changes to this crate; the release is driven by freemkv-unlock mirroring the freemkv-firmware 0.9.0 ABI (the drive's `Ake` and `Bus` levers retired into a single `Encryption` lever).

## [1.7.4] — 2026-09-21
### Maintenance

- CI consolidated to the central reusable workflows; no functional changes.

## [1.7.3] — 2026-09-19

### Changed

- Unified release with freemkv 1.7.3 (`info --share` disc-structure capture for bug reports + the multi-angle UHD main-title fix in libfreemkv; see the libfreemkv/freemkv 1.7.3 notes). No functional changes to this crate.

## [1.7.2] — UNRELEASED

### Changed

- Unified release with freemkv-unlock 1.7.2 (firmware ABI v2). No functional changes to this crate.

## [1.7.1] — UNRELEASED

### Changed

- Version aligned to 1.7.1 for the unified release (freemkv-unlock 1.7.1 LibreDrive unlock fix); no functional changes.

## [1.7.0] — 2026-09-02

### Changed

- Version aligned to 1.7.0 for the unified release. Internal CI/lint hardening only (stable-clippy MSRV split, cargo-deny dependency-audit gate, audience-based comment-guard); no functional changes.

## [1.6.14] — 2026-08-31

### Changed

- Version aligned to 1.6.14 for the unified release.

## [1.6.13] — 2026-08-28

### Changed

- Version aligned to 1.6.13 for the unified release.

## [1.6.12] — 2026-08-27

### Changed

- Version aligned to 1.6.12 for the unified release; no functional changes.

## [1.6.11] — 2026-08-26

### Changed

- MSRV lowered from 1.97 to 1.90. The crate's actual floor is let-chains
  (stabilized in Rust 1.88); 1.90 is the lowest toolchain in the probed ladder
  that builds, lints and tests clean, and CI/`rust-version` now match it.
- Version aligned to 1.6.11 for the unified release. No further functional
  changes to this crate; the release was driven by the libfreemkv
  main-feature selection improvements and the autorip mux-quarantine fix
  (see the libfreemkv and autorip 1.6.11 notes).

### Added

- Codecov coverage reporting and badge.
- Substantially expanded unit-test coverage.

## [1.6.10] — 2026-08-23

### Changed

- Version aligned to 1.6.10 for the unified release. No functional changes to
  this crate; the release was driven by libfreemkv (TrueHD/MLP audio now resyncs
  to the next major-sync access unit after a source transport-stream
  discontinuity, instead of splicing post-gap audio mid-stream — fixing
  decoder-choking seams on discs whose stream carries a continuity-counter gap;
  see the libfreemkv 1.6.10 notes).

## [1.6.9] — 2026-08-22

### Changed

- Version aligned to 1.6.9 for the unified release. No functional changes to
  this crate; the release was driven by autorip (automatic per-episode TV
  ripping — each episode named `S{NN}E{MM}`, with TMDB runtime-aligned episode
  numbering across multi-disc seasons — a Manual Rename option, and a unified
  per-disc staging state file — see the autorip 1.6.9 notes).

## [1.6.8] — 2026-08-21

### Changed

- Version aligned to 1.6.8 for the unified release. No functional changes to
  this crate; the release was driven by autorip (webhooks now fire per pipeline
  stage — Rip / Mux / Move — with the Rip hook firing the moment the drive is
  free again, plus a Ripper-tab activity-banner fix so it also shows during
  moves — see the autorip 1.6.8 notes).

## [1.6.7] — 2026-08-21

### Changed

- Version aligned to 1.6.7 for the unified release. No functional changes to
  this crate; the release was driven by autorip (per-webhook event selection,
  a progress bar per moved artifact, and move-queue / webhook-error fixes —
  see the autorip 1.6.7 notes).

## [1.6.6] — 2026-08-20

### Changed

- Version aligned to 1.6.6 for the unified release. No functional changes
  to this crate; the release was driven by autorip (webhooks may now target
  private/LAN addresses — see the autorip 1.6.6 notes).

## [1.6.5] — 2026-08-20

### Added

- **Twenty-two strings the freemkv CLI was still printing in English**,
  found by a frontend audit and added to all 29 locales (which the parity
  test requires). They cover the nine `--help` URL-scheme lines and their
  header, the `--language` flag's help line, the `info` "File:" label for
  the container arm, the five argv pre-pass diagnostics that run before the
  catalog is even loaded (bad `--log-level`, `--log-file` and `--language`
  values), and a macOS keydb-busy note the Windows shell already read from
  the catalog.

- **The `--share` drive-profile submit prompt, now fail-closed.** The
  consent flow gained its own keys and the prompt reads `[y/N]`: a bare
  Enter DECLINES, so a drive profile — which carries the drive serial
  unless `--mask` — is never posted to the public tracker on a stray
  keypress. Every locale previously advertised `[Y/n]`, a default-YES the
  parser no longer honours.

- **A string for `E6019`** (a UDF file whose allocation descriptors resolve
  but yield no usable extent). libfreemkv added the code this cycle; without
  a string it would have rendered as the literal text `error.E6019`. Added
  to all 29 locales.

### Fixed

- **Simplified and Traditional Chinese were unreachable from the locale tag
  macOS actually emits.** Resolution tried the full tag and then the FIRST
  subtag, with no `lang-script` step in between: `zh-Hans-CN` became
  `zh-hans-cn` (no catalog), then `zh` (no catalog — the crate ships
  `zh-hans.json` and `zh-hant.json`, not `zh.json`), then English. Both Chinese
  catalogs were compiled into every binary and could not be reached from a
  standard BCP-47 tag. The chain now walks every prefix of the tag, longest
  first, which also fixes `sr-Latn-RS` and any other three-subtag tag.
- **`LC_ALL=C` no longer loses to `LC_MESSAGES`.** An explicitly-set `LC_ALL`
  whose value was `C` or `POSIX` was treated as unset, so
  `LC_ALL=C LC_MESSAGES=de_DE.UTF-8` printed German — the opposite of what
  POSIX says, of what the code's own comment claimed, and of what a script
  asking for parseable output wants.
- **Eleven libfreemkv error codes had no English string** and rendered to the
  user as the literal text `error.E9056`. Among them were the two codes that
  report a rip could not be confirmed written to disk. The suite's code list is
  now compared against the catalog mechanically.
- **An operator's `locales/pt-BR.json` is found on Linux.** The loader built one
  lowercase filename and read it exact-case, while `build.rs` accepted both
  spellings when bundling; the two halves of the crate disagreed about the same
  file. Both now share one derivation, which also stops a `zh_TW.json` from
  being bundled under a code nothing can ask for.
- **A locale file that exists but cannot be read is reported**, instead of
  producing "locale not found" — a misleading message about a file the operator
  is looking straight at.
- **A translation served from English says so**, once per key. The per-key
  fallback was completely silent, which is the shape this project treats as a
  defect in its own right.
- **Placeholder substitution is single-pass.** A disc label containing the
  literal text `{size}` was being rewritten by the next argument's pass.
- **The per-user locale directory exists on Windows** (`%USERPROFILE%`, and
  `%PROGRAMDATA%` in place of `/usr/share`), delivering the cross-platform
  search path the crate documents.
- **A poisoned catalog lock no longer takes the process down**, a second
  `--language` is reported rather than dropped, and the `--language` check and
  the override write are no longer separated by a window an `init()` can land
  in. Locale resolution no longer does file I/O while holding the write lock.

### Changed

- The locale parity test asserts against the RAW catalogs and compares
  placeholders in BOTH directions. It previously read values through the
  production accessor, whose per-key English fallback meant a locale value that
  was blank, a number or an object silently returned English and passed every
  assertion — the test could not fail on the class it exists to catch.
- The English catalog is parsed once per process rather than on every missed
  key, and is not consulted at all when English is already the active locale.
- The runtime resolution path (`set_language`, `init`, `set_locale`, the disk
  search, the fallback chain) has tests. It had none, which is causally why the
  Chinese bug shipped unnoticed.

## [1.6.4] — 2026-08-15

### Added

- **The destination-is-source refusal message**, so the CLI can explain why it
  will not decrypt an image over its own source file. Added to all 29 locales,
  which the parity test requires.

## [1.6.3] — 2026-08-10

### Changed

- **No functional change.** This crate ships alongside the rest of freemkv at a
  matching version. Its build and release checks were updated; the strings it
  loads and the way it loads them are untouched.

## [1.6.2] — 2026-08-08

Version sync with the workspace. No functional change in this crate.

## [1.6.1] — 2026-08-07

Version sync with the workspace. No functional change in this crate.

## [1.6.0] — 2026-08-03

### Added

- **Strings for the three key-service failure codes** (`E7028` unreachable,
  `E7029` token rejected, `E7030` rate limited), so an outage no longer reads
  as "this disc has no key". Each ends by saying explicitly that it does not
  mean the disc has no key.
- **Strings for the three per-track-kind picker rows** (video / audio /
  subtitle only). Translated for de, fr, es, it, nl and pt, reusing each
  locale's own established wording for that family; the remaining catalogs
  carry the English text, which is what a user sees anyway via the per-key
  fallback, and gives a translator something to find.

### Note

- This release grew the bundled catalogs from seven locales to **29**. Entries
  below that were written earlier in the cycle say "all seven locales" — read
  those as "all locales bundled at the time", not as the shipped count.

### Fixed

- **`usage.flag.title` (the live `-t` help line)** reworded in all seven bundled
  locales. It previously read "Default: all." — stale since 1.6.0. It now states
  the 1.6.0 behaviour: `-t` defaults to the main title (title 1), `-t all` selects
  every title, and `-t N` is 1-based and repeatable.

### Added

- **`usage.flag.audio` / `usage.flag.subtitles`** help strings (all seven locales)
  for the `-a`/`--audio` and `-s`/`--subtitles` stream-selection flags: a
  comma-separated language list (names or ISO codes, case-insensitive) or
  `all`/`none`, defaulting to keep-all. The `usage.flag.share` line now notes that
  `--share` is `info disc://`-only and that `-s` on a rip means `--subtitles`.
- **`error.unknown_language`** (all seven locales, placeholders `{tag}` and
  `{available}`) plus **`error.stream_none`** — the CLI's stream-selection error is
  now localized instead of hardcoded English.

### Removed

- **Dead scaffolding keys** from all seven locales: the orphaned `app.*` block
  (`app.usage`, `app.commands`, `app.cmd_*`, `app.opt_device/output/title/keydb/
  list/raw/share/mask`, `app.rip_options`, `app.examples`, `app.drive_info_options`,
  `app.global_options`, `app.unknown_command`), and `usage.subcmd.verify`,
  `usage.subcmd.remux`, `usage.synopsis_3`. All had zero code references. The three
  still-used `app.*` keys (`app.unknown_option`, `app.opt_quiet`, `app.opt_verbose`)
  are kept.

## [1.5.2] — 2026-07-22

Version sync with the workspace. No functional change.

## [1.5.0] — 2026-07-19

### Added

- **`E7026` string** (AACS 2.1 FMTS variant key missing) in all seven bundled
  locales — closes a gap where the error had a code but no user-facing text, so the
  CLI rendered the key path instead of a message.

Version sync with the workspace; inherits libfreemkv 1.5.0.

## [1.4.1] — 2026-07-14

Version sync with the workspace; inherits libfreemkv 1.4.1.

## [1.4.0] — 2026-07-13

Version sync with the workspace; inherits libfreemkv 1.4.0.

## [1.3.2] — 2026-07-10

Version sync with the workspace; inherits libfreemkv 1.3.2.

## [1.3.1] — 2026-07-10

### Licensing

- **Relicensed to the MIT License, from 1.3.1 onwards** (releases up to and
  including 1.3.0 remain under AGPL-3.0).

Version sync with the workspace; inherits libfreemkv 1.3.1.

## [1.3.0] — 2026-07-08

Version sync with the rest of the freemkv toolchain. No functional change to the
string loader or the bundled locales.
