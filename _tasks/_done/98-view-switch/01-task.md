**Date:** 2026-11-28
**Subject:** PC / phone switch: two icons at the top of the PC header and of the phone start page
**Status:** Complete

## Problem

The PC header had a link "Mobilná verzia" to `/m`, but only at 640 px or less.
On a wider screen, the user had to type `/m`. The phone start page had a text
link "Otvoriť tabuľku (PC)" at the bottom.

## Decisions

| Topic | Decision | Who |
|-------|----------|-----|
| Automatic redirect by the screen width | No. The phone pages are a subset (no edit, delete, fuel, invoices), so a redirect needs an exit and a saved choice. | User |
| Switch | Two icons, a monitor and a phone, no text. The icon of the current view is active. | User |
| Where | The right end of the PC header, at all screen widths; the bar of the phone start page only. | Claude, accepted |
| Old links | "Mobilná verzia" in the nav and "Otvoriť tabuľku (PC)" on `/m` are removed. | Claude, accepted |

## Design

Frame 1 of [docs/mockups/jazdy.html](../../../docs/mockups/jazdy.html) and screen 1 of
[docs/mockups/mobil.html](../../../docs/mockups/mobil.html).

## Implementation

- [src/lib/components/ViewSwitch.svelte](../../../src/lib/components/ViewSwitch.svelte):
  the switch, `tone="header"` on the dark PC header, `tone="surface"` in the phone bar.
- Tooltip and `aria-label`: `mobile.home.pcLink` ("PC verzia") and
  `mobile.home.phoneLink` ("Mobilná verzia").
- Test: [view-switch.spec.ts](../../../tests/integration/specs/tier2/view-switch.spec.ts).
