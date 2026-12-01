**Date:** 2026-12-01
**Subject:** Phone manual trip with the same origin and destination: generate a loop of the typed km
**Status:** In Progress

## Problem

On `/m/nova`, the user chose the same place for "Odkiaľ" and "Kam" (trip
`10b2fdff`, "testovanie nav. aplikacie", 45 km). The phone then:

1. Asked the router for a route from the place to the same place. The router
   returned 0 km and 0 s.
2. Set the start time to the end time minus 0 min, so start = end.
3. Saved the 0 km line as a `direct` route (`save_manual_trip_route_internal`
   always used `RouteMode::Direct`).

The grid shows a map icon, but the map has no line. `/mapa` takes the saved
mode, so it shows the direct toolbar. "Prepočítať" routes A -> A again (0 km),
and "Cesta tam a späť" fails with `A round trip needs two different endpoints.`
No control can recover the route.

## Decisions

| Topic | Decision | Who |
|-------|----------|-----|
| A -> A on the phone | Generate a loop of the typed km, the same as `/mapa` does for an A -> A row (`mode_for`). Do not route A -> A. | User |
| km | The user types the km. The loop follows the km, not the reverse. | Claude, accepted |
| Start time | End minus the loop drive time, computed in Rust (ADR-008). A new end time recomputes the start and keeps the loop (the loop generator is random). | Claude |
| Mode on save | The backend takes the mode from the stored trip (`mode_for`), never from the client. An A -> A trip can no longer get a `direct` route from the phone. | Claude |
| Trip km on save | Stays as typed. `target_km` = trip km, as for a direct phone route. The `/mapa` save is not reused: it writes the route km back to the trip. | Claude |
| No loop candidates (outside Home and Bratislava) | Show the message, save no route. The user types the start and saves the trip. | Claude |
| The bad row of trip `10b2fdff` | Manual fix on the live instance ("Odstrániť mapu", reload, save the loop, fix the start). No migration. | Claude |

## Design

Screen "Pridať jazdu - rovnaké miesto (okruh)" of
[docs/mockups/mobil.html](../../docs/mockups/mobil.html), marked "Návrh (task 99)".

## Plan

1. Backend tests first (`mobile_tests.rs`):
   - same place, no km: loop mode, router not asked;
   - loop with km: one route with the waypoints, start = end minus the loop drive time;
   - loop outside the candidate areas: a failed estimate, not an `Err`;
   - start from the end and the drive time;
   - loop save: `mode = loop`, the generated waypoints, target = trip km;
   - A -> A save without waypoints: `Err`, no row.
2. Backend: `mode` on `ManualTripEstimate`, `waypoints` on `ManualRoute`,
   `get_manual_trip_loop`, `get_manual_trip_start`, `waypoints` on
   `save_manual_trip_route`.
3. Frontend `/m/nova`: loop state, km debounce, "Generovať znova", the hint,
   the loop waypoints on save.
4. Integration test in `mobile-manual-route.spec.ts`.
5. CHANGELOG, feature doc `docs/features/mobile.md`, mockup.

## Implementation

- Backend: [mobile.rs](../../src-tauri/core/src/commands_internal/mobile.rs)
  (`get_manual_trip_loop_internal`, `get_manual_trip_start_internal`, the loop branch
  of the estimate and of the save), `mode_for` made `pub(crate)` in
  [route_maps.rs](../../src-tauri/core/src/commands_internal/route_maps.rs), the RPC arms
  in [dispatcher.rs](../../src-tauri/core/src/server/dispatcher.rs) and
  [dispatcher_async.rs](../../src-tauri/core/src/server/dispatcher_async.rs).
- Frontend: [m/nova/+page.svelte](../../src/routes/m/nova/+page.svelte) (`isLoop`,
  `loopEstimate`, the loop effect with a 600 ms pause, the start effect,
  "Generovať znova"), [api.ts](../../src/lib/api.ts), [types.ts](../../src/lib/types.ts).
- Tests: 9 backend tests in
  [mobile_tests.rs](../../src-tauri/core/src/commands_internal/mobile_tests.rs), 2 RPC
  tests, 1 integration test in
  [mobile-manual-route.spec.ts](../../tests/integration/specs/tier2/mobile-manual-route.spec.ts).
- Docs: [docs/features/mobile.md](../../docs/features/mobile.md), BIZ-032 in
  [DECISIONS.md](../../DECISIONS.md), [CHANGELOG.md](../../CHANGELOG.md).
