# Changelog

## 0.3.42 - 2026-12-13

- Support Antigravity Desktop 2.x on the local quota service, show separate five-hour and weekly limits, and surface the tighter limit on the compact widget. Retain legacy language-server support.
- Update cross-spawn, ws and serde_json for release security checks.

## 0.3.41 - 2026-11-25

- Update native URL and cookie dependencies for RUSTSEC-2026-0592 and RUSTSEC-2026-0594 before independent Windows publication.
- Complete independent platform release verification with newer GitHub CLI versions by safely capturing and sanitizing colored workflow logs; preserve exact installer bytes and all publication gates.

## 0.3.40 - 2026-11-19

- Publish Windows and macOS through independent verified stable update feeds; keep the legacy combined updater compatible and require one manual bootstrap for existing Windows clients until a combined migration release is ready.
- Link update details to the exact platform release and filter beta downloads by platform, preserving manual macOS installation.
- Verify public package signatures before advancing a platform feed, reject channel rollback, and validate both the previous Windows channel version and the legacy upgrade baseline.

## 0.3.39 - 2026-11-19

- Fix the visible View AIHOT entry being intercepted by native window dragging; cover the full pointer press/release path in component and native WebView regressions.
- Ship the AIHOT platform-linked reports, unread badges, reminder integration and in-app free-credit catalogue from the unpublished v0.3.38 draft.
- Move macOS CI and release builds to the standard Apple Silicon runner after repeated Intel runner allocation failures, retaining all native tests and Universal x86_64/arm64 artifact gates.

## 0.3.38 - 2026-11-17

- Link AIHOT public reports to enabled platforms, compact unread badges and the reminder center, with persisted read state and opt-in, confirmation-only desktop notices.
- Display the documented AIHOT free-credit catalogue inside the app, including conditions, source verification and explicit deadlines; validate claim navigation through native cached offer IDs.

## 0.3.37 - 2026-11-16

- Integrate AIHOT public quota-reset reports and free-credit source links in the control center, with on-demand native reads, bounded caching, provider filtering and distinct public and personal quota states.

## 0.3.36 - 2026-11-16

- Fit long numeric balances inside narrow left/right edge bars without clipping or overlapping the unit; retain the full value and readable percentage size.

## 0.3.35 - 2026-11-14

- Upgrade the Tauri updater and native SQLite/TLS/QUIC dependencies to remove known RustSec vulnerabilities; require Rust dependency auditing before release preparation.

- Add provider-health filters, single-provider checks, targeted recovery, monitoring resume and next-check timing with readable recovery guidance.
- Preserve disappearing providers' last-known-good data across frontend and native caches without changing its age; keep signed-out and first-failure states accurate.
- Bound each provider's complete refresh to 20 seconds and use independent recovery backoff for network providers while retaining conservative local-process polling.
- Queue full manual refreshes behind targeted checks and reject mismatched progressive results. Add frontend, Rust and native-window regression coverage.

## 0.3.34 - 2026-11-05

- Add once-per-cycle planning reminders before weekly/monthly resets, complete dated credits batches, and known-versus-unknown expiry amounts.
- Upgrade the reminder center with urgency summaries, category filters, immediate resume and persistent local review independent of system notification delivery.
- Batch simultaneous due alerts and recheck candidates after in-flight submissions so near-deadline resources are not skipped.

## 0.3.33 - 2026-10-31

- Add escalating reset-card and credits-expiry reminders, a persistent action queue, short snoozes, compact attention markers and direct Codex usage navigation.
- Catch low quota on startup and retry after quiet hours or notification failure; distinguish stale expiry and unknown grant balances from verified availability.
- Add notification permission testing and optional final-hour expiry exceptions to app quiet hours, while retaining local-only read-only provider access.

## 0.3.32 - 2026-10-25

- Track Codex extra usage credits independently from reset credits and plan quota. Show explicit expiry dates, partial or unavailable expiry information, and recent local balance changes across all expanded layouts.
- Preserve same-source reset-credit counts and available grant dates, expose TRAE per-pack expiry and balances, and correct zero-credit and cross-pack overuse handling.
- Keep unlimited extra credits from replacing plan percentages in the main panel, provider list, history and taskbar tooltip.

## 0.3.31 - 2026-10-24

- Keep known plan changes out of observed quota consumption, pace comparisons, reset alerts and consumption animation; use the same continuity rule when rebuilding charts from retained history.
- Distinguish complete estimates, known-price subtotals and unpriced usage throughout Insights, trends, budgets and exports. Incomplete pricing no longer appears as zero cost or a reliable monthly forecast; period-summary JSON uses schema version 2 with explicit nullable totals.
- Separate the latest check time from retained quota data in Provider Health and show checks in progress. Retry transient failed monitored sources after reconnect, coalesce event bursts, and keep polling alive after backward system-clock corrections.
- Patch development-tool transitive dependencies serialize-javascript and undici; the refreshed lockfile passes the official npm audit without reported vulnerabilities.

