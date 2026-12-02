**Date:** 2026-12-02
**Subject:** Remove the partial fill-up: every fill-up is a full tank
**Status:** Planning

## Problem

A fill-up row (`fuel_liters IS NOT NULL`) has a `full_tank` flag. With
`full_tank = false` the row is a partial fill-up. A partial fill-up does not
close the consumption period (the fill-up window). Its litres go into the next
window that a full fill-up closes.

The user does not use partial fill-ups. Every fueling is a full tank, and every
fill-up window ends with a full tank. The "Plná" checkbox, the `*` marker and
the partial branches in the calculations are noise for this use case. One wrong
click on the checkbox moves the window boundaries and the legal margin.

## Goal

The app does not allow a partial fill-up. Each fill-up is a full tank and
closes its window. The user cannot make a partial fill-up in the UI or through
the RPC API.

## Decisions

| Topic | Decision | Who |
|-------|----------|-----|
| Partial fill-up | Remove the option. Every fill-up is a full tank. | User |
| The one partial row in production | Open, see question Q1. Do not change production data without the user's OK. | -- |
| `full_charge` (BEV / PHEV battery) | Out of scope. See "Out of scope". | Claude |

## Facts

Line numbers are as of commit `0a08e40` plus the working tree on 2026-12-02.
Another session edits `statistics.rs`, `commands_tests.rs` and `calculations/`
now, so the lines will move. Use the function or test name to find the place.

### Data

- Table `trips`: `full_tank INTEGER NOT NULL DEFAULT 1`
  ([baseline up.sql:36](../../src-tauri/core/migrations/2026-01-08-095218-0000_baseline/up.sql),
  rebuilt in [places_as_entities up.sql:130](../../src-tauri/core/migrations/2026-10-05-100000_places_as_entities/up.sql)).
  `fuel_liters` is nullable. A fill-up is `fuel_liters IS NOT NULL`.
- Diesel: `full_tank -> Integer` in [schema.rs:43](../../src-tauri/core/src/schema.rs).
- The production DB has exactly one partial fill-up. The numbers below come from
  the local copy `_tmp/prod/kniha-jazd.db` (2026-11-23), not from the live instance.
  Check them again against the live instance before a data change.

The window around the partial row (vehicle "Mercedes Benz C All-Terrain", tank
66 L, TP 5.1 l/100 km, legal limit 120 % = 6.12 l/100 km), in book order:

| Start | km | ODO | Fuel (L) | Cost (EUR) | full_tank | Purpose |
|-------|----|-----|----------|------------|-----------|---------|
| 2025-09-01 | 53 | 48 943 | 64.14 | | 1 | testovanie navigacnej aplikacie |
| 2025-09-22 | 370 | 49 313 | | | 1 | SC Sygic BA |
| 2025-09-25 | 666 | 49 979 | | | 1 | SC Sygic BA -> Eurowag Praha |
| 2025-09-25 | 1 | 49 980 | 19.67 | 32.83 | **0** | tankovanie |
| 2025-09-25 | 370 | 50 350 | | | 1 | navrat SC |
| 2025-09-25 | 2 | 50 352 | 65.14 | 96.34 | 1 | tankovanie |

- Today the window after the 2025-09-01 fill-up has 1409 km and
  19.67 + 65.14 = 84.81 L. The rate is 6.02 l/100 km, 118 % of TP. It is inside
  the limit, but close to it.
- The row is a real partial fill-up: 19.67 L after 1037 km. This is against the
  premise "every fueling is a full tank". The user must know this before Q1.
- The local copy has no `paperless_trip_links` row for the two fill-ups of
  2025-09-25.
- The last fill-up of 2025 (2025-12-13) is a full tank. So the fuel remaining
  ("zostatok") carried into 2026 does not depend on the partial row.

### Backend: the logic that reads `full_tank`

