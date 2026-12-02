# Task Index

Quick overview of all tasks and their status.

**Last updated:** 2026-12-02 (Task [100](100-no-partial-fillup/) added.)

## Active Tasks

| # | Task | Status | Notes |
|---|------|--------|-------|
| 100 | [No Partial Fill-up](100-no-partial-fillup/) | 📋 Planning | Remove the partial fill-up (`full_tank = false`): every fill-up is a full tank and closes its window; the "Plná" checkbox and the `*` marker go away. Open: the one partial row in production (2025-09-25, 19.67 L), the migration, the column, the RPC argument. Mockup first |
| 99 | [Mobile Loop Trip](99-mobile-loop-trip/) | 🟡 In Progress | `/m/nova` with the same origin and destination: a loop of the typed km instead of a 0 km A -> A route; the backend takes the route mode from the trip; branch `feat/mobile-loop-trip` |
| 95 | [UI Mockups](95-ui-mockups/) | 🟡 In Progress | Mockup-first workflow for UI changes (`/mockup` skill, mockup files in [docs/mockups/](../docs/mockups/README.md), drift check in `/verify`); mockups of all PC pages, each published as a private claude.ai artifact |
| 94 | [Mobile Route Alternatives](94-mobile-route-alternatives/) | 🟡 In Progress | `/m/nova`: route map, route alternatives (chips + tap on the map), OSRM / Sygic switch, the chosen route saved with the trip; branch `feat/mobile-route-alternatives` |
| 93 | [Mobile UI](93-mobile-ui/) | 🟡 In Progress | Phone pages under `/m`: trip list with read-only detail, add from Fuelio with the GPS map, add by hand with GPS or address places; branch `feat/93-mobile-ui`, not merged; see [docs/features/mobile.md](../docs/features/mobile.md) |
| 92 | [Excel Export](92-excel-export/) | ✅ Complete | `.xlsx` export for a tax audit: the same header, rows, totals and settings as the print export; route maps on sheet 2; exact values, shown rounded; no formulas |
| 91 | [Loop Generator Bratislava](91-loop-generator-bratislava/) | ✅ Complete | The loop starts at the trip's place; Bratislava districts are the second candidate set (OSRM `/table` matrix); numbered vias on `/mapa` |
| 90 | [Fuelio Cross-Check](90-fuelio-crosscheck/) | 🟡 In Progress | POC: read-only list of Fuelio GPS drives matched to logbook trips; flags missing trips, time/km differences and a different route |
| 84 | [Paperless-Only Invoices](84-paperless-only-invoices/) | 🟡 In Progress | Implemented on branch `feat/84-paperless-only-invoices`; removes local receipts + Gemini OCR, makes Paperless the only invoice source, drops the `receipts` table. Not merged yet |
| 82 | [Integration DB Reset](82-integration-db-reset/) | 📋 Planning | One guarded backend command resets every table + local.settings.json; correctness, not speed. [Task 83](_done/83-integration-test-sharding/) shipped without it, so the order risk is live on `main` |
| 57 | [Invoice to Trip](57-invoice-to-trip/) | 📋 Planning | Create trip from fuel invoice (mid-trip split helper) + origin auto-fill |
| 32 | [Portable CSV Backup](32-portable-csv-backup/) | 📋 Planning | Cross-platform backup format |

## Completed Tasks