## 0.3.30 - 2026-10-22

- Refresh the full desktop visual system with clearer quota readings, quieter labels, consistent dialog surfaces and less chart and panel glow across Aurora, Graphite and Paper in both appearances.
- Simplify repeated dialog branding, use native system text typography, and keep provider status, keyboard focus, reduced motion and native window geometry intact.
- Add an interactive synthetic Control Center preview and capture every expanded layout/palette combination in the native visual matrix; reduce production JavaScript and CSS without increasing bundle budgets.
- Update the development build and test tools to patched Vite 7.3.7 and Vitest 4.1.12, resolving the dependency audit advisories found during release verification.

## 0.3.29 - 2026-10-20

- Correct the macOS Universal architecture check's input ordering and exercise the actual Apple tool with dual-architecture and rejected single-architecture fixtures before native compilation.
- Include the personal weekly quota burndown and expanded-window sizing fix from the unpublished v0.3.27 and v0.3.28 candidates.

## 0.3.28 - 2026-10-20

- Use the supported macOS Intel runner pool after repeated ARM runner allocation failures, while continuing to build and verify both Universal executable architectures.

- Normalize expanded window width before measuring its height, preventing a transient oversize when an edge panel starts wider than its requested layout.

## 0.3.27 - 2026-10-20

- Add a personal weekly quota burndown to the reset outlook, with recorded capture times, keyboard and pointer inspection, and a separate even-use reference toward the provider-reported personal reset.
- Keep gaps, refills, stale data and reset changes out of the continuous observed segment. Explicit subscription plan changes now also reset the numeric consumption estimate.
- Zoom the chart to recent recorded samples so it remains readable when the personal reset is days away; public reset predictions never alter this guide.

## 0.3.26 - 2026-10-14

- feat: make reset forecasts actionable and add local usage breakdowns

## 0.3.25 - 2026-10-09

- Refine typography, contrast, focus and selection feedback across compact and expanded widgets, all six palettes, settings and the synthetic design workbench.
- Add keyboard expansion, explicit compact status labels and native checks for all 24 expanded presentation combinations.
- Wait for three consistent layout measurements before resizing expanded windows, preventing transient WebView2 grid heights from moving edge-anchored panels twice.
- Patch npm tooling dependencies and the rustls TLS handshake vulnerability; retain dependency audit and production bundle budget gates before release preparation.
- Supersede the cancelled, unpublished v0.3.23 and v0.3.24 candidates while preserving their tags and any draft releases.

## 0.3.24 - 2026-10-09

- Refine typography, contrast, focus and selection feedback across Float, Ring, Bar, Bottleneck, expanded layouts and all six theme/appearance combinations.
- Add keyboard expansion and explicit loading/sign-in/unavailable labels to compact widgets; improve settings, the synthetic design workbench and native presentation checks.
- Update test and automation dependencies to patched versions; require dependency audit and production bundle budgets before creating release refs.
- Supersede the cancelled, unpublished v0.3.23 candidate while preserving its tag and draft for traceability.

## 0.3.23 - 2026-10-09

- Refine typography, contrast, focus and selection feedback across Float, Ring, Bar, Bottleneck, expanded layouts and all six theme/appearance combinations.
- Add keyboard expansion and explicit loading/sign-in/unavailable labels to compact widgets, and keep low-quota and stale states readable through shape cues.
- Improve settings and the synthetic design workbench; fix provider-list overflow and verify all 24 expanded presentation combinations in native Windows tests.
- Share warmed native dependency caches and consolidate release finalization without changing verification or publication gates.

## 0.3.22 - 2026-09-23

- Require platform-native tests and strict Clippy before uploading Windows/macOS release packages; honor workflow cancellation throughout the release chain.
- Isolate parallel extension-inventory test fixtures with unique sequence IDs and update the taskbar pixel test for Rust 1.98 Clippy.

## 0.3.21 - 2026-09-23

- Prevent the edge bar's details panel from briefly oversizing: wait for native expansion before measuring, widen before remeasuring, and apply Windows position and size together.
- Ignore stale expanded-size requests after collapse; retain settings while the pointer leaves and keep keyboard navigation open without latching mouse clicks.
- Improve expanded-panel text, contrast, control sizes and provider labels; keep Insights at a stable height with internal scrolling and readable filters.

## 0.3.20 - 2026-09-21

- feat: add Windows taskbar quota mode and fix edge expansion
- ci: parallelize release builds and add resumable verification
- docs: record verified v0.3.19 desktop release

## 0.3.19 - 2026-09-19