| Place | What it does with a partial fill-up |
|-------|-------------------------------------|
| `Trip::full_tank` and `Trip::is_fillup`, [models.rs:214, 229](../../src-tauri/core/src/models.rs) | The field comment says "false = partial". `is_fillup` is true for any fuel, partial too. |
| `TripRow` / `NewTripRow` / conversion, [models.rs:888, 912, 1122](../../src-tauri/core/src/models.rs) | Map the column `0/1` to `bool`. |
| `calculate_trip_stats_internal`, [statistics.rs:102, 117](../../src-tauri/core/src/commands_internal/statistics.rs) | `last_consumption_rate` finds the last and the previous fill-up with `is_fillup()`. A partial row counts as a window boundary here, but not in the windows. This is an inconsistency today. |
| `get_open_period_km`, [statistics.rs:631](../../src-tauri/core/src/commands_internal/statistics.rs) | Only a full tank resets the open km. |
| `calculate_suggested_fillups`, [statistics.rs:690](../../src-tauri/core/src/commands_internal/statistics.rs) | The open period starts after the last full tank. |
| `calculate_period_rates`, [statistics.rs:836](../../src-tauri/core/src/commands_internal/statistics.rs) | Adds the litres of each fill-up. Closes the window only on a full tank. |
| `get_worst_period_stats`, [statistics.rs:910](../../src-tauri/core/src/commands_internal/statistics.rs) | The same rule as `calculate_period_rates`. |
| `period_margin_impact` doc comment, [statistics.rs:940](../../src-tauri/core/src/commands_internal/statistics.rs) | Says that windows group by order and by `full_tank`. |
| `calculate_fuel_remaining`, [statistics.rs:1024](../../src-tauri/core/src/commands_internal/statistics.rs) | Full tank: fuel = tank size. Partial: fuel += litres. |
| `calculate_phev_grid_data`, [statistics.rs:1248](../../src-tauri/core/src/commands_internal/statistics.rs) | The PHEV fuel side closes a fuel window only on a full tank. This is fuel, not battery, so it is in scope. |
| `preview_trip_calculation_internal`, [statistics.rs:1593, 1645, 1677](../../src-tauri/core/src/commands_internal/statistics.rs) | Takes a required `full_tank: bool` and puts it on the virtual trip. |
| `calculate_closed_period_totals`, [calculations/mod.rs:118](../../src-tauri/core/src/calculations/mod.rs) | The year "Spotreba" (BIZ-033) counts closed windows only. A partial row does not close one. |
| `build_new_trip`, `create_trip_internal`, [trips.rs:74, 110, 136, 157](../../src-tauri/core/src/commands_internal/trips.rs) | `full_tank: Option<bool>`, default `true`. |
| `update_trip_internal`, [trips.rs:195, 235, 261, 282](../../src-tauri/core/src/commands_internal/trips.rs) | `None` keeps the stored value. |
| `update_trip_cascade_internal`, [trips.rs:645, 728](../../src-tauri/core/src/commands_internal/trips.rs) | Passes `full_tank` through. |
| `create_trip_cascade_internal`, [trips.rs:925, 971](../../src-tauri/core/src/commands_internal/trips.rs) | Passes `full_tank` through. |
| `db.rs` insert and update, [db.rs:446, 582, 673, 719](../../src-tauri/core/src/db.rs) | Write `full_tank` as `0/1`. |
| RPC arms, [dispatcher.rs](../../src-tauri/core/src/server/dispatcher.rs) | `create_trip` (149), `update_trip` (195), `update_trip_cascade` (241), `create_trip_cascade` (306): `full_tank: Option<bool>`. `preview_trip_calculation` (513): required `full_tank: bool`. |
| Invoice assign, [invoices.rs:154](../../src-tauri/core/src/commands_internal/invoices.rs) | A FUEL invoice on a trip without fuel writes the litres and `full_tank = true`. |
| Fixed `full_tank: true` | First record in [export_cmd.rs:155](../../src-tauri/core/src/commands_internal/export_cmd.rs), [trip_copy.rs:140](../../src-tauri/core/src/calculations/trip_copy.rs), [export_fixtures.rs:46](../../src-tauri/core/src/export_fixtures.rs). |

### Frontend