| # | Task | Completed |
|---|------|-----------|
| 98 | [View Switch](./_done/98-view-switch/) -- PC / phone icon switch at the right end of the PC header (all widths) and in the bar of `/m`; replaces the narrow-only "Mobilná verzia" link and "Otvoriť tabuľku (PC)"; no automatic redirect; mockup: frame 1 of [docs/mockups/jazdy.html](../docs/mockups/jazdy.html), screen 1 of [docs/mockups/mobil.html](../docs/mockups/mobil.html) | 2026-11-28 |
| 97 | [Fuelio Place Field](./_done/97-fuelio-place-field/) -- one text field with place suggestions for each end of the Fuelio "Pridať" dialog, instead of a select plus a name input; PC only; mockup: frames 5 and 5b of [docs/mockups/fuelio.html](../docs/mockups/fuelio.html); committed locally, not pushed | 2026-11-23 |
| 96 | [Mobile Places](./_done/96-mobile-places/) -- `/m/miesta`: place list with search, edit screen (name, position by search, map tap or GPS, home mark, delete), new place; frontend only; mockup: screens 1, 10-12 of [docs/mockups/mobil.html](../docs/mockups/mobil.html); on `main`, not released | 2026-11-06 |
| 89 | [Home Place + MCP](./_done/89-home-place-mcp/) -- ✅ A home mark on a place, journey grouping in core, and a read-only MCP endpoint at `/mcp`; see [docs/features/mcp-endpoint.md](../docs/features/mcp-endpoint.md) and [BIZ-026](../DECISIONS.md#biz-026-journeys-away-from-home) | 2026-10-05 |
| 88 | [Places As Entities](./_done/88-places-as-entities/) -- ✅ Places get an ID; trips and routes reference places by ID; a trip accepts only an existing place; one-way migration; see [docs/features/place-book.md](../docs/features/place-book.md) | 2026-10-05 |
| 87 | [Save And Apply Distance](./_done/87-save-and-apply-distance/) -- One "Uložiť a použiť vzdialenosť" button on `/mapa`: every save writes the route's whole-km distance to the trip in one transaction, in every mode (Loop too); supersedes the Direct-only scope of ADR-048 | 2026-09-29 |
| 86 | [Route Provider Switch](./_done/86-route-provider-switch/) -- Select OSRM or Sygic per route on `/mapa`, stored in `trip_routes.provider` (Sygic has no D1 Visnove tunnel); see ADR-053 | 2026-09-29 |
| 85 | [Route Avoid Tolls Per Country](./_done/85-route-avoid-tolls-per-country/) -- Per-country "avoid paid roads" checkboxes on `/mapa` (BA to Brno without CZ vignette roads); Sygic routing API when `SYGIC_API_KEY` is set, public OSRM otherwise | 2026-09-29 |
| 83 | [Integration Test Sharding](./_done/83-integration-test-sharding/) -- the CI matrix shards the specs six ways instead of by tier; integration stage 5m26 -> 2m37 on `main`. The under-2m30 criterion was not met and is closed as unattainable by a round-robin split; the duration-weighted split is the open follow-up, see [03-results.md](./_done/83-integration-test-sharding/03-results.md) | 2026-09-11 |
| 41 | [Integration Test Speedup](./_done/41-integration-test-speedup/) -- archived unbuilt: written for the Tauri harness that [Task 73](./_done/73-web-first-migration/) deleted, and its speedup premise measured false (the reset it replaced costs 17 ms per test); the surviving work is [Task 82](82-integration-db-reset/), see [04-superseded.md](./_done/41-integration-test-speedup/04-superseded.md) | 2026-09-09 |
| 78 | [Round Trip Legs and Distance Write-Back](./_done/78-round-trip-legs-and-distance-writeback/) -- a round trip routes as two independent legs with a picker each, and the routed distance can be written back to the trip behind a fuel-period and legal-margin warning; see [docs/features/route-maps.md](../docs/features/route-maps.md) | 2026-09-09 |
| 81 | [Odometer Cascade On Save](./_done/81-odometer-cascade-on-save/) -- an edit, an insert and a delete cascade the odometer to every later row of the year, behind a confirmation modal; see [ADR-046](../DECISIONS.md#adr-046-a-save-cascades-the-odometer-by-delta-a-rebase-never-runs-on-its-own) | 2026-09-09 |
| 80 | [One Trip Ordering](./_done/80-one-trip-ordering/) -- the renumbering is live in production, see [04-closed.md](./_done/80-one-trip-ordering/04-closed.md) | 2026-09-08 |
| 79 | [Odometer Span Inconsistency](./_done/79-odometer-span-inconsistency/) -- the 2026 rows are corrected in production, 2023 stays as it is, see [03-closed.md](./_done/79-odometer-span-inconsistency/03-closed.md) | 2026-09-08 |
| 72 | [Route Map Origin/Destination](./_done/72-route-map-origin-destination/) — see [docs/features/route-maps.md](../docs/features/route-maps.md) | 2026-09-07 |
| 77 | [Linux Dev Environment](./_done/77-linux-dev-environment/) | 2026-09-07 |
| 75 | [Place Book](./_done/75-place-book/) — see [docs/features/place-book.md](../docs/features/place-book.md) | 2026-09-07 |
| 76 | [Route Usage Counter Drift](./_done/76-route-usage-counter-drift/) | 2026-09-07 |
| 74 | [Main-Branch Image Channel](./_done/74-main-branch-image-channel/) | 2026-09-04 |
| 73 | [Web-First Migration](./_done/73-web-first-migration/) | 2026-09-04 |
| 71 | [Copy Trip Row](./_done/71-copy-trip-row/) | 2026-09-03 |
| 70 | [Route Map Integration](./_done/70-route-map-integration/) | 2026-08-10 |
| 67 | [Online Always-On Runner](./_done/67-online-always-on-runner/) | 2026-09-03 |
| 61 | [Route Map POC](./_done/61-route-map-poc/) — graduated by [Task 70](./_done/70-route-map-integration/) | 2026-08-10 |
| 69 | [PIN-Gated Secret Reveal](./_done/69-pin-gated-secret-reveal/) | 2026-08-10 |
| 68 | [Env-Managed Settings UI](./_done/68-env-managed-settings-ui/) | 2026-08-10 |
| 52 | [HA Suggested Fillup Push](./_done/52-ha-suggested-fillup-push/) | 2026-02-11 |
| 66 | [Multi-Invoice Support](./_done/66-multi-invoice/) | 2026-07-15 |
| 65 | [Datetime Is Order](./_done/65-datetime-is-order/) | 2026-05-21 |
| 64 | [Unified Invoice Picker](./_done/64-unified-invoice-picker/) | 2026-05-04 |
| 63 | [Paperless Configurable Fields](./_done/63-paperless-configurable-fields/) | 2026-05-04 |
| 62 | [Paperless Toggle](./_done/62-paperless-toggle/) | 2026-05-04 |
| 60 | [Paperless Integration](./_done/60-paperless-integration/) | 2026-05-03 |
| 59 | [Time Inference Toggle](./_done/59-time-inference-toggle/) | 2026-04-27 |
| 58 | [Tauri Workspace Split](./_done/58-tauri-workspace-split/) | 2026-04-26 |
| 33 | [Web Deployment](_done/33-web-deployment/) | 2026-04-26 |
| 55 | [Server Mode](_done/55-server-mode/) | 2026-04-25 |
| 56 | Smart Trip Defaults | 2026-04-16 |
| 54 | Fix Odometer Recalculation Bugs | 2026-03-04 |
| 53 | HA Real Fuel Level | 2026-02-12 |
| 50 | [Receipt Datetime Validation](50-receipt-datetime-validation/) | 2026-02-11 |
| 51 | [Receipt State Model](./_done/51-receipt-state-model/) -- explicit assignment replaced the auto-matching: the user picks FUEL or OTHER, `trip_id` alone means assigned, and a data mismatch is a warning the user can confirm; shipped in 0.29.0, archived 2026-09-09 | 2026-02-04 |
| 49 | [Claude Rules Restructuring](49-claude-rules-restructuring/) | 2026-02-01 |
| 48 | end_datetime Cleanup | 2026-01-31 |
| 47 | [Datetime Consolidation](47-datetime-consolidation/) | 2026-02-11 |
| 46 | Legal Requirements Updates | 2026-01-31 |
| 45 | DB Backup When Updating | 2026-01-24 |
| 44 | Multi-Currency Receipts | 2026-01-21 |
| 43 | ODO Recalculation Bug | 2026-01-21 |
| 42 | [Commands Module Split](42-commands-module-split/) | 2026-02-11 |
| 40 | Home Assistant ODO | 2026-01-29 |
| 39 | Trip Time + Hideable Columns | 2026-01-29 |
| ... | (older tasks in [_done/](./_done/)) | ... |

> **Note:** Task numbers can be reused. Check BOTH [_tasks/](.) and [_tasks/_done/](./_done/) folders to find the next available number.

## Tech Debt

| # | Item | Priority | Status |
|---|------|----------|--------|
| 08 | Integration Suite Not Type-Checked | Low | ✅ Fixed (commit 3339148, file deleted) |
| 04 | Backup Restore Versioning | Medium | ✅ Fixed (commit 96ecf67, file deleted) |
| 03 | Dead Code & Warnings | Low | ✅ Resolved (Task 37, file archived) |
| 02 | PHEV Compensation | Low | Open (see Task 19 status for context) |

## Legend

| Icon | Meaning |
|------|---------|
| 📋 | Planning |
| 🟡 | Partial / In Progress |
| ✅ | Complete |
| ❌ | Blocked / On Hold |