- Ship the compact, provider-count-aware widgets and refined desktop layouts prepared in 0.3.18.
- Create one shared release draft, serialize Windows and macOS uploads, and validate the complete updater manifest before publishing.
- Require a completed Microsoft Defender custom scan of Windows release artifacts, including paths excluded by CI workspace settings; reject skipped scans.

## 0.3.18 - 2026-09-19

- Size magnetic Bar and Bottleneck widgets to the number of visible providers. A single-provider side Bar is now 64×156 logical pixels instead of 64×320, with matching native window bounds.
- Preserve magnetic placement across provider-count changes, edge switches, expansion and DPI changes.
- Refine compact readouts, keyboard access and data-status labels; tighten expanded Dashboard, Cockpit and Stacked layouts.
- Prevent top Bottleneck quota values from truncating and retain production bundle budgets by removing superseded styles and consolidating native API chunks.

## 0.3.17 - 2026-09-17

- Add custom local date ranges to Usage Insights, applying the same dates to Token totals, charts, filters, quota history and anonymized exports.
- Correct rolling multi-day charts to include the starting boundary date and preserve the previous selection when custom dates are invalid.
- Keep reset forecasts visible through refresh failures and respect the validity of participating sources.
- Align Codex Profile lifetime statistics with the account endpoint used by Codex Desktop, and include deduplicated archived sessions in local usage indexing.

## 0.3.16 - 2026-09-15

- fix: validate reset evidence and add measured quota consumption planning
- docs: archive v0.3.15 release verification

## 0.3.15 - 2026-09-14

- feat: add read-only Codex extensions and companion catalog

## 0.3.14 - 2026-09-14

- Reclaim desktop space automatically when only one provider is tracked, with compact 360px dashboards and a 400px single-column Cockpit.
- Collapse and restore multi-provider lists while keeping quick switching and the choice across hover expansion within the running app.
- Resize the native window in both dimensions; settings, diagnostics, updates, and Insights temporarily restore full width while preserving magnetic placement and DPI bounds.
- Show only tracked, visible providers in the expanded list while retaining loading, signed-out, stale, and unavailable states.

## 0.3.13 - 2026-09-12

- fix: preserve expanded native height on pointer re-entry
- test: await native viewport resize and retain UI evidence
- test: initialize native screenshot output and archive v0.3.12 evidence

## 0.3.12 - 2026-09-12

- fix: polish desktop interactions and harden async workflows
- docs: archive systematic review and verify v0.3.11 release

## 0.3.11 - 2026-09-08

- fix: enumerate release candidates in Windows PowerShell

## 0.3.10 - 2026-09-08

- refactor: remove superseded styles and document systematic review
- Improve quota status hierarchy and keyboard UX
- fix: preserve reset cycle identity through recovery and corrections
- fix: harden refresh recovery and diagnostics
- Fix reset forecast planning accuracy
- fix: align local reset dates and verify release recovery lifecycle
- docs: record final integration and task archival
- feat: stream provider results and add private local usage reports
- fix: avoid Windows deadlock when opening detached panels
- chore: add reproducible desktop performance measurements
- feat: harden updates and bound desktop history IO
- fix: clarify usage coverage budgets and provider recovery
- docs: record synthetic history capacity baseline
- docs: track full optimization execution and acceptance gaps
- fix: stabilize quota cache pricing backups and release gates

## 0.3.9 - 2026-09-05

- feat: automate guarded release publishing
- docs: record v0.3.8 release evidence

## 0.3.8 - 2026-09-05

- fix: compact lifetime history during startup
- docs: record v0.3.7 release evidence

## 0.3.7 - 2026-09-05

- feat: add complete usage history
- feat: add billing-cycle value guidance and quota history
- docs: record v0.3.6 release evidence

## 0.3.6 - 2026-09-04

- fix: repair dependency security workflow
- docs: record v0.3.5 release evidence

## 0.3.5 - 2026-08-29

- feat: harden imports and provider snapshots
- docs: record v0.3.4 release evidence

## 0.3.4 - 2026-08-28

- fix: keep vertical provider list in provider bar

## 0.3.3 - 2026-08-28

- feat: add bottleneck layout and detachable cockpit panels
- docs: record v0.3.2 project history and structure
- docs: record v0.3.2 release evidence

## 0.3.2 - 2026-08-23

- Refine Dashboard, Provider Bar, Stacked, Insights, Control Center, update, diagnostics, and compact Bar layouts.
- Add a seven-provider quick switcher with roving keyboard focus and responsive density improvements.
- Replace the single-source Codex global-reset outlook with a freshness-gated median across Codex Reset, Codex Reset Radar, and Will Codex Reset Today.
- Report forecast source count and confidence, prefer fresh explicitly timed announcements, and prevent stale, single-source, or materially disagreeing outlooks from changing quota planning.
- Bound public forecast collection to three fixed unauthenticated HTTPS endpoints, a five-second fetch window, and 128 KiB per response without sending credentials or account data.
- Add Rust normalization/consensus tests, TypeScript planning safeguards, component coverage, and updated privacy/security documentation.