| Place | What it does |
|-------|--------------|
| [types.ts:52](../../src/lib/types.ts) | `fullTank: boolean; // true = full tank fillup, false = partial` |
| [api.ts:108, 130, 176, 197, 321, 330](../../src/lib/api.ts) | `fullTank` argument of the create, update and preview calls. |
| [TripRow.svelte:831-833](../../src/lib/components/TripRow.svelte) | The "Plná" checkbox (`data-testid="trip-full-tank"`). It shows when litres are typed. |
| [TripRow.svelte:198, 231, 295, 449, 487, 566, 573, 577-578, 595, 616](../../src/lib/components/TripRow.svelte) | `formData.fullTank` (default `true`), `handleFullTankChange`, and the preview requests. |
| [TripRow.svelte:636](../../src/lib/components/TripRow.svelte) | Magic fill sets `formData.fullTank = true`. |
| [TripRow.svelte:1035-1036](../../src/lib/components/TripRow.svelte) | The `*` marker with the tooltip `trips.partialFillup`. |
| [TripGrid.svelte:367, 416, 457, 511, 648, 656, 694](../../src/lib/components/TripGrid.svelte) | Passes `fullTank` to the API and to the preview. |
| [TripGrid.svelte:760, 847, 855-856](../../src/lib/components/TripGrid.svelte) | The legend count `partialCount` and the legend item "čiastočné tankovanie (N)". |
| [mobile/TripCard.svelte:42-46](../../src/lib/components/mobile/TripCard.svelte) | "plná" / "čiastočná" next to the litres; the rate shows only for a full tank. |
| [mobile/TripDetail.svelte:170-171](../../src/lib/components/mobile/TripDetail.svelte) | The pill "plná nádrž" / "Čiastočné tankovanie". |
| i18n, [sk/index.ts](../../src/lib/i18n/sk/index.ts) and [en/index.ts](../../src/lib/i18n/en/index.ts) | `trips.fullTank` (173), `trips.partialFillup` (180), `trips.legend.partialFillup` (186), `mobile.trips.fillupPartial` (678/679), `mobile.trips.detail.fullTank` (700/701). |

### Places with no coupling (checked)

- Export (print and `.xlsx`): [export.rs](../../src-tauri/core/src/export.rs) does not read
  `full_tank`. The footer sums all `fuel_liters`. The rates come from the grid data.
- MCP: [mcp/mod.rs](../../src-tauri/core/src/mcp/mod.rs) has no fuel fields.
- Fuelio import: [src-tauri/core/src/fuelio/](../../src-tauri/core/src/fuelio/) makes no fuel rows.
- Phone "Pridať jazdu": [m/nova/+page.svelte:350](../../src/routes/m/nova/+page.svelte) sends `null`
  for all fuel arguments.
- Home Assistant: `format_suggested_fillup_text`
  ([integrations.rs:19](../../src-tauri/core/src/commands_internal/integrations.rs)) returns
  "Plná nádrž" when no suggestion is necessary. It does not read `full_tank`.
- `dispatcher_async.rs:834, 1007, 1093` and `models.rs:1363` are test fixtures:
  `full_tank: false` with `fuel_liters: None`. That is not a partial fill-up.

### Tests that cover partial fill-ups

- Backend: `test_period_rates_partial_fillup_doesnt_close_period`,
  `test_fuel_remaining_with_partial_fillup`, `test_year_start_fuel_partial_tank_carryover`,
  `test_open_period_km_partial_fillup_doesnt_close` in
  [commands_tests.rs](../../src-tauri/core/src/commands_internal/commands_tests.rs);
  `test_closed_period_totals_partial_then_full` in
  [calculations/tests.rs](../../src-tauri/core/src/calculations/tests.rs).
- Integration: "should create a trip with partial refill" in
  [trip-management.spec.ts:190](../../tests/integration/specs/tier1/trip-management.spec.ts);
  `createTripWithPartialFuel` in [fixtures/trips.ts:135](../../tests/integration/fixtures/trips.ts);
  the `fullTank` option in [utils/forms.ts:189-227](../../tests/integration/utils/forms.ts),
  [utils/db.ts:177, 492](../../tests/integration/utils/db.ts) and
  [fixtures/seed-data.ts:182-198](../../tests/integration/fixtures/seed-data.ts);
  the selector in [utils/assertions.ts:107](../../tests/integration/utils/assertions.ts).