## 0.3.1 - 2026-08-22

- Add per-provider adaptive refresh scheduling, Project Focus mode, and provider monitoring pause controls to reduce idle work and avoid repeated process-spawning probes.

## 0.3.0 - 2026-08-22

- Add deterministic native Tauri WebDriver smoke coverage for the compiled Windows application.
- Add a concurrent provider registry with bounded timeouts and targeted transient retries.
- Add read-only Claude Code quota support without refreshing or persisting provider credentials.
- Lazy-load secondary panels and enforce production bundle-size budgets in CI.
- Move import/export selection behind native dialogs and narrow the Tauri capability surface.
- Add zero-high-advisory npm/Rust supply-chain gates plus automated dependency updates.
- Add scheduled Windows/macOS provider compatibility fixtures and focused feedback templates.
- Add optional Authenticode, Developer ID, and notarization release paths with signature verification and explicit release disclosure.

## 0.2.27 - 2026-08-22

- fix: compact update and diagnostics overlays
- docs: record v0.2.26 release evidence

## 0.2.26 - 2026-08-21

- fix: harden widget state and notifications
- docs: record v0.2.25 release evidence

## 0.2.25 - 2026-08-20

- feat: unify themes and retain usage history
- ci: run upgrade smoke after tag releases
- docs: record v0.2.24 release evidence

## 0.2.24 - 2026-08-16

- ci: install release preparation dependencies
- feat: expand local Codex usage insights

## 0.2.23 - 2026-08-14

- ci: publish tag-triggered release drafts

## 0.2.22 - 2026-08-14

- ci: install Linux release dependencies

## 0.2.21 - 2026-08-14

- feat: add a guarded GitHub Actions one-click release entry with cloud dry runs and optional publishing
- ci: build Windows release artifacts once, scan the exact draft files, and publish only after the cross-platform artifact set is complete
- docs: document online release approvals, inputs, failure behavior, and local fallback

## 0.2.20 - 2026-08-13

- feat: add magnetic Top/Left/Right Bar placement with normalized restart-safe offsets
- feat: add upright side rails, edge previews, inward expansion and saved-layout persistence
- fix: retain the current Bar edge on magnetic corner ties and preserve anchors during content resizing
- test: cover Bar migration, bridge persistence, themes, accessibility, multi-monitor work areas and DPI geometry
- docs: refresh the project summary, architecture, roadmap, READMEs, test matrix, limitations and feedback evidence

## 0.2.19 - 2026-08-12

- fix: compact content-driven expanded panel

## 0.2.18 - 2026-08-10

- fix: improve usage insights and modal dialogs

## 0.2.17 - 2026-08-09

- feat: compact quota insights and reset outlook
- fix: gate Windows-only JSON import
- fix: satisfy macOS clippy
- chore: refresh audited build dependencies

## 0.2.16 - 2026-08-08

- feat: add flexible layouts and usage insights

## 0.2.15 - 2026-08-07

- test: allow slower UI test environments
- test: keep Defender scan gate strict
- ci: avoid flaky Defender signature refresh

## 0.2.14 - 2026-08-06

- feat: add adaptive island widget and themes

## 0.2.13 - 2026-08-04

- feat: refine widget and TRAE credit tracking

## 0.2.12 - 2026-08-03

- feat: add Antigravity quota tracking

## 0.2.11 - 2026-08-03

- fix: track TRAE credits

## 0.2.10 - 2026-07-26

- fix: enable Defender on hosted runners

## 0.2.9 - 2026-07-26

- feat: add provider health and release safeguards

## 0.2.8 - 2026-07-22

- test: stabilize bridge checks under load
- fix: align Codex planning with reset usage

## 0.2.7 - 2026-07-21

- test: make reset alert assertion timezone independent

## 0.2.6 - 2026-07-21

- fix: harden Codex reset and state persistence

## 0.2.5 - 2026-07-21

- fix: make pacing test timezone independent

## 0.2.4 - 2026-07-21

- feat: refine Codex reset pacing

## 0.2.3 - 2026-07-20

- feat: add live Codex reset forecast
- docs: improve GitHub discoverability

## 0.2.2 - 2026-07-20

- feat: add daily quota pace alerts

## 0.2.1 - 2026-07-20

- feat: add quota pace guidance

## 0.2.0 - 2026-07-18

- feat: add quota control center and resilient updates

## 0.1.9 - 2026-07-18

- fix: publish per-user Windows updater

## 0.1.8 - 2026-07-18

- fix: make provider reordering work in desktop widget

## 0.1.7 - 2026-07-18

- fix: run npm release checks on Windows
- feat: improve quota workflows and release automation