- The `fullTank: false` entries of the BEV fixtures in `fixtures/trips.ts` have no fuel.
  They are not partial fill-ups.

### Docs and decisions that describe partial fill-ups

- [BIZ-007](../../DECISIONS.md#biz-007-fill-up-detection) (fill-up = litres typed),
  [BIZ-029](../../DECISIONS.md) (the 20 % limit per fill-up period).
- [docs/features/magic-fill.md:59, 165](../../docs/features/magic-fill.md),
  [docs/features/trip-grid-calculation.md:24, 98, 114, 170](../../docs/features/trip-grid-calculation.md).
- [README.md:131](../../README.md) "Či išlo o plnú nádrž" and
  [README.en.md:131](../../README.en.md) "Whether it was a full tank".
- Mockups: [docs/mockups/jazdy.html](../../docs/mockups/jazdy.html) lines 293, 325, 402, 416, 418
  (legend, notes, the "Plná" checkbox in the edit row);
  [docs/mockups/mobil.html:197](../../docs/mockups/mobil.html) (the pill "Tankovanie 54.51 l, plná").

## Scope

- Remove the "Plná" checkbox, the `*` marker and the legend item on the PC grid.
- Remove "plná" / "čiastočná" on the phone card and the partial pill on the phone detail.
- Make the backend treat every fill-up as a full tank (create, update, cascade, preview,
  invoice assign).
- Simplify the period, fuel-remaining, open-km, suggested fill-up, closed-total and PHEV
  fuel logic to "every fill-up closes the window".
- Fix the `is_fillup` inconsistency in `last_consumption_rate`: after this task, any
  fill-up is a window boundary everywhere.
- Handle the existing partial rows (Q1, Q2).
- Remove the unused i18n keys and run `npm run i18n`.
- Update the tests, the docs and the decisions listed above.

## Out of scope

- `full_charge` (BEV / PHEV battery). It is a different flag with its own logic.
  Shared parts that must stay: the CSS class `.partial-indicator` (also on the charge
  marker, [TripRow.svelte:1062](../../src/lib/components/TripRow.svelte)), the key
  `trips.partialCharge`, and `mobile.trips.chargePartial`
  ([TripDetail.svelte:190](../../src/lib/components/mobile/TripDetail.svelte),
  [TripCard.svelte:56](../../src/lib/components/mobile/TripCard.svelte)).
- The Fuelio "Čiastočné GPS" flag (`partialGps`). It is a GPS match state, not a fill-up.
- The export footer formula (BIZ-033).

## Open questions for the user

**Q1. What happens to the one partial row of 2025-09-25 (19.67 L)?**
Numbers from `_tmp/prod/kniha-jazd.db` (2026-11-23). Limit: 6.12 l/100 km.

| Option | Data change | Consequence |
|--------|-------------|-------------|
| A. Set `full_tank = 1` (migration or manual edit) | One flag | The window splits in two. Window 1: 1037 km, 19.67 L = 1.90 l/100 km (37 % of TP). Window 2: 372 km, 65.14 L = 17.51 l/100 km (343 % of TP). Window 2 is far over the 120 % limit, so the 2025 grid shows a legal-limit warning. The closed-period year totals do not change. |
| B. Merge into the next full fill-up | 2025-09-25 ODO 50 352 gets 84.81 L and 129.17 EUR; the 1 km row loses its fuel | One window stays: 1409 km, 6.02 l/100 km, as today. But one fill-up of 84.81 L into a 66 L tank is physically not possible, and an auditor can see this. No code stops it: `cap_fillup_liters` ([statistics.rs:650](../../src-tauri/core/src/commands_internal/statistics.rs)) caps only suggestions, and `trips.rs` has no tank check. Two receipts stay on one trip, but the rule allows one FUEL invoice per trip (DECISIONS.md, multi-invoice). If the 1 km row is deleted, the odometer cascade (ADR-046) moves every later row by 1 km; keep the row without fuel to prevent this. |
| C. Keep old partial rows as they are; forbid new ones | None | The 2025 numbers do not change. The calculations must keep the partial branches for old rows, so the code does not get simpler. The UI must still show something for an old partial row (the `*` or a note). |
| D. Remove the fuel of the partial row | `fuel_liters = NULL` on the 1 km row | The window has 1409 km and 65.14 L = 4.62 l/100 km. 19.67 L and 32.83 EUR go out of the 2025 totals. The book no longer agrees with the receipts. |

Do not change production data until the user selects an option. Options A, B and D need
an upgrade note in CHANGELOG (`### Pokyny k aktualizácii`).

**Q2. What does the migration do in other deployments?** The image is public. Other
deployments can have many partial rows, and option A or B changes their rates without a
warning. Also: does a restore of an old backup run the migrations again, so that old
partial rows come back in? Select one: a data migration for all rows, a migration that
fails or warns when it finds a partial row, or no migration (option C).

**Q3. Drop the column, or keep it?** Drop `trips.full_tank` (a SQLite table rebuild,
`schema.rs`, `models.rs`, `db.rs`) or keep it and always write `1`. Keep is less risk for
the restore of old backups and for a downgrade to an older image.

**Q4. Where is the rule enforced?** The UI only, a backend `Err` for `full_tank = false`
with fuel, or also a DB `CHECK` constraint (needs a table rebuild).

**Q5. What happens to the RPC argument `full_tank`?** Remove it from `create_trip`,
`update_trip`, `create_trip_cascade`, `update_trip_cascade` and `preview_trip_calculation`,
or accept it and ignore it, or reject `false`. Removal breaks an old client that still
sends it, if serde denies unknown fields.

## Required steps from the project rules

- **Mockup first** (CLAUDE.md, rule 7). The change is visible: the "Plná" checkbox, the `*`
  marker and the legend item go away on the PC grid, and the phone card and detail change.
  Use `/mockup` on [jazdy.html](../../docs/mockups/jazdy.html) and
  [mobil.html](../../docs/mockups/mobil.html), mark the frames "Návrh (task 100)", and get
  approval before the plan.
- **Decision.** Add a BIZ entry with `/decision`: "every fill-up is a full tank". It amends
  BIZ-007 and changes the period rule of BIZ-029.
- **CHANGELOG.** Use `/changelog`. If a migration changes data (Q1 option A, B or D, Q2, Q3),
  add an upgrade note under `### Pokyny k aktualizácii`.
- **Plan.** Write `02-plan.md` with `superpowers:writing-plans` after Q1 to Q5 have answers.
  Backend tests first (TDD).

## Acceptance criteria

1. The PC grid has no "Plná" checkbox. A row with litres saves as a full tank.
2. The PC grid has no `*` fill-up marker and no "čiastočné tankovanie" legend item. The
   charge marker for BEV / PHEV still works.
3. The phone card and the phone detail show no "plná" / "čiastočná" fill-up state.
4. The backend cannot store a fill-up with `full_tank = false` through any RPC command
   (the exact behaviour comes from Q4 and Q5).
5. Every fill-up closes its window in `calculate_period_rates`, `calculate_fuel_remaining`,
   `get_open_period_km`, `calculate_suggested_fillups`, `calculate_closed_period_totals`,
   `get_worst_period_stats`, the PHEV fuel side and `last_consumption_rate`. Backend tests
   prove each rule.
6. The partial row of 2025-09-25 is handled as the user selected in Q1. The live instance
   is not changed before that.
7. The partial-fill-up tests are removed or rewritten. `cargo test --workspace`,
   `npm run check`, `npm run typecheck:tests` and the integration suite pass.
8. BIZ entry, CHANGELOG (with the upgrade note if data changes), the feature docs
   `magic-fill.md` and `trip-grid-calculation.md`, `README.md` and `README.en.md`, and the
   mockups are updated.
