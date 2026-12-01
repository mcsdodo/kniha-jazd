# Decisions Log

Architecture Decision Records (ADRs) and business logic decisions. **Newest first.**

---

## 2026-11-17: UI Mockups as a Canvas

### ADR-067: The mockups artifact is a Design canvas, generated from the HTML files (amends ADR-063, ADR-064)

**Context:** The mockups artifact of [ADR-064](#adr-064-one-mockups-artifact-per-owner-its-uuid-outside-the-repo-amends-adr-063) shows one HTML file at a time. The owner wants all the screens as artboards on one claude.ai Design canvas, and the source must stay in git.

**Options considered:**
1. Edit the canvas by hand and copy the changes back to git - two sources, and a canvas edit is not reviewable in a diff.
2. Generate the canvas from the HTML files - one source, the canvas is a build output.
3. Keep the multi-file artifact - no artboards.

**Decision:** Option 2.
- [scripts/mockups-to-canvas.mjs](scripts/mockups-to-canvas.mjs) turns each frame (`section.frame`, `section.screen`) into one artboard `project/<data-board>.dc.html`, plus one intro and one open-points artboard per page. Each mockup file is one canvas page.
- Each frame has a fixed `data-board` name in the source. The canvas keys an artboard by its path, so a name from the title or the position would lose its comments and its position after a rename or an insert. The generator stops on a missing or a repeated name.
- The generator measures each frame in headless Chrome (webdriverio), so the artboard has the size of the source frame. It merges with the live `canvas.json`: notes and editor keys of the user stay.
- The canvas link replaces the old UUID in `KNIHA_JAZD_MOCKUPS_ARTIFACT`. The old multi-file artifact is deleted after the owner compares the two.
- Nobody edits the canvas by hand. A publish over a hand edit is refused. Then the change goes into the HTML file, and the generator runs again.

**Reasoning:** The HTML files, GitHub Pages and [scripts/mockup-drift.sh](scripts/mockup-drift.sh) do not change. On 2026-11-17 the layout of all 80 artboards (position, size, colour and font of each element) was the same as in the source files, in the light and in the dark theme. The generator has no dependencies, so its tests run in the `test:unit` job, which has no `npm ci`.

---

## 2026-11-08: Fuelio Merge and Join

### BIZ-066: A manual join of missing rows is a page step, and the backend decides what can join

**Context:** The user wants to join missing rows in the Fuelio list and add them as one trip. The merge fields change the whole report, so they are too wide for one case.

**Options considered:**
1. Checkboxes and one button - harder on the phone, and it needs a check that no drive lies between the selected ones.
2. A per-row action that joins the row with the next row in time - the rows are always neighbours.
3. Joins saved in the database - a new table for a step that lasts until "Pridať".

**Decision:** Option 2, not saved.
- The page sends a list of drive ids with `get_fuelio_crosscheck`. A row whose last drive is in the list joins the next row. `join_rows` in the backend makes the joined row and sets `canJoinNext` and `joined` (ADR-008).
- Two rows can join only if both are missing and no logbook trip lies in the stop between them. Such a trip would overlap the new trip.
- An ignored row is skipped and stays a row of its own: the user said that it is not a logbook drive. A row that a page filter hides is included: the backend does not know the filters, and the km must be complete.
- A trip with an end time allows a stop up to its own duration in the passes 1 and 2. Without this, a one-way trip added from a joined row splits into rows again.

**Reasoning:** The add commands already take several drives, so a join needs no write path. A join only decides what the next "Pridať" sends, so a saved state has no use. On the production data of 2026, the new stop rule changed no row for either vehicle, at the default rules and at a gap of 140 min with 0 km.

### BIZ-065: A merge distance below 300 m counts as 300 m (amends [BIZ-027](#biz-027-fuelio-drives-are-the-reference-of-the-cross-check))

**Context:** A missing chain joins two drives only if the stop is within the gap and the second drive starts within the distance. The live settings had `mergeJumpKm: 0`. A parked car does not restart at the exact GPS point: on 2026-11-07 the second drive started 38 m from the end of the first. So the check failed at any gap, and the user saw that "Spojiť pri prestávke do (min)" had no effect. On the production data of 2026 with a gap of 140 min, the report had 485 rows at 0 km, 216 at 0.05 km and 199 at 2 km.

**Options considered:**
1. 0 km means no distance limit, like "0 = bez limitu" of the loose share - two drives in different towns can then join.
2. A floor at the GPS error of a parked car - 0 km means "the same place".
3. Refuse 0 on the page - the saved value stays, and the input still has no useful low values.

**Decision:** Option 2. `missing_chains` uses the larger of `MergeRules::max_jump_m` and `MIN_JUMP_M` (300 m). The passes 1 and 2 do not check the distance, so they do not change.

**Reasoning:** A literal 0 m can never pass on GPS data, so it has no use. "The same place" is what a user who enters 0 means. 300 m is the value that [BIZ-031](#biz-031-a-new-trip-preselects-a-place-only-within-300-m-and-a-new-place-is-always-offered) uses for the GPS error at a parked car. The constant is separate, because BIZ-031 is a rule for a place of a new trip.

---

## 2026-11-06: UI Mockups (Task 95)

### ADR-064: One mockups artifact per owner, its UUID outside the repo (amends ADR-063)

**Context:** [ADR-063](#adr-063-a-visible-ui-change-goes-into-the-page-mockup-first) published each page file to its own private claude.ai artifact. The repo is public, but it held the 7 artifact links in the registry table and in the nav bar of each page file. Another person who clones the repo cannot open these links: a new artifact is private to the person who publishes it. A script in each file also rewrote the nav links to the local files outside claude.ai.

**Options considered:**
1. One artifact per page, with a gitignored map from each file to its UUID.
2. One artifact for the whole [docs/mockups/](docs/mockups/README.md) folder per owner, with its UUID in `.claude/settings.local.json`.
3. No artifact. The owner reviews on a local server or on GitHub Pages.

**Decision:** Option 2.
- One private artifact holds all the files of the folder, with `index.html` as its start page. The nav bar uses plain relative links (`mobil.html`). The rewrite script is removed.
- The UUID of the artifact is in the env var `KNIHA_JAZD_MOCKUPS_ARTIFACT` in the gitignored `.claude/settings.local.json`. The `mockup` skill reads it from that file. If the key is not there, the skill publishes a new artifact from the folder and adds the key.
- A publish sends only the changed files. The artifact keeps the other files.
- The registry table has no artifact column. No repo file holds an artifact link or UUID.
- A local server (`python3 -m http.server` on `docs/mockups/`) is only for a user who asks for it, or for whom the artifact does not open.

**Reasoning:**
- A test artifact on 2026-11-06 showed that a link click opens the next file in the claude.ai viewer. A comment sent to Claude reached the session, and its anchor named the file. So one artifact keeps the review and the comments of ADR-063.
- One UUID per owner fits in one env var. Option 1 needs 7 values and a new key for each new page.
- Option 3 loses the comments that reach the session. On 2026-11-06 the LAN address of the dev VM did not open from the owner's PC; only Tailscale did.
- Relative links work the same in the artifact, on GitHub Pages and from a clone.

**Consequences:** The artifact is per owner (the claude.ai account), but the UUID is stored per checkout. On a second machine, the owner copies the env var line, or the skill publishes a second artifact. The 7 per-page artifacts of ADR-063 are no longer used. The owner can delete them in claude.ai. The env var loads at the next session start, so the skill reads the file and not the environment.

### ADR-063: A visible UI change goes into the page mockup first

**Context:** The phone pages (task 93), the route alternatives (task 94) and the odometer on the phone trip card (commit `5247a3b`) were drawn in a claude.ai artifact before the code. The user reviewed the frames, and the code followed them. The PC pages had no mockups, and no skill made the mockup a step of a task.

**Options considered:**
1. HTML only in a private claude.ai artifact, with a registry of links in the repo.
2. HTML in the repo as the source, published to the artifact for review.
3. One artifact per task with only the changed frames.
4. A CI check that fails a commit which changes a screen but not its mockup file.

**Decision:** Option 2, without option 4.
- Each page has one mockup file in [docs/mockups/](docs/mockups/README.md): one frame per screen state, English notes in STE, invented data. The file is the source. The private claude.ai artifact of the page is its published view, where the owner reviews it and sends comments to Claude. Change the file, then publish it with `publish_files`; never edit the artifact directly.
- A visible change is drawn first, in place, marked "Návrh (task NN)", and the user approves it before the plan. `01-task.md` links the frames under `## Design`. After the merge, the mark goes away. A dropped feature restores the file from git.
- The mockup notes own the UI behaviour. The feature docs own the technical part. A note gives a value only if the screen shows it or its code is in a source path of the page; a backend value is named by its BIZ/ADR id or its constant.
- The `mockup` skill carries the steps. `/task-plan`, `/plan-review`, `/verify` and `/move-to-done` call it or check it. [scripts/mockup-drift.sh](scripts/mockup-drift.sh) lists the commits that changed a screen after the last change to its mockup file, and `/verify` shows that list. The post-commit hook reminds after a commit that changes a `.svelte` page or component but no mockup file.

**Reasoning:**
- In the repo, a mockup change is in the same diff as its code, git gives the history and the restore, and the notes sit next to the feature docs, so one change can update both. Anybody can open a file from a clone. With the HTML only on claude.ai, the notes and the feature docs drifted apart with nothing to see it, and an old version could not be restored by the tools.
- The artifact stays, because the owner reviews there and the comments reach the session.
- One artifact per page keeps one link per screen; a per-task artifact adds a copy step.
- No CI check: the owner chose the commit reminder and `/verify` only.

**Consequences:** The artifact can lag the file until a session publishes it; the skill publishes after each change. GitHub shows an `.html` file as source, so GitHub Pages serves `docs/` from `main` (plain files, `docs/.nojekyll`), and a reader opens `https://mcsdodo.github.io/kniha-jazd/mockups/<file>`.

---

## 2026-11-05: Year Deviation Base

### BIZ-033: The app shows the year deviation from the closed periods (amends BIZ-029)

**Context:** [BIZ-029](#biz-029-the-20--limit-applies-to-each-fill-up-period-the-headline-shows-the-year) made the app headline "Odchýlka" the export footer value: year fuel / year km as % of TP. "Spotreba" next to it uses the closed fill-up periods only (`avg_consumption_rate`), because the km after the last fill-up have no fuel yet and their consumption is not known. So the two values had different bases. On the production data of 2026-11-05: "Spotreba" 5.88 l/100 km, but the deviation 114.3 % came from 1110.23 l / 19 043 km = 5.83. The open km lower the deviation. The phone trip list also showed the worst period as a pill with the hint "Najhoršie obdobie medzi tankovaniami", which the user read as the explanation of the year value.

**Decision:**
- The user tracks two things: each fill-up period must stay within 120 % of TP (a warning when one does not), and the year overall. The worst period as a number of its own is not shown.
- `TripStats.overall_deviation_percent` = `avg_consumption_rate / TP x 100`, from the closed periods only. None without a closed period. The PC headline, the phone start page and the phone trip list show it.
- The phone trip list shows the year deviation in the pill and a warning line when a period is over the limit. The worst-period pill and its hint are removed.
- The export footer does not change: it keeps year fuel / year km from its printed totals.

**Reasoning:** The year value and "Spotreba" must use one base, or the page shows two numbers that do not agree. The closed periods are the only base with known consumption. The export footer is a different case: it prints the year km and fuel, and an auditor must be able to recompute its average from those two printed totals. So the app and the export differ while the year has an open period. If the last trip of the year is a full fill-up, they are equal.

---

## 2026-11-05: Phone Pages (Task 93)

### BIZ-032: The phone manual entry fills the origin, the start and the km

**Context:** On the phone, a trip is usually typed at its end, in the car. The first version of [/m/nova](./src/routes/m/nova/+page.svelte) asked for the end time, then "Kam", then "Odkiaľ", and the user typed the km. "Moja poloha" on "Odkiaľ" gave the wrong point, because the phone is at the destination. A new "Odkiaľ" place had no position, so the route and the start time did not work for it.

**Decision:**
- The page asks "Odkiaľ" first, then "Kam". Both ends use the same picker: an existing place, or a new place. A new place gets its position from the phone GPS (source `manual`) or from an address search (source `geocoder`). Without a position, the trip cannot be saved.
- "Odkiaľ" starts with the destination of the vehicle's last trip that starts before the end time (`get_manual_trip_defaults` in [mobile.rs](./src-tauri/core/src/commands_internal/mobile.rs); equal starts: the higher odometer is the later trip). A place that the user chose stays when the end time changes.
- "Koniec" starts at now. The user can set another time; "Teraz" sets now again.
- When both ends have a position, the backend computes the route (`get_manual_trip_estimate`). It fills "Začiatok" (the end minus the drive time) and the km, rounded with `trips::logbook_km` like a Fuelio drive. A value that the user typed stays.
- Task 99 (2026-12-01): the same place as "Odkiaľ" and "Kam" is a loop, as on `/mapa` (`mode_for`). The estimate does not route it. The user types the km; the backend generates a loop of that km (`get_manual_trip_loop`) and fills "Začiatok" from the loop drive time. The km stays as typed. A new end time keeps the loop and moves only the start (`get_manual_trip_start`). The saved route takes its mode from the trip, never from the browser.

**Reasoning:** Each trip usually starts where the last one ended, so the origin is known in most cases. The route km and the drive time are the best values that the app has; the user corrects them when the real drive was different. Two sources for a position cover both cases: the user is at the place now, or the place is somewhere else. For A -> A the router gives 0 km and 0 min, so the first version set the start to the end and saved a 0 km direct route that `/mapa` could not make again (trip of 2026-12-01). A loop has no "real" route to measure, so the km is the input there.

### BIZ-031: A new trip preselects a place only within 300 m, and a new place is always offered

**Context:** The Fuelio "Pridať" dialog preselected the nearest place, at any distance. In a city, the nearest place is often a different address in the same street. The user then saved a trip to the wrong place, or did not see that the drive ended at a place that is not in the book.

**Decision:** For a new trip from a Fuelio drive (PC and phone) and on the phone manual page, the backend preselects the nearest place only if it is within 300 m of the GPS point (`PLACE_PRESELECT_RADIUS_M` and `preselect_id` in [fuelio_cmd.rs](./src-tauri/core/src/commands_internal/fuelio_cmd.rs)). If no place is that close, the end opens as a new place. "+ Nové miesto tu" is always offered, also when a place matched. A new place gets the typed name and the GPS start or end of the drive as its position (source `manual`). If the trip insert fails, `add_fuelio_trip` removes the new places again.

**Reasoning:** 300 m is larger than the GPS error at a parked car and smaller than the distance between two addresses in most streets. The 2 km place radius of the cross-check (`PLACE_RADIUS_M` in [matching.rs](./src-tauri/core/src/fuelio/matching.rs), [BIZ-027](#biz-027-fuelio-drives-are-the-reference-of-the-cross-check)) is a match tolerance, not a place identity. In a city, a second address can be within 300 m of a known place, so the user must be able to add a new place also when one matched.

---

## 2026-10-29: Fuelio Loose Match

### BIZ-030: A loose match needs a share of the trip km (amends BIZ-027)

**Context:** The loose pass of [BIZ-027](#biz-027-fuelio-drives-are-the-reference-of-the-cross-check) accepted any chain that touched a trip place within 3 h, up to 150% of the trip km. Home is a place of most trips, and the 5 km radius covers the whole home town. On the production data, 40 of 44 loose matches were city drives of about 3 km. A 96.6 km drive home went to the 218 km trip before it, which had a complete match already. A loose row had only "Prepísať", so the user could not add that drive again after deleting its trip.

**Options considered:**
1. "Pridať" on a loose row only - fixes the add, but the wrong matches stay.
2. Skip trips that have a complete match - removes only 4 of the 44 loose matches.
3. A minimum share of the trip km - removes 40 of the 44.
4. Remove the loose pass.

**Decision:** Options 1 and 3. A loose chain must have at least `MergeRules::loose_min_km_pct` of the trip km (default 50%, `0` = no minimum). The user sets the value on the Fuelio page; the server saves it with the other filters (`looseMinKmPct`). A loose row also offers "Pridať". "One trip can get two rows" in BIZ-027 is now true only with a low share.

**Reasoning:** A real fragment of a trip is a large part of it (a split drive, GPS that started late). A short drive that only starts near a trip place is a separate drive. The right share depends on how the user drives, so it is a page field. "Pridať" on a loose row keeps a way out when the heuristic is wrong.

---

## 2026-10-16: Excel Export

### BIZ-029: The 20 % limit applies to each fill-up period; the headline shows the year

**Context:** The app headline "Odchýlka" showed the worst fill-up period as % above TP (19.97 % for a real year). The export footer "Odchýlka od TP" showed the year average as % of TP (115.2 % for the same year). Commit `8ab4816` (2026-01-21) moved the headline to the worst period with the note "each window is separately auditable", but no decision entry recorded the rule, and BIZ-003 does not say per period or per year.

**Decision:**
- Legally, EACH fill-up period must stay within 120 % of TP (confirmed by the user). The over-limit warning, the compensation banner and the suggestions keep the worst period (`margin_percent`, `is_over_limit`).
- The headline value is the year as a whole: `TripStats.overall_deviation_percent`, computed by `ExportTotals::calculate`, so the app and both exports show the same number. The headline keeps the warning style from the per-period check.

**Reasoning:** The per-period rule is what the law checks, so the warning must not weaken to an average. The headline is a summary of the year, and the printout already summarizes the year. One function for both values keeps them equal.

---

### ADR-062: The xlsx export shares one table model with the printout and has no formulas

**Context:** A tax audit (daňová kontrola) can ask for the logbook in a form that an auditor can sort, filter and sum. The print export ([Task 92](./_tasks/92-excel-export/)) gives only HTML for a PDF. The Excel file is legal evidence too, so it must not show a value, a row or a total that the printout does not show.

**Options considered:**
1. Excel formulas for the totals and the consumption - the auditor sees how a number comes about.
2. Fixed values from the backend, with number formats - the file shows only what the backend calculated.
3. A second, separate xlsx renderer that copies the column rules of `generate_html`.
4. One shared table model (`export_table.rs`) that both renderers read.

**Decision:**
- Option 2: no formulas. A number cell holds the exact backend value; its number format shows the decimals of the printout. So SUM over a column adds the exact values, not the rounded texts. The user chose exact values over rounded values.
- The printout rounds the way a spreadsheet shows a number format (`format_decimals`: 15 significant digits, then half away from zero). Rust's `{:.N}` rounds ties to even, so 40.25 printed as "40.2" while the cell showed "40.3". At such a tie the printout now shows the same text as the cell.
- Option 4: `build_export_table` decides the columns, the row order and the typed cells (`CellValue`). `generate_html` and `generate_xlsx` only render it. `build_export_data` builds the `ExportData` for both commands, so the settings (`export_normalized`, hidden columns, sort direction) apply the same way.
- The route maps go on sheet 2, with the same "Príloha č. N - záznam č. M" heading and the OSM attribution.
- `export_xlsx` returns `{ fileName, base64 }` over the existing JSON-RPC. There is no binary HTTP route.

**Reasoning:** The backend calculates the consumption per fill-up period (ADR-008). A formula that the auditor reads differently from the app gives two values for one fact in a legal record. Two renderers with their own column rules drift: the print export guards each hideable column in three places today, and the model removes that. Golden files pin the printed HTML byte for byte, so the refactor could not change the printout. Base64 over JSON-RPC is the same path that already carries the map images of the HTML export, so a new route gives nothing.

**Trade-offs accepted:** The auditor can see more decimals in the formula bar than the printout shows. SUM over the fuel or cost column is not always the footer total: `ExportTotals` skips rows with 0 km, but the table shows their liters and costs. The printout had the same difference before this change. A printout made before this change can differ in the last digit at a tie value. A year with many maps gives a large file (about 700 KB per map).

---

## 2026-10-13: Fill-up Cap Near the Tank Size

### BIZ-028: A suggested fill-up stays below the tank size

**Context:** "Návrh tankovania" and Magic Fill suggest `km x TP x random(1.05, 1.20) / 100` liters. Nothing limits the result. On prod, the Mercedes (tank 66 L, TP 5.1) had an open period of 1234 km, so each suggestion was 66.08 to 75.52 L, which is more than the tank holds. The 105% floor is not possible for a period this long: 66 L over 1234 km is at most 104.9% of TP. Of 76 real full-tank fill-ups, the maximum was 65.49 L and only 13 were 64 L or more.

**Decision:** `cap_fillup_liters` in `commands_internal/statistics.rs` applies to both suggestions:

1. If the raw suggestion is <= 96% of `tank_size_liters`, it does not change.
2. If it is more, the suggestion is a random value from 90% to 96% of the tank (59.4 to 63.36 L for 66 L). The rate is calculated from the capped liters.
3. If the vehicle has no tank size, there is no cap.

**Reasoning:** A full 66 L fill-up almost never happens, so the ceiling is a realistic fill, not the tank size. The band keeps the values different each time, the same as the random multiplier. The fractions of the tank work for each vehicle. Near the cap the rate can drop below 105% of TP, or below TP. That is legal (BIZ-003 limits only the 120% side) and matches the data: the car drove the period on one tank.

---

## 2026-10-12: Fuelio Timer Sync

### ADR-061: The server syncs Fuelio from Dropbox on a timer

**Context:** The Fuelio files reached `<DATA_DIR>/fuelio` only when the user clicked "Synchronizovať z Dropboxu". The user wants the sync to run on its own when Dropbox is set.

**Options considered:**
1. A cron job outside the app that calls `sync_fuelio_dropbox` - each operator must set it up.
2. A timer in the server process, on by default, with an env var for the period.

**Decision:** Option 2. If the three `DROPBOX_*` secrets are set, `spawn_periodic_sync` syncs at start and then every `FUELIO_SYNC_INTERVAL_MINUTES` (default 60; `0` = off; blank or bad = 60). It syncs the current local year, and in January also the last year. The timer starts in `web/src/main.rs`, not in `HttpServer::start`. A process-wide mutex in `sync_year` lets one sync run at a time, so the button waits for a timer sync. A failed timer sync writes a line to stderr and the timer continues.

**Reasoning:** A repeat sync costs one listing, so 60 minutes is cheap and keeps the page current. A drive of 31 December can reach Dropbox in January, and a sync of the current year only would never copy it. The server tests call `HttpServer::start`, so a timer there would start in each test. Without the mutex, the button and the timer download the same files twice and can report false failures from the shared `.part` name. The app has no logger, so `log::warn!` output goes nowhere. The env-pinned integration suite sets the interval to `0`, because its dummy secrets must not reach the real Dropbox.

---

## 2026-10-09: Route Map Editing

### ADR-060: An edited loop stays a loop (amends ADR-040)

**Context:** [ADR-040](#adr-040-the-waypoint-editor-is-mode-agnostic) made `reroute()` set `mode = 'direct'` on the first edit, so an edited loop became a direct route. The page then sent the closed loop list to `route_direct` with `round_trip: false`, and the [ADR-041](#adr-041-round-trip-normalisation-is-symmetric-and-lives-entirely-in-rust) normaliser cut the closing point: a dragged loop ended at its last via. A loop has no resolved endpoints, so the "endpoint missing" banner also appeared. A patch that ticked "tam a späť" kept the line closed, but Prepočítať, Save, reopen and Retry then turned the loop into a two-leg A -> last via -> A round trip, or failed with "A round trip needs two different endpoints".

**Options considered:**
1. Edited loop = direct + round trip. Every later step (two-leg Prepočítať, turnaround on reopen, Retry) needs a loop special case.
2. Edited loop stays a loop. Only the edit request is new.

**Decision:** Option 2. A drag, insert or remove on a loop keeps `mode = 'loop'`. The page sends the OPEN line to `route_direct` with `roundTrip: true`, and the backend appends the way back to the start. The proposal keeps `mode: 'loop'`, so Save stores a loop (closed list, `round_trip` false), and the page keeps the loop controls. Retry after a failed edit repeats the edit. The handles get roles: pin A = the origin (a loop's start and end, drawn once), pin B = the destination or the turnaround, numbered circles = vias. A moved via loses its name and dataset node; a moved endpoint keeps the trip place name, and a save never writes the trip's places or the place book.

**Reasoning:** The escape hatch of ADR-040 still works (drag a loop into shape), but the result keeps its shape through every later step. Option 1 put the meaning "this round trip is really a loop" into a checkbox that has a different meaning (two legs, a turnaround), and each of the five bugs the review found came from that mismatch.

---

## 2026-10-08: Fuelio Cross-Check

### BIZ-027: Fuelio drives are the reference of the cross-check

**Context:** [Task 90](./_tasks/90-fuelio-crosscheck/01-task.md) compares the GPS drives of the Fuelio app with the logbook. The question is "which drive is missing in the logbook".

**Decision:**

1. **Fuelio is the reference.** Each row is a run of drives. A logbook trip without a drive is not listed, because that is normal (Fuelio does not record every drive).
2. **Three passes:** complete runs first, then partial runs, then loose matches for the drives that are left. The partial and loose passes stay within 3 hours of the trip. One trip can get two rows (a match and a loose fragment). A loose match needs a share of the trip km since BIZ-030. Each drive is in exactly one row.
3. **A drive belongs to the local year of the epoch in its file name.** The page and the Dropbox sync use the same rule. Each year is checked alone: a drive on 31 December cannot match a trip on 1 January (a known limit).
4. The thresholds are the constants in `fuelio/matching.rs`. [docs/features/fuelio.md](./docs/features/fuelio.md) explains them. They were tuned on the production data.

**Reasoning:** A list of trips without a drive would be long and say nothing. The greedy passes are simple to explain, and the real cases that set the 3-hour window are tests in `matching_tests.rs`.

### ADR-059: A loop starts at the trip's place; candidate sets are per area

**Context:** Loop mode always started at home node 0 of the bundled 67-node set. A "Bratislava -> Bratislava" trip got a loop around the home town. The genetic algorithm does not depend on the area: it needs points with the start at index 0 and a driving-distance matrix between them. [Task 91](./_tasks/91-loop-generator-bratislava/01-task.md).

**Decision:**

1. The loop anchor is the trip's origin place, with its position from the place book. A loop row has origin = destination.
2. The anchor selects one candidate set by straight-line distance, in [areas.rs](./src-tauri/core/src/route_map/areas.rs): home node 0 within 5 km gives the bundled home set; the Bratislava centre within 18 km gives the 17 city districts. Any other place gives the `NO_LOOP_CANDIDATES` error.
3. A non-home set has the anchor itself at index 0. Its matrix comes from one OSRM `/table` call at generation time (18 points), also when Sygic is the selected provider. A missing matrix cell is an error.
4. No cache. One `/table` call costs about 0.3 s, and loop mode already needs OSRM for `/route`.
5. A saved loop records the version of the set it came from, found from its start point.

**Reasoning:** The real anchor makes the loop start and end at the place in the logbook, not at a district centre. Bundled points need no runtime dependency on Overpass, which returned 504 under load during the design. A national list of settlements was not needed: the user asked for Bratislava only. A new area is a new candidate file plus one branch in `loop_area`.

**Related:** [ADR-040](#adr-040-the-waypoint-editor-is-mode-agnostic); [ADR-029](#adr-029-waypoints-persist-as-coordinates-not-dataset-indices); [docs/features/route-maps.md](./docs/features/route-maps.md).

---

### ADR-058: Only the Dropbox secrets turn Fuelio on

**Context:** The Fuelio page writes trips (Prepísať, Pridať). The drives come from Dropbox into `<DATA_DIR>/fuelio`.

**Decision:** Fuelio is on only when `DROPBOX_APP_KEY`, `DROPBOX_APP_SECRET` and `DROPBOX_REFRESH_TOKEN` are all set. Without them, the nav hides the page and the server refuses every Fuelio command, even when `<DATA_DIR>/fuelio` holds drives. `FUELIO_DROPBOX_FOLDER` is optional; empty means `/Apps/Fuelio/routes`.

**Reasoning:** The operator decides that Fuelio is part of a deployment by setting the secrets. A folder that happens to exist in the volume must not turn on a page that writes trips.

**Related:** [BIZ-027](#biz-027-fuelio-drives-are-the-reference-of-the-cross-check); [docs/features/fuelio.md](./docs/features/fuelio.md).

## 2026-10-05: Home Place and Read-Only MCP

### ADR-057: A read-only MCP endpoint at `/mcp`, stateless and read-only by construction

**Context:** An AI assistant must read the logbook to find business trips. `POST /api/rpc` has no auth and accepts write commands, so the assistant must not use it. [Task 89](./_tasks/_done/89-home-place-mcp/01-task.md) adds a separate surface that can only read. See [ADR-008](#adr-008-remove-frontend-calculation-duplication) for the rule that logic stays in Rust.

**Decision:**

1. **Transport.** `/mcp` is served on the existing Axum server with `rmcp` 3.5, over streamable HTTP. The service is stateless: `legacy_session_mode(false)`, `NeverSessionManager`, `json_response(true)`, no SSE keep-alive. The router mounts `/mcp` before the SPA fallback, in both branches.
2. **Read-only by construction.** The `mcp` module holds only a `LogbookReader` (`commands_internal/journeys_cmd.rs`). The reader keeps its `Database` private and has three reads. The test `mcp_read_path_has_no_write_access` reads the source of `mcp/` and `journeys_cmd.rs`. It accepts only the names in the allowlist `ALLOWED_READS`. A new function must be added to the list on purpose. The type `Database` may appear only as the import and as `db: Arc<Database>`, so no handle can hide under another name (code review, 2026-10-05).
3. **No auth**, the same as `/api/rpc`.
4. **Host check off.** `rmcp` accepts only loopback `Host` headers by default. Behind a reverse proxy the host is the public name, so the default rejects every request. The service calls `disable_allowed_hosts()`. `/api/rpc` has no host check and can write, so a read-only `/mcp` adds no new risk.
5. **`vehicle_id = None` means all vehicles.** `is_active` marks only the vehicle selected in the UI, so it is not a filter.
6. **Output.** Each tool returns a JSON object (`vehicles`, `trips`, `home_place` with `journeys`), because MCP `structuredContent` must be an object.
7. **Errors.** Bad input (a date that is not `YYYY-MM-DD`, `date_from` after `date_to`, an unknown vehicle), "no home place" and a database error are tool results with `isError: true` and the message as text. The model must read the message, for example the hint about the Miesta page, and some clients do not show a JSON-RPC error to the model. The first version used `invalid_params`; the code review of 2026-10-05 changed it. A JSON-RPC error is only for a protocol fault.
8. **Blocking work.** Each read runs in `tokio::task::spawn_blocking`, the same as `rpc_handler`.
9. **Build.** `rmcp` 3.5 needs Rust 1.88. `Dockerfile.web`, the workspace `rust-version` and `CONTRIBUTING.md` use 1.88.

**Reasoning:** A stateless service has no session ID to lose: a client that cached an ID keeps working after a restart. A guard that fails closed is more reliable than a review of each change, because the assistant must not be able to change a legal document. The tools call the core reads directly, so there is one code path and no write command is in reach.

**Related:** [BIZ-026](#biz-026-journeys-away-from-home); [docs/features/mcp-endpoint.md](./docs/features/mcp-endpoint.md); [docs/features/server-mode.md](./docs/features/server-mode.md); [ADR-008](#adr-008-remove-frontend-calculation-duplication).

### BIZ-026: Journeys away from home

**Context:** The assistant needs journeys, not trip rows. A trip row is one leg. The app had no home place. [Task 89](./_tasks/_done/89-home-place-mcp/01-task.md) adds one, on top of [task 88](./_tasks/_done/88-places-as-entities/01-task.md).

**Decision:**

1. **Home.** One place can have `places.is_home = 1`. A partial unique index allows only one. A leg endpoint is home if its place ID is the ID of that place. The match is by ID, not by text.
2. **Order.** The legs of one vehicle are sorted by `start_datetime`, then by `odometer`.
3. **Start and end.** A journey starts at a leg from home to a place that is not home. It ends at the next leg from a place that is not home to home. The journey `start` is the start of the first leg. The journey `end` is the arrival of the return leg (its `end_datetime`). If the return leg has no end time, the `end` is its start. `nights` is the count of calendar days from the start date to the end date. The first version used the start of the return leg as the `end`. The operator corrected this on 2026-11-03: the end must be the arrival home, because the travel order uses it. A return leg that arrived after midnight had one night too few.
4. **Day trip.** A single leg from home is never a journey if its saved map has `round_trip = true`, or if the next leg starts at home.
5. **Loop.** A leg from home to home is never a journey.
6. **Incomplete journey.** A chain with no return leg is incomplete (`complete = false`, `end = null`, `nights = null`). This happens when the chain is open after the last leg of the vehicle. It also happens when a chain of **two or more legs** meets a new leg from home (a new departure or a home to home loop). A **single leg** followed by a leg from home is a day trip. The user decided this on 2026-10-05.
7. **Other legs.** Legs outside a chain are ignored.
8. **Overlap.** The grouping reads all legs of the vehicle and filters the journeys after. A journey that overlaps the date range is returned, also when it starts before `date_from`. A broken chain (rule 6, second case) lasts until the day of the leg from home that broke it: the car left home again, so the chain cannot reach a later range. Only the chain that is open after the last leg of the vehicle is open towards the future. The code review of 2026-10-05 found that the first version left every broken chain open, so a journey from March 2025 showed in every later range.
9. **No home place is an error**, not an empty list. An empty list would look like "nothing to check".
10. **No accounting rule.** The app does not decide which journey needs a travel order. The consumer applies its own rule to `nights` and `total_km`.

**Reasoning:** The home match by ID follows [ADR-055](#adr-055-places-are-entities-trips-and-routes-reference-them-by-id): a rename cannot break it. A round-trip map is a day trip because it goes there and back on one row. A chain of two or more legs is a real trip that lost its return leg, so the data must show it as incomplete and not hide it. An accounting rule changes by law and by firm, so it stays outside the app.

**Related:** [ADR-057](#adr-057-a-read-only-mcp-endpoint-at-mcp-stateless-and-read-only-by-construction); [docs/features/mcp-endpoint.md](./docs/features/mcp-endpoint.md); [docs/features/place-book.md](./docs/features/place-book.md).

---

## 2026-10-05: Places as Entities

### BIZ-025: A trip accepts only an existing place

**Context:** A trip held two free-text strings. Any typo made a new place. A rename touched one trip only. [Task 88](./_tasks/_done/88-places-as-entities/01-task.md) makes a place a record.

**Decision:**

1. A trip stores `origin_place_id` and `destination_place_id`. The backend accepts only the ID of an existing place. An unknown ID is an error. The trip form offers only places from the Miesta tab.
2. A rename changes `places.name` and applies to all trips, also in past years that were printed. The old text is not kept.
3. A rename or add that gives a name with the same `normalised_name` as another place is an error. There is no merge.
4. A delete needs zero trips that use the place. If a trip uses the place, the delete fails. The routes of a deleted place go with it.

**Reasoning:** The logbook is legal evidence. One place must have one name in every row, and a person must choose a place on purpose. A silent merge could join two real places, so a collision is an error and the person decides. A rename that skips old years would show two names for one place. The name in a printed export can change after the print, and this is the accepted cost.

**Related:** [ADR-055](#adr-055-places-are-entities-trips-and-routes-reference-them-by-id); [docs/features/place-book.md](./docs/features/place-book.md).

### ADR-056: The places migration uses a SQLite function registered from Rust

**Context:** The migration must group the old trip strings with the same fold that `places::normalise` uses. Plain SQL cannot do that fold. A second copy in SQL could drift from the Rust one.

**Decision:**

1. `db::prepare_connection` registers the SQL function `kj_normalise` on every connection, before the migrations run. It calls `places::normalise`. The migration is plain SQL and uses the function. Only the app can run it: `diesel migration run` from the CLI fails with "no such function: kj_normalise".
2. Foreign keys are ON by default, because the bundled SQLite is built with `SQLITE_DEFAULT_FOREIGN_KEYS=1`. `DROP TABLE trips` would cascade into `trip_routes` and `paperless_trip_links`. The migration copies both into TEMP tables around the drop and copies them back. It never turns the pragma off.
3. The place name is the spelling with most uses. A tie goes to the byte-wise smaller spelling. Places that no trip names stay as places.
4. A route is kept only if a trip uses its place pair. Routes that no trip uses are dropped. If several routes collapse onto one place pair, the migration keeps the row with the exact strings of the latest trip on that pair, else the first by `id`.
5. A blank origin or destination becomes the shared place `Neznáme miesto`. The trip keeps a target, and the migration does not drop it.
6. The trip insert uses a LEFT JOIN. A key with no place gives NULL, and the NOT NULL column aborts the transaction. A trip is never dropped without notice.

**Reasoning:** One fold in Rust means the migration and the app always agree on what is the same place. The TEMP copy is safer than a pragma change, because the pragma has no effect inside a transaction. The route rules keep the data that a trip can show and drop the rest, which no screen used. The migration is one-way, and `down.sql` cannot bring back the other spellings.

**Related:** [ADR-055](#adr-055-places-are-entities-trips-and-routes-reference-them-by-id); [migrations.md](./.claude/rules/migrations.md); [CHANGELOG.md](./CHANGELOG.md) (upgrade notes).

### ADR-055: Places are entities; trips and routes reference them by ID

**Supersedes in part [ADR-033](#adr-033-aggregates-over-trips-are-computed-not-stored):** the place list is now a table, not a view of trip strings. The route counters (`usage_count`, `last_used`) stay derived.

**Supersedes in part [ADR-034](#adr-034-the-book-displays-the-spelling-trips-already-use-not-the-geocoders):** the display name is the stored `places.name`. It is no longer copied from a trip.

**Context:** The place list was computed from the strings in `trips.origin` and `trips.destination`. Coordinates lived in a side table keyed by a normalised string. Two folds existed: `normalise_location` and `places::normalise`. They could drift. A place could not carry more facts (task 89 adds `is_home`). [Task 88](./_tasks/_done/88-places-as-entities/01-task.md).

**Decision:**

1. `places` has an `id`, a `name`, a unique `normalised_name`, `lat`, `lon`, `source` and `created_at`.
2. `trips` and `routes` hold `origin_place_id` and `destination_place_id` with foreign keys to `places`. The text columns are gone.
3. The route mode compares the two place IDs: equal is Loop, different is Direct. This replaces the string comparison of [ADR-037](#adr-037-the-route-mode-comes-from-the-trips-own-text-decided-in-rust).
4. `places::normalise` is the one fold. It is used for the uniqueness of `normalised_name` and by `find_place`.
5. The route counters stay derived from trips, as [ADR-033](#adr-033-aggregates-over-trips-are-computed-not-stored) says.
6. The place-book endpoints on the map (ADR-032, ADR-035) are unchanged: a human still places a place.

**Reasoning:** One record per place gives one name, one position and one fold. A rename is one row update. The ID comparison removes the string fold from the route mode. A place can now get more facts without a new side table. The cost is a one-way migration ([ADR-056](#adr-056-the-places-migration-uses-a-sqlite-function-registered-from-rust)) and a rule that a trip needs an existing place ([BIZ-025](#biz-025-a-trip-accepts-only-an-existing-place)).

**Related:** [ADR-032](#adr-032-places-are-placed-by-a-human-never-by-a-confidence-heuristic); [ADR-008](#adr-008-remove-frontend-calculation-duplication); [docs/features/place-book.md](./docs/features/place-book.md).

---

## 2026-09-29: Save and Apply Distance

### ADR-054: A saved map always writes its whole-km distance to the trip

**Supersedes in part [ADR-048](#adr-048-the-routed-distance-can-be-written-back-behind-the-warning-this-adr-asked-for):** the Direct-only scope of the write-back, and the "circular" reason that kept Loop routes out.

**Context:** The `/mapa` page had two buttons. "Uložiť mapu" wrote only `trip_routes`. "Použiť vzdialenosť" wrote `trips.distance_km`, only in Direct mode. A map and its trip could therefore disagree, and a Loop route never wrote its distance. [Task 87](./_tasks/_done/87-save-and-apply-distance/01-task.md).

**Decision:**

1. One button, "Uložiť a použiť vzdialenosť", replaces the two. It saves the map and writes its distance to the trip in every mode: Direct one-way, Direct round trip and Loop (D1).
2. The written km is whole km: `road_km.round()` (`logbook_km`, D4). `trip_routes.road_km` stays raw, so the map still shows the real road distance. On commit, `trip_routes.target_km` is the new trip km.
3. `save_trip_route` and `save_trip_round_trip_route` take a required `dryRun` and return a `DistanceWriteback`. A dry run writes nothing, not even the map. A commit plans again from the stored book and writes the map row, the trip row and the odometer shifts in ONE transaction (`save_route_map_with_trip_distance`). A partial write is not possible.
4. If the rounded km already equals the trip km, `changesTrip` is `false` and the page saves without the modal (D3).
5. `apply_saved_route_distance { tripId, dryRun }` replaces `apply_route_distance`. It reads the road km from `trip_routes`, so no km crosses the wire. It syncs a map saved before this task, or a trip whose km was edited after the save (D2).
6. `SavedRouteMap.distanceInSync` is a backend fact: `road_km.round() == trip.distance_km`. An in-sync map is never `offTarget`. `deviationPercent` still shows the real value.

The dry-run modal, the replan on commit and the three-field write stay from ADR-048.

**Reasoning:** A map that illustrates a trip must agree with the trip, or the logbook shows two distances for one trip. The "circular" reason for Loop does not hold: the generator uses the trip km as a target, but the user approves the result in the modal like any other change. Whole km matches the way the logbook records distances. Without the in-sync rule, a short trip shows a permanent warning after a sync: 2.4 km written as 2 km is a 20 % deviation, and the tolerance is 5 %.

**Related:** [ADR-048](#adr-048-the-routed-distance-can-be-written-back-behind-the-warning-this-adr-asked-for) (superseded in part); [ADR-046](#adr-046-a-save-cascades-the-odometer-by-delta-a-rebase-never-runs-on-its-own) (the cascade); [ADR-008](#adr-008-remove-frontend-calculation-duplication).

---

## 2026-09-29: Routing Provider per Request

### ADR-053: The Page Picks the Routing Provider per Request; the Server Decides What Exists

**Context:** The Sygic map does not have the D1 Visnove tunnel (Lietavska Lucka to Dubna Skala). A Sygic route from Spisska Nova Ves to Bratislava through Zilina goes through the old I/18 road in the Strecno gorge (365.256 km). The Sygic primary route goes south through Banska Bystrica. The public OSRM route (356.975 km) uses the tunnel. [ADR-052](#adr-052-sygic-is-the-optional-routing-provider-for-per-country-toll-avoidance) made the provider a server setting only, so a server with a Sygic key could not route with OSRM. [Task 86](./_tasks/_done/86-route-provider-switch/01-task.md).

**Decision:**

1. `generate_route`, `route_direct` and `route_round_trip` take an optional `provider` (`"osrm"` or `"sygic"`). Absent means the default, which is **OSRM in every config**, also with `SYGIC_API_KEY`. This replaces ADR-052 decision 1 ("Sygic computes all routes when the key is set"). Sygic is chosen explicitly, for example to avoid paid roads.
2. The server config decides what exists. `get_route_providers` returns `available` and `default`. Sygic is available only with a key. A request for Sygic without a key fails with the marker `PROVIDER_NEEDS_SYGIC`. There is no silent downgrade.
3. OSRM with a non-empty avoid list still fails with `AVOID_NEEDS_SYGIC`, also on a keyed server. The page clears the avoid list when the user selects OSRM.
4. Each routing response returns the `provider` that routed it. The page adopts it and sends it back on save, the same rule as the waypoint lists ([ADR-041](#adr-041-round-trip-normalisation-is-symmetric-and-lives-entirely-in-rust)).
5. `trip_routes.provider` stores it (nullable). The migration backfills only what can be proven: `osrm` before the first Sygic commit (2026-09-29T07:39:53Z), `sygic` for a row with an avoid list. Other rows stay NULL, and the page shows the default for them. `get_trip_route` applies the avoid-list rule on read too, so a route that avoids never reopens on OSRM.
6. In loop mode a switch does not regenerate. A regenerate draws a new random loop, so the choice applies to the next "Regenerovať".
7. The mock router offers both providers, like a keyed server, and also defaults to OSRM. As OSRM it returns 90.0 km and no avoid options, so a spec can see a switch.

**Reasoning:** Neither map is correct everywhere. Sygic knows per-country tolls, OSM knows the new tunnel. The user must pick per trip, and a stored provider makes the pick survive a reopen and makes old routes explainable. The server still owns the key and the default, so a page cannot ask for a service that is not configured.

---

## 2026-09-29: Routing Provider

### ADR-052: Sygic Is the Optional Routing Provider for Per-Country Toll Avoidance

**Context:** The user wants Bratislava to Brno with the Slovak D2 and no Czech vignette roads. That needs a router that knows countries. [Task 85](./_tasks/_done/85-route-avoid-tolls-per-country/01-task.md) checked the options on 2026-09-29.

**Options considered:**
1. Public OSRM - rejects `exclude=motorway` and `exclude=toll` with `InvalidValue`. It can know countries only on a self-hosted server with a custom profile.
2. Public Valhalla - `use_highways: 0` is global. The Slovak D2 is lost too.
3. Google Routes API - `avoidTolls` is global. Its terms (section 19.2) forbid Google route content on a non-Google map.
4. Sygic Routing API v3 - `avoid=cze:tolls` avoids one country, and `return_possible_avoids=true` lists the values that apply to the route.

**Decision:**

1. Sygic computes all routes when `SYGIC_API_KEY` is set. Public OSRM stays the default when the key is unset, and the page shows no avoid checkboxes.
2. There is no silent fallback to OSRM. OSRM refuses a non-empty avoid list, and a Sygic error reaches the page. A fallback route would ignore the avoid list and look correct.
3. The avoid type is `tolls` only. The backend accepts only values that match `^[a-z]{3}:tolls$`, because the value goes into a URL. Free highway sections stay allowed.
4. The provider choice, the value filter and the union of options are in Rust ([ADR-008](#adr-008-remove-frontend-calculation-duplication)). The page renders `avoidOptions` and sends the checked values back.
5. A route stores its avoid list in `trip_routes.avoid`. A reopened route shows its saved values. Only a recompute calls the provider.
6. The integration tests use an offline mock router, selected with `KNIHA_JAZD_MOCK_ROUTER`. It wins over the two other providers. It is for tests only.

**Reasoning:** Only Sygic gives per-country avoidance with no server to run. One engine for routes with and without an avoid keeps their kilometre values comparable. A checked country stays visible because the backend adds the avoided values to the options, and Sygic does not offer an avoid again after it has been applied. Open items before the live deploy: the Sygic terms on stored geometry, and the request quota of the plan. See [route-maps.md](./docs/features/route-maps.md#avoid-paid-roads-per-country).

---

## 2026-09-29: Release Contract for the Integrator

### ADR-051: A Release Promotes the Tested Image and Publishes Upgrade Notes

**Context:** Since [ADR-030](#adr-030-the-desktop-app-is-deleted-the-container-is-the-only-build) the Docker image is the only product, so the person who reads a release is an integrator who upgrades a container. A review of the release process found four gaps:

1. The changelog skill forbade env names and commands ("write for users"), so the notes had no place for the facts an integrator needs. 1.0.0 removed `GEMINI_API_KEY` and added 7 one-way migrations, and no entry said so.
2. The bump rules were from before 1.0: a new env var was "minor", and a major bump was "a statement about the project".
3. [release.yml](./.github/workflows/release.yml) built the image again from the tag and ran only backend tests on it. [ADR-031](#adr-031-two-channels--main-moves-latest-is-cut) point 1 argues against a rebuild: "a rebuild could differ ... and would prove nothing". So `vX.Y.Z` was the one tag that no integration test ran against.
4. With no GitHub Release since the desktop era, GitHub showed v0.43.0 as "Latest", and an integrator had no release feed to watch.

**Decision:**

1. **Each version starts with a `### Pokyny k aktualizácii` block** of five fixed rows: action required, env vars, migrations (with the rollback path), data loss, image/volume/port. Env names, paths and commands go in it word for word. See the [changelog skill](./.claude/skills/changelog-skill/SKILL.md).
2. **`/release` checks the block against the diff since the last tag** (migrations, `env_vars` constants, `Dockerfile.web`) and stops if the block misses a fact. See the [release skill](./.claude/skills/release-skill/SKILL.md).
3. **Semver is measured against the integrator contract.** Major: a removed or renamed env var, a config-breaking default, data loss, or a changed volume, path, port or tag. Minor: features, behavior changes, new env vars, and **any migration**, because a migration is one-way and a patch must be safe to roll back. An env var is removed only after a `### Zastarané` entry in an earlier release.
4. **release.yml builds nothing.** It waits for test.yml to finish on the tagged commit, then runs `docker buildx imagetools create --prefer-index=false` to tag the published `:main-<short-sha>` as `:vX.Y.Z` and `:latest`. The flag makes a carbon copy (the default wraps a single-platform image in a new index with a new digest), and the job fails if the digests of the new tags differ from the source. The image carries OCI `version` and `revision` labels, set in test.yml, because a promotion cannot change labels.
5. **A tag creates a GitHub Release with notes only**: the `## [X.Y.Z]` section of the changelog, no assets. release.yml fails before it publishes anything if that section or its integrator block is missing.

**Reasoning:**

- The tested image must be the image of the release commit, not of its parent: `get_app_version` reads `Cargo.toml`, and only the release commit carries the new version. That is why release.yml waits for test.yml instead of promoting the last `:main`.
- Every push to `main` runs the full suite and publishes `:main-<short-sha>` ([check-file-changes](./.github/actions/check-file-changes/action.yml) forces this for push events), so the image a tag needs always comes. A tag on a commit that was never pushed to `main` fails with a message.
- ADR-030 stopped GitHub Releases mainly because of the desktop updater and its signing keys. Both are deleted. One consequence remains: an old desktop copy (0.43.0 or older) polls `releases/latest/download/latest.json`. Today that file is on v0.43.0 and reports no newer version. After the first notes-only release, the URL returns 404. The update store of v0.43.0 catches the error, shows no modal, and marks the version in Settings with a `!` ("error checking"). We accept this: the desktop app is obsolete since ADR-030.
- The backend matrix on Windows and macOS no longer runs from release.yml. It still runs in test.yml on the same commit, and the promotion requires that run to be green.

**Supersedes:** point 2 of ADR-030 ("no GitHub Release, no installer, no release notes") for the notes; the rebuild in release.yml that ADR-031 left in place.

**Related:** [ADR-031](#adr-031-two-channels--main-moves-latest-is-cut), [release.yml](./.github/workflows/release.yml), [test.yml](./.github/workflows/test.yml), [CHANGELOG.md](./CHANGELOG.md).

---

## 2026-09-11: Paperless-Only Invoices

### ADR-050: Paperless-ngx Is the Only Invoice Source

**Context:** [ADR-024](#adr-024-homelab-server-is-the-canonical-deployment-desktop-becomes-a-browser-client) made Paperless the intake channel and left the folder-scanned receipt path as "an unmaintained path, not the intake channel"; [ADR-030](#adr-030-the-desktop-app-is-deleted-the-container-is-the-only-build) repeated that position. The folder path then cost real money: it owned the receipt image, the Gemini OCR call, per-field confidence, a review queue, foreign-currency conversion, in-app edit and reprocess, a status lifecycle, and a full verification report. Keeping it alive meant carrying a second invoice source, a second schema, and a second test surface behind an `Invoice` trait whose only implementation besides Paperless was the local one. One implementation is not an extension point; it is unused indirection.

**Decision:** Delete the local receipt path and the Gemini OCR subsystem. Paperless-ngx is the only invoice source.

1. **Deleted:** `receipts.rs`, `gemini.rs`, `commands_internal/receipts_cmd.rs`, the receipt DB functions, models and Diesel schema, the receipt image route, the `SecretField::GeminiApiKey` reveal variant, the `gemini_api_key` and `receipts_folder_path` settings, and the `Invoice` trait + `InvoiceRef` + `PaperlessInvoiceView` abstraction.
2. **Deployed:** `count_unlinked_paperless_fuel_invoices` (nav badge), `receipt_datetime` and `mismatch_override` columns on `paperless_trip_links`, and `revert_paperless_override`.
3. **Migration:** [2026-09-11-120000_paperless_only_invoice_columns](./src-tauri/core/migrations/2026-09-11-120000_paperless_only_invoice_columns/up.sql) adds the two columns. [2026-09-11-130000_drop_receipts](./src-tauri/core/migrations/2026-09-11-130000_drop_receipts/up.sql) then repairs links the multi-invoice backfill mislabelled as `Other` **and** drops the table, in that order, in one folder. The repair reads `receipts`, so it cannot run after the drop; keeping both statements in one migration makes the order impossible to break. The drop is destructive and runs last, after the code compiles against the new schema.
4. **No import path for the dropped rows:** receipts already assigned to a trip survive as `paperless_trip_links` rows; every other receipt row is discarded. Nothing in the app uploads them to Paperless. Export the table before upgrading if the rows are still wanted. The automatic pre-migration backup keeps a readable copy (`sqlite3` offline), but restoring it does not undo the drop -- this build re-runs the pending migrations on start.
5. **Graceful degradation:** without Paperless configured the app stays fully usable; the Doklady page shows a setup empty state.

**Ported features (cheap to keep, users rely on them):**

- **Nav badge** -- `InvoiceIndicator.svelte` calls the new count command for the active vehicle and year; the poll drops from 30s to 5 minutes because the count hits the Paperless API.
- **Grid datetime warnings** -- the link snapshots `receipt_datetime` at assign time; `calculate_invoice_datetime_warnings` reads the snapshot instead of a receipt row.
- **Mismatch-override persistence** -- the once-discarded `mismatch_override` parameter is now stored on the link and can be reverted, closing the [ADR-021](#adr-021-mismatch_override-is-receipt-only-paperless-path-accepts-and-ignores) gap.

**Accepted losses (the six capability gaps):** per-field OCR confidence and the `NeedsReview` queue; foreign-currency capture and manual EUR conversion; in-app edit of extracted values; in-app reprocess; station name/address, raw OCR text and the status lifecycle; and the full `verify_receipts` report. They are not tracked for rework: an LLM OCR step fills the Paperless custom fields before kniha-jazd reads a document, so extraction, review and correction happen in Paperless (tech-debt item 09 was deleted on 2026-09-13). None blocks the logbook, the consumption math, or the 20% margin.

**Reasoning:** The user chose a clean end state with one invoice source. Keeping the local path would preserve a schema, a test surface, and a settings panel for a feature the user no longer uses, while Paperless already provides OCR, storage, tags, custom fields, live fetch, and assignment. The ported features cover the grid signals users actually relied on; the six losses need Paperless API writes or new custom fields, which is a larger feature than this change.

**Supersedes:** the local-receipt half of [ADR-010](#adr-010-receipt-year-filtering); the receipt-side wording of [ADR-019](#adr-019-paperless-trip-link-table-is-symmetric-trip_id-primary-key), [ADR-020](#adr-020-inline-invoicedata-at-the-ipc-boundary-vs-load_invoiceinvoiceref), and [ADR-021](#adr-021-mismatch_override-is-receipt-only-paperless-path-accepts-and-ignores). [BIZ-015](#biz-015-paperless-drf-auth-header-is-token-not-bearer) and [BIZ-016](#biz-016-paperless-v1-is-single-vehicle-scoped-vehicle_id-intentionally-unused) stay in force -- they describe the surviving Paperless client. Closes the [ADR-030](#adr-030-the-desktop-app-is-deleted-the-container-is-the-only-build) note that "folder-scanned receipts survive as an unmaintained path".

**Related:** [Task 84](./_tasks/84-paperless-only-invoices/), [02-design.md](./_tasks/84-paperless-only-invoices/02-design.md), [docs/features/paperless-integration.md](./docs/features/paperless-integration.md), [docs/features/multi-invoice.md](./docs/features/multi-invoice.md).

---

## 2026-09-10: Saved Round-Trip Geometry

### ADR-049: A saved round trip's geometry is split back into legs in Rust, and the split point is derived

**Context:** [ADR-047](#adr-047-a-round-trip-is-two-routing-requests-one-per-leg) made a round trip two routed legs, drawn in two colours, each with its own draggable handles. All of that hung off `roundTripRoutes`, which only a live routing call fills. Re-opening a saved map therefore lost it: the row holds one waypoint list and one polyline, so the map drew one blue line and put handles on the outbound leg only. On the real row `253ce43c` -- turnaround at index 1, the via on the way home -- that via had no handle at all until the user pressed Prepočítať, and dragging the line anywhere fell through to the one-way `reroute`, which turns the round trip into a closed one-way route.

**Options considered:**
1. Store the geometry split point in a new `trip_routes` column, written by `save_trip_round_trip_route_internal`.
2. Derive it on read, from the turnaround waypoint the row already names.
3. Rebuild `roundTripRoutes` in the browser from the saved row.

**Decision:** `get_trip_route_internal` returns `legs.outbound` and `legs.inbound` -- each an encoded polyline plus its decoded coordinates -- split at the geometry point nearest `waypoints[turnaround_index]`. The two halves overlap by one point, exactly like the waypoint lists the browser slices. The map draws a re-opened round trip from them, gives both legs handles, and places a dropped waypoint against the leg's own polyline. `legs` is `null` for a one-way route and a loop. No new column and no migration.

**Reasoning:** Option 3 is out on ADR-008 alone -- it needs a polyline codec in the browser, and `roundTripRoutes` also carries per-leg distance and duration the row never stored, so the browser would have to invent them. Between 1 and 2, the column does not remove the derivation: a round trip saved before Task 78 is one continuous routing result with no seam in it, so those rows need the nearest-point search regardless, and a column would be a second code path on top of it rather than instead of it. The derivation is exact where it matters: `save_trip_round_trip_route_internal` concatenates the two polylines, so the turnaround is stored TWICE at the seam and the search lands on it. Verified on the production row -- 1481 points split 578 / 903, each leg's seam end 6 m from the turnaround waypoint, the offset the routing service's own snap onto the road leaves.

The leg pickers stay empty until a real routing run fills them. The row stores one distance and one duration for the round trip as a whole, and showing a fabricated per-leg number under a button the user can press would be worse than showing none.

**Related:** [ADR-047](#adr-047-a-round-trip-is-two-routing-requests-one-per-leg) (the two-leg model this restores on load); [ADR-008](#adr-008-remove-frontend-calculation-duplication) (why the split is in Rust); [docs/features/route-maps.md](./docs/features/route-maps.md).

---

## 2026-09-09: Round-Trip Legs and Distance Write-Back

### ADR-047: A round trip is two routing requests, one per leg

**Context:** [Task 72](./_tasks/_done/72-route-map-origin-destination/) sent a round trip to OSRM as a single `[origin, destination, origin]` request. Two consequences showed up on real data immediately. OSRM offers alternatives only for a two-point request, so a round trip always showed `alternativesUnavailable` instead of a choice. And a through-route decides the way home for itself, which the user's own point contradicts: the road home is often not the road out. A third consequence was a bug rather than a limitation -- a via dragged onto the return leg landed on the outbound one, because `insert_waypoint` searched the OPEN outbound waypoint list against the CLOSED polyline, so the nearest-vertex match fell through and clamped.

**Decision:** `route_round_trip_internal` issues two `fetch_alternatives` calls, A to B and B to A, and returns each leg's alternatives separately along with `combined[i][j]` -- the road distance, duration, deviation and off-target flag of every pair, computed with the same `deviation()` helper the one-way path uses. The user picks per leg. The saved row stays one row: `save_trip_round_trip_route_internal` joins the two waypoint lists at their shared turnaround point, concatenates the two polylines and sums the two distances, all in Rust, and stores where the join happened in `trip_routes.turnaround_index`. The frontend reports which leg an edit belongs to (`LegInsertPoint.leg`) rather than having Rust infer it from geometry. `route_direct_internal` is unchanged, ADR-041 and all: it is still the one-way path, it is still reachable over RPC, and its symmetric normalisation is still what protects a direct caller.

**Reasoning:** Splitting the request is the only thing that can produce alternatives at all -- it is a property of the routing service, not a design preference. Everything else follows from that. The deviation has to be a property of the PAIR, because the pair is what the trip drove; precomputing all nine combinations costs nothing and keeps the browser from ever adding two distances (ADR-008). The turnaround index is stored rather than inferred because inference is exactly what produced the via bug: two legs cannot be recovered from `[A, B, v, A]` without knowing where the outbound one ended. Legacy rows need no backfill -- the old code appended exactly one clone of the first waypoint, so a `NULL` index means "split at `length - 2`", which is exact rather than a guess. Reporting the leg from the browser is the same call: the ghost handle is attached to one leg's own line, so the browser knows it for certain, and the geometry does not.

**Consequence for the copy:** `alternativesUnavailable` becomes true again. It now appears only for a leg that genuinely passes through an intermediate stop, which is what it always said. A plain round trip no longer triggers it.

**Related:** [Task 78](./_tasks/_done/78-round-trip-legs-and-distance-writeback/); [ADR-038](#adr-038-alternatives-are-ordered-by-duration-deviation-labels-never-reorders) (each leg keeps the service's own order); [ADR-041](#adr-041-round-trip-normalisation-is-symmetric-and-lives-entirely-in-rust) (the one-way normalisation this does not replace); [ADR-040](#adr-040-the-waypoint-editor-is-mode-agnostic); [ADR-008](#adr-008-remove-frontend-calculation-duplication); [docs/features/route-maps.md](./docs/features/route-maps.md).

### ADR-048: The routed distance can be written back, behind the warning this ADR asked for

**Supersedes [ADR-039](#adr-039-distance_km-is-never-rewritten-from-a-routes-road-distance).**

**Superseded in part by [ADR-054](#adr-054-a-saved-map-always-writes-its-whole-km-distance-to-the-trip):** the write-back is now part of every map save, in every mode, in whole km.

**Context:** ADR-039 banned any route-map write to `distance_km` and named the follow-up that would lift the ban: an explicit action carrying a warning about the consumption period and the legal margin. Real data made the case for it. Trip `32631e0e` records 50.0 km; its one-way route is 25.6 km and its round trip 51.5 km, so the row is a there-and-back written as one line. A second one-way trip showed the same shape independently.

**Decision:** `apply_route_distance` writes `trips.distance_km` from a route's road distance, in two calls. The first is a dry run: it plans the odometer cascade with `plan_odometer_cascade` (the same planner the grid's own save uses, ADR-046) and measures the consumption period with `period_margin_impact`, and it writes nothing. The modal shows the new distance, the period's rate and margin before and after, whether the change crosses the 20 % legal limit, and every row whose odometer moves. The second call writes the row and its cascade in one transaction. It re-plans from the stored book rather than replaying the dry run's numbers.

The write touches three fields -- `distance_km`, `odometer`, `updated_at` -- and no others. It does not go through `update_trip_cascade_internal`, which rebuilds a row from submitted strings and would stamp an `end_datetime` onto a trip that stored none. It does not call `find_or_create_route`: the origin and the destination did not change.

`get_trip_route_internal` now reports `target_km` from the trip rather than from `trip_routes.target_km`. The stored column records what the trip measured when the map was saved, and a target that does not follow the row would show a deviation against a distance the book no longer holds.

**Reasoning:** ADR-039's reasoning was never "this must not be possible" -- it was "this must not be silent". Every clause of that reasoning is now a visible number in the modal: which period moves, what its rate becomes, and which side of the 20 % limit it lands on. Refusing the write in a closed period was considered and rejected: the worked example above IS a closed period, so refusing there refuses the case the feature exists for, and leaves the user hand-editing the same number in the grid with no warning at all. Reusing the cascade planner rather than writing a second one is what keeps a routed distance and a typed distance from meaning different things to the odometer chain.

**Related:** [Task 78](./_tasks/_done/78-round-trip-legs-and-distance-writeback/); [ADR-039](#adr-039-distance_km-is-never-rewritten-from-a-routes-road-distance) (superseded); [ADR-046](#adr-046-a-save-cascades-the-odometer-by-delta-a-rebase-never-runs-on-its-own) (the cascade this reuses); [BIZ-003](#biz-003-legal-margin-limit) (the limit the warning names); [ADR-008](#adr-008-remove-frontend-calculation-duplication).

---

## 2026-09-09: Odometer Cascade On Save

### ADR-046: A save cascades the odometer by delta; a rebase never runs on its own

**Context:** [Task 81](./_tasks/_done/81-odometer-cascade-on-save/) closes the gap ADR-045 left open. ADR-045 stopped a save from rewriting every later row of the year, but that also meant a save could leave the chain wrong right next to the row it touched: editing one row's distance left every later odometer stale, correctable only through the manual `recalculate_odometers` dry run. The fix is not to bring the old full-year rebase back. It is to move only what the edit itself changed, and to make the user approve that move first.

**Decision:** Three planners in [trips.rs](./src-tauri/core/src/commands_internal/trips.rs) compute a `CascadePlan` ([models.rs](./src-tauri/core/src/models.rs)) before anything is written, and three commands apply it: `update_trip_cascade_internal`, `create_trip_cascade_internal`, `delete_trip_cascade_internal`. Each is reachable over RPC with a `dryRun` flag (`update_trip_cascade`, `create_trip_cascade`, `delete_trip_cascade`, [dispatcher.rs](./src-tauri/core/src/server/dispatcher.rs)). The frontend always calls dry run first, shows the plan in [OdometerCascadeModal.svelte](./src/lib/components/OdometerCascadeModal.svelte), and sends `dryRun: false` only after the user confirms. `update_trip`, `create_trip`, `delete_trip` and `recalculate_odometers` are unchanged and still reachable: the task 79 correction procedure depends on `update_trip` writing exactly the row it is given.

Edit (`plan_odometer_cascade`): if the submitted km differs from the stored km, the odometer follows it, `odometer := anchor + km`. Else, if the submitted odometer differs, the km follows it, `distance_km := odometer - anchor`. If neither differs, nothing moves at all -- a save that only fixed a typo in the purpose field leaves a row the book keeps broken on purpose (task 79) exactly as it was. The km wins when both differ because it is the number with legal weight: `distance_km` is what feeds the consumption periods and the 20% margin ([BIZ-003](#biz-003-legal-margin-limit)), while the odometer is fully reconstructible as `anchor + km`. The odometer has nothing the km does not already determine, so it is the one that gives way.

Insert (`plan_insert_cascade`): the new row's odometer is `anchor + km`, and every later row shifts by that same km -- the new row's own distance.

Delete (`plan_delete_cascade`): the shift is the removed row's **span**, `odometer - anchor`, not its recorded `distance_km`. The span is what the chain actually loses when the row disappears. The two numbers agree only when the removed row was already consistent.

In all three cases, every row **after** the affected position moves by the same `delta`. A row **before** it is unreachable by construction: `trip_order`'s anchor for row K is `odometer[K-1]`, so nothing before K can depend on what K becomes.

An edit's delta is reported as two numbers, not one, because setting `odometer := anchor + km` does two things at once: it applies the km the user typed, and it silently repairs whatever span error the row already had. `delta_from_distance` is `new_km - stored_km`, what the user typed. `delta_from_repair` is the rest -- the row's pre-existing span error, negated. The case that forced the split: row 1 of 2025 in the production book carries anchor 38056.5 from 2024-12-31, stores odometer 38145 against 88 recorded km -- a span of 88.5, half a kilometre more than the row's own distance. Editing 88 to 90 does not shift the chain by 2 km; it shifts by 1.5, because the same write also absorbs the pre-existing 0.5. The modal shows both parts (`cascade-repair` in [OdometerCascadeModal.svelte](./src/lib/components/OdometerCascadeModal.svelte)) so the user is not surprised by the smaller number.

The walk stops at the year end, matching the removed `recalculateAllOdo`. Two flags report the boundary, not one. `year_end_odometer_moved` is true whenever the year's last stored odometer changes. `next_year_chain_breaks` is true only when that AND a later year actually has trips (`mark_next_year_chain_breaks`, trips.rs). Only the second flag opens the confirmation modal on its own: appending to the newest year moves its own year end on every single save and breaks nothing, and warning on that would fire on the most common action in the app. Stopping at the year end is a decision, not a gap the cascade forgot to close: a break it leaves behind stays visible where the existing span check (ADR-043) already looks for it. The next year's first row keeps its own stored odometer and distance untouched, but its anchor -- the previous year's now-shifted last odometer -- moved by `delta`, so the two disagree by exactly that amount and the span warning catches it.

A re-dated row -- `start_datetime` changed -- cascades nothing. Changing the date moves the row inside `trip_order`, so two positions would shift, the row's old neighbour and its new one, and that is not modelled. `update_trip_cascade_internal` detects this case and writes the row alone.

A negative resulting `distance_km` is rejected with an error (task 9b; not in the original brief). `distance_km` is what `calculate_closed_period_totals` sums into a consumption period, and the period rate feeds the 20% legal margin ([BIZ-003](#biz-003-legal-margin-limit)), so a negative value would silently corrupt the legal calculation. It is silent specifically because on the odometer-wins branch the row's span is defined to equal its derived km, so the span warning (ADR-043) can never fire on it. The guard fires only on a value the caller is introducing: `plan_odometer_cascade` places its check after the no-op early return, and the re-dated branch of `update_trip_cascade_internal` compares the submitted distance against the stored row. So a row that already stores a negative distance still saves untouched when the user edits something unrelated. That keeps task 79's own finding true: a row below its anchor is a record the book keeps on purpose. Zero stays allowed; only a strictly negative value is rejected.

The frontend keeps two flags, `odoFollowsKm` and `manualOdoEdit` ([TripRow.svelte](./src/lib/components/TripRow.svelte)), but only as guards on `applyPreviewOdometer`. They decide nothing that reaches the backend. Without them, the live preview would overwrite the odometer of a row the user only opened -- a later save would then submit a changed odometer for a row nobody edited, and cascade the whole year on that basis. This is the same symptom reached twice by two different mechanisms. `d101c08` fixed the first occurrence, through a save-time clamp: fixing a typo in the purpose of a 352 km leg saved it as 1 km. That clamp is gone; task 8 removed it, and `TripRow.svelte` has no `handleOdoBlur` any more. `bd102ec`, in this same branch, is where task 81 reintroduced the symptom through the live preview instead, and restored the two guards to stop it there. Keeping the guards is what stops a third occurrence.

The apply plans again; it never replays the dry run. Each command is called twice: once with `dryRun: true` to fill the modal, once with `dryRun: false` to write. The second call reads the stored book again and computes a new plan from it. It does not write the numbers the modal showed. This is deliberate. The book can move between the two calls, and the write must follow the book, not a screen. The modal is therefore a statement about the book at the moment it opened. C1 below is what happens when the two disagree.

The whole cascade commits in one transaction. `apply_odometer_shifts` ([db.rs](./src-tauri/core/src/db.rs)) moves every shifted row inside the same transaction as the row the user edited. A shift that names a row which is no longer there returns `NotFound` and rolls the transaction back. It is never a silent no-op: a missing row means the caller planned against a book that has since moved. A cascade is one correction to a legal record, so it commits whole or not at all (task 81, spec R5).

A dry run runs in read-only mode. The three commands call `check_read_only!` only when `dry_run` is false ([trips.rs](./src-tauri/core/src/commands_internal/trips.rs)). The guard sits after the flag test on purpose, so a user whose database was written by a newer image can still see what a change would do. "Writes nothing" does not imply "works in read-only mode". That is a decision, not a consequence.

Two rules keep an open editor honest, and the UI owes both. TripGrid keys its rows by trip id, so one `TripRow` instance serves the display and every edit of that row for the life of the page. Rule 1: the row re-seeds its form from the `trip` prop only while it is not editing, or a cascade would overwrite what the user is typing. Rule 2: while a row is open, no control that can start a cascade is actionable -- copy, insert above, delete, new record, and opening a second editor. The rule is symmetric: an unsaved new row also blocks a row editor from opening, because saving that new row can insert a trip dated before the open row. Both rules are requirements on the UI, not implementation details of Svelte. Rule 1 without rule 2 is unsafe, and that gap was C1.

Rule 2 has a direction the UI does not enforce in `TripRow`, and does not need to. `handleEdit` runs only from a double-click on a display row, and the cascade modal's overlay is `position: fixed` over the whole viewport with a click-to-cancel handler ([OdometerCascadeModal.svelte](./src/lib/components/OdometerCascadeModal.svelte)). So the first click of any double-click aimed at the grid cancels the cascade, and `cascadePending` is already false by the time the second click reaches the row. Measured: the modal closes, the delete does not run, and the row opens on its stored odometer. So the `cascadePending` term in `handleEdit` never fires once the modal is up; the overlay is what makes an editor opened at that moment safe. The test is `cancels an armed cascade when the click lands on the grid behind it` in [odometer-cascade.spec.ts](./tests/integration/specs/tier2/odometer-cascade.spec.ts).

What that term does catch is the window before the modal. `TripGrid.handleDelete` awaits its dry run before it can set `pendingCascade`, and for the length of that round trip there is no modal, no overlay, and every control rule 2 names is live. An editor opened inside it holds a pre-cascade odometer that rule 1 will not re-seed, so confirming the delete moves the book underneath it -- C1 with the steps reversed, reached through the one arm path where no row is already open. `cascadeArming` ([TripGrid.svelte](./src/lib/components/TripGrid.svelte)) closes it: `handleDelete` raises the flag on entry and drops it in a `finally`, and the flag feeds the same `cascadePending` prop, so the editor, copy, insert above, delete and new record are all blocked for the window, not just the editor. The tooltips stay tied to the editing condition alone, because "Finish the open record first" is untrue while the flag is up and no record is open. The edit and insert arms need no flag of their own: a row is already open in both, so `otherRowEditing` and `newRowOpen` cover their windows. The test is `does not open a row editor while a cascade dry run is in flight`, which widens the window by holding the dry-run response for three seconds; both halves of it fail without the flag.

C1, found in the review of this branch and fixed before release. Rule 1 was in place. Rule 2 covered the copy button only. The sequence: row A is open in its editor and its form holds odometer `O_A`. The user deletes an earlier row of span `S` and confirms that delete's own modal. The book now stores `O_A - S` for row A, and row A's anchor is `S` lower too. The grid refreshes, but rule 1 blocks the re-seed while A is editing, so the form still holds `O_A`. The user then saves A. The km is unchanged and the odometer differs by `S`, so `plan_odometer_cascade` takes its odometer-wins branch and writes `distance_km := O_A - (anchor - S)`, which is A's real distance plus `S`. Nothing catches this. The value grows, so the negative-distance guard above cannot fire. The odometer-wins branch defines the row's span as its km, so the span check (ADR-043) cannot fire either. For the last row of the newest year no modal opens at all, because neither term of `needsApproval` ([TripGrid.svelte](./src/lib/components/TripGrid.svelte)) is true. An inflated `distance_km` lowers the computed l/100km, so the error hides a BIZ-003 breach rather than inventing one. An insert is the mirror image, with the sign reversed.

Each rule was correct on its own. Rule 1 protects what the user typed. Planning the apply from the stored book is what keeps a write true to the book. The seam is between them: the book moved while the editor held a copy of the old one, and nothing told the editor. The fix keeps both and completes rule 2, so the book cannot move under an open editor at all.

**Reasoning:** The distinction that separates this ADR from ADR-045 is what each kind of change does to a row's own relationship to its neighbour. A delta shift moves every affected row by the same amount, so an untouched row's span -- the gap between its own odometer and the anchor before it -- never changes. It creates no new span warning and clears none that already exists. A full rebase, by contrast, recomputes every odometer from the distances, so the chain agrees with itself by construction: every span becomes exactly its own distance, and the warnings that exist to find a real error (ADR-043) are erased along with it. That is why one is safe to run automatically on every save, and the other stays a manual, dry-run-first command (ADR-045).

**Related:** [Task 81](./_tasks/_done/81-odometer-cascade-on-save/); [ADR-045](#adr-045-the-odometer-rewrite-is-a-command-the-user-runs-never-a-side-effect-of-a-save) (the rebase this does not bring back); [ADR-043](#adr-043-the-span-is-the-check-that-finds-the-error-the-tied-datetime-only-explains-it) (the warning a rebase would erase); [Task 79](./_tasks/_done/79-odometer-span-inconsistency/) (a row below its anchor is on purpose); [BIZ-003](#biz-003-legal-margin-limit) (what a negative distance would corrupt); [ADR-008](#adr-008-remove-frontend-calculation-duplication) (the cascade has one home, in Rust; the two frontend flags are the guard that keeps it that way).

---

## 2026-09-08: One Trip Ordering

### ADR-044: One comparator decides trip order, and the odometer is its third key

**Context:** Three rules decided which trip comes before which. `chronological` ([statistics.rs](./src-tauri/core/src/commands_internal/statistics.rs)) fed the "Km pred" chain by date and then odometer; the row editor read its anchor from the row above it on screen, that is by trip number; and `recalculateAllOdo` ([TripGrid.svelte](./src/lib/components/TripGrid.svelte)) rewrote the year in DB order. Measured on the production copy (329 trips), the number the editor would use differed from the number the grid displayed on 34 rows of 2023, 36 of 2024 and 19 of 2025. The same stored row therefore showed a different starting odometer depending on which rule produced it.

**Decision:** `trip_order(a, b)` ([helpers.rs](./src-tauri/core/src/commands_internal/helpers.rs)) is the one order of the book: `start_datetime`, then `created_at`, then `odometer`, then `id`. Each key applies only when the one before it carries no information. Every trip sort in the backend routes through it, including the preview command's virtual row. The frontend keeps no rule of its own: it orders the rows by the trip number the backend computed, and reverses that list for the descending view.

**Reasoning:** The order of the two middle keys was chosen by measurement, not by taste. Every figure in this section comes from [scripts/measure-trip-order.py](./scripts/measure-trip-order.py) -- the "Measured effect on the book" paragraph below is the one exception, and it names its own method -- run against a snapshot of the book taken on 2026-09-08 at 16:27, before rows 107 and 108 of 2026 were edited by hand: `_tmp/79-local/data/kniha-jazd.db.pre-run-162703`, md5 `ed75de8573ad2afceb5f0ed8a59c8594`, 329 trips, vehicle BT014IN. That path is gitignored, so the file does not travel with the repository; the script does, and it prints every number below from any copy of the book. Span warnings raised over the whole book, under the rule the app ships (`|odometer - odometer_start - distance_km| >= 1 km`):

| Order | Warnings | Verdict |
|---|---|---|
| `datetime, created_at, id` | 65 | Declares 62 of the 221 imported rows of 2023 to 2025 broken, plus 3 of 2026 |
| `datetime, odometer, id` | 1 | Reads perfectly, but silences all three 2026 errors; only row 1 of 2023 survives |
| `datetime, created_at, odometer, id` | 4 | 2024 and 2025 clean, the three 2026 errors kept, plus row 1 of 2023 |

Ordering by the odometer first makes the chain agree with itself by construction, so a wrong odometer can never be detected. That is the whole reason the odometer sits below `created_at`.

The shipped order and odometer-first order disagreed in exactly one of the 31 tied groups, the 2026-08-19 pair -- those are the two orders the script compares, `(created_at, odometer, id)` against `(odometer, id)` ([measure-trip-order.py:114-121](./scripts/measure-trip-order.py)), not candidate 1 of the table above -- and there the place chain settles it: in the window "row before -> the tied group -> row after", `created_at` order connects 3 of 3 place links (Mlynske Nivy -> OMV, OMV -> Spisska Nova Ves, Spisska Nova Ves -> the next row), and odometer order connects 0 of 3.

The place chain itself cannot be the rule. It settles only 13 of the 31 tied groups, counting a group as settled when exactly one order of it connects every link in that same window. Under the weaker test, "one order connects more links than any other", it settles 23 of 31. Two things leave the rest undetermined: a round trip starts and ends at the same place, and the book has gaps where one row's destination is not the next row's origin.

**Measured effect on the book** (the pre-task-80 build `860a98f` against the head `c818fe7`, on identical copies of the book of 2026-09-08 16:29): 62 rows get a new trip number -- 24 in 2023, 24 in 2024, 14 in 2025, none in 2026 -- and every swap sits inside a group that shares a date and time. No stored odometer, no "Km pred" cell, no rate, no margin and no warning changes. Rows whose "Km pred" did not follow the row above them fall from 34, 36 and 19 to **0** in every year. In the imported years the swaps are free because those rows all carry one `created_at` from a single import, so the comparator falls through to the odometer, which is the order the old chain already used.

**Note for a later reader:** the same three measurements on the book of today read 63, 2 and 2, and the two candidate tie-breaks no longer disagree in any group. The hand edit of 2026-08-19 row 107 removed the one group that discriminated them. The decision rests on the snapshot named above.

**Related:** [Task 80](./_tasks/_done/80-one-trip-ordering/) and its [03-status.md](./_tasks/_done/80-one-trip-ordering/03-status.md) (the two builds, the copy's md5, the method table and the full renumbering list); [Task 79](./_tasks/_done/79-odometer-span-inconsistency/); [ADR-043](#adr-043-the-span-is-the-check-that-finds-the-error-the-tied-datetime-only-explains-it) (the span check the odometer key must not silence); [ADR-008](#adr-008-remove-frontend-calculation-duplication) (the order has one home, in Rust).

### ADR-045: The odometer rewrite is a command the user runs, never a side effect of a save

**Superseded in part by [ADR-046](#adr-046-a-save-cascades-the-odometer-by-delta-a-rebase-never-runs-on-its-own):** the last sentence of the Decision below, "a save now writes exactly the row the user edited", is no longer true. A save now cascades a `delta` to every later row of the same year, behind a confirmation the user approves before anything is written. What this ADR still governs is the ban on the automatic full-year **rebase** below: `recalculate_odometers` stays a manual, UI-less, RPC-only command, and its 69-row-in-2023 / 68-row-in-2025 measurement still stands as the reason a rebase never runs on its own.

**Context:** Saving any row rewrote the stored odometer of every following row of the year. `recalculateAllOdo` ([TripGrid.svelte](./src/lib/components/TripGrid.svelte)) walked the year in DB order, computed a running total from the distances, and wrote back every row that differed. The user saw it as "I change the values, something updates, yet when full refresh the DATA IS DIFFERENT". Task 80 moved that walk into Rust as `recalculate_odometers` ([trips.rs](./src-tauri/core/src/commands_internal/trips.rs)) and removed the automatic call in the same step. This ADR records why the call did not come back.

**Decision:** It does not. Nothing calls `recalculate_odometers` automatically, there is no UI for it, and it is reached over RPC only. It takes a `dryRun` flag: with `dryRun: true` it writes nothing and returns the rows it would change, each as `{tripId, tripNumber, oldOdometer, newOdometer}`. At the time of this decision, a save wrote exactly the row the user edited; [ADR-046](#adr-046-a-save-cascades-the-odometer-by-delta-a-rebase-never-runs-on-its-own) replaces that with a cascade the user approves first.

**Reasoning:** The measurement decided it. `recalculate_odometers` with `dryRun: true` reports what such a rewrite would do to the book: 0 rows in 2024, but **69 in 2023, 68 in 2025 and 3 in 2026**, none of them touched by the user. Those figures were measured on the local copy of 2026-09-08 that carries the 16:27 hand edit of two 2026 rows, not on production; the pre-edit snapshot answers 2 rows for 2026, and nobody ran the command against production. The 2023, 2024 and 2025 figures are the same on both copies. The 2023 run pushes the 22 km of row 1 through the whole year, which is the 223-row option the task 79 package argues against. The 2025 run moves 68 legal values by -0.5 km to chase a rounding artefact that the 1 km span tolerance ignores on purpose. Worse, both runs would erase the span warnings that exist to surface exactly those errors: a rewrite makes the chain agree with itself, so the sign disappears and the wrong data stays.

This book is legal evidence, and the spec requires the user to approve a change against a copy before it runs on the production book. A dry run is what makes that approval possible: the same command that applies the change first states it, row by row, with the old and the new value.

**Related:** [Task 80](./_tasks/_done/80-one-trip-ordering/) and its [03-status.md](./_tasks/_done/80-one-trip-ordering/03-status.md) (the dry-run figures and the operator procedure); [ADR-042](#adr-042-a-broken-odometer-chain-warns-it-never-blocks-the-save) (the chain warns, it never blocks); [ADR-008](#adr-008-remove-frontend-calculation-duplication) (the walk belongs in Rust).

---

## 2026-09-08: Odometer Chain Warnings

### ADR-042: A broken odometer chain warns, it never blocks the save

**Context:** [Task 79](./_tasks/_done/79-odometer-span-inconsistency/) found three rows in the production book whose odometer span contradicts their recorded distance, one of them negative. No write path checks the odometer: `update_trip_internal` ([trips.rs](./src-tauri/core/src/commands_internal/trips.rs)) validates only the SoC range. The guards that do exist -- `handleKmChange`, `handleOdoBlur` ([TripRow.svelte](./src/lib/components/TripRow.svelte)) -- live in the open row editor and stop applying the moment the row closes.

**Decision:** `get_trip_grid_data` returns `odometer_span_warnings` and `duplicate_datetime_warnings`, the grid marks the rows, and every write still succeeds. There is no validation error and no confirmation dialog on save.

**Reasoning:** The start odometer is derived from the previous row and only the end odometer is stored, so a chain under correction is inconsistent halfway through by construction. A hard block traps the user in exactly the state the task 79 data fix has to edit through: the first of two rows cannot be corrected without the second one being wrong for a moment. A warning states the problem without deciding when it must be resolved, which is the right split for a book whose owner is also its only auditor.

**Related:** [Task 79](./_tasks/_done/79-odometer-span-inconsistency/); [ADR-008](#adr-008-remove-frontend-calculation-duplication) (both checks and the reported span are computed in Rust).

### ADR-043: The span is the check that finds the error; the tied datetime only explains it

**Context:** Task 79 traced the three bad rows to two trips that share a `start_datetime`. With the first two sort keys tied, `calculate_trip_numbers` ([helpers.rs](./src-tauri/core/src/commands_internal/helpers.rs)) falls back to `created_at`, which is data-entry order and not travel order. That reads as a complete diagnosis, so the first design warned on the tie alone. Measuring the production book contradicted it: 68 of 329 rows sit in a tied group, **30 of the 31 groups are at `00:00:00`** -- the default time a new row gets -- and only 2 of the 68 are wrong. The same measurement flags 4 rows on the span rule, including the 2026-08-27 row, whose datetime is unique.

**Decision:** Ship both checks, but treat them as different things. `calculate_odometer_span_warnings` compares `odometer - odometer_start` against `distance_km` with a 1 km tolerance and is the detector. `calculate_duplicate_datetime_warnings` marks the tie and is context: it says why a chain that looks wrong got that way. The span warning sits on the odo cell, the tie warning on the start datetime cell, and neither reuses the consumption-warning row colour.

**Reasoning:** A tie is normal in this book because the app supplies `00:00` and the user rarely types a time, so warning on it alone is about 97% noise and still misses a third of the known-bad rows. The span rule is independent of ordering, so it survives an insert, a delete, or a re-dated row -- the mechanisms that broke the 2026-08-27 row without it ever being edited. The 1 km tolerance exists for a measured case: a half kilometre carried across the 2024/2025 year boundary is a rounding artefact, not an error, and the grid shows odometers to whole kilometres anyway.

**Deliberately not changed:** the `00:00` default and the `created_at` tie-break are the upstream cause, and both are left alone. Moving either renumbers every trip and re-derives every starting odometer across the whole book, which is a separate decision with its own evidence requirements.

**Related:** [Task 79](./_tasks/_done/79-odometer-span-inconsistency/); [BIZ-003](#biz-003-legal-margin-limit) (the periods a wrong span feeds).

---

## 2026-09-07: Route Map Origin/Destination Routing

### ADR-037: The route mode comes from the trip's own text, decided in Rust

**Amended by [ADR-055](#adr-055-places-are-entities-trips-and-routes-reference-them-by-id) (task 88):** `mode_for` now compares the place IDs of the trip, not the normalised text. The rest of this entry is the history of the first version.

**Context:** [Task 72](./_tasks/_done/72-route-map-origin-destination/) replaces the V1 loop-only generator, which drew a random genetic-algorithm loop sized to a trip's distance and ignored where the trip actually went -- a Bratislava-to-Trnava row got a loop that need not pass either place. The row already carries the two strings the trip was booked with, `origin` and `destination`.

**Decision:** `mode_for` ([route_maps.rs](./src-tauri/core/src/commands_internal/route_maps.rs)) compares `normalise(origin) == normalise(destination)`: equal means `RouteMode::Loop` (unchanged V1 behaviour), different means `RouteMode::Direct`, a fresh A-to-B route. There is no toggle -- the frontend never inspects the two strings itself, it only renders whichever mode `start_route_for_trip` returns. An origin or destination that normalises to empty is an `Err`, surfaced as a visible error, never a silent loop.

**Reasoning:** ADR-008 already rules out a second copy of this comparison living in Svelte. Reusing `normalise` -- the same function [task 75](./_tasks/_done/75-place-book/)'s place book keys its aliases on -- means a trip typed "Bratislava" and one typed "bratislava " match the same book entry and pick the same mode, with one normalisation rule instead of two that could drift apart. Treating an empty endpoint as an error rather than falling back to a loop matters specifically because this map is legal evidence: a silently wrong map is worse than a page that says routing needs both fields filled in.

**Related:** [Task 72](./_tasks/_done/72-route-map-origin-destination/); [ADR-035](#adr-035-the-geocoder-is-not-restricted-by-country) and [ADR-032](#adr-032-places-are-placed-by-a-human-never-by-a-confidence-heuristic) (the place book `mode_for` reads endpoints from); [docs/features/route-maps.md](./docs/features/route-maps.md).

### ADR-038: Alternatives are ordered by duration; deviation labels, never reorders

**Context:** Direct-mode routing can return more than one road option from OSRM. The obvious second axis to sort by is deviation from the trip's recorded distance -- showing "the one closest to what was already logged" first.

**Decision:** Alternatives stay in the order OSRM returns them -- fastest first -- for as long as the route has exactly two points. `fetch_alternatives` ([osrm.rs](./src-tauri/core/src/route_map/osrm.rs)) requests `MAX_ALTERNATIVES = 3` and never sorts the response; `route_direct_internal` computes a `deviation_percent` per alternative with the same `deviation` helper Loop mode uses, but that number is display-only, it labels an entry and never moves it. A route with more than two points, including a round trip's own closing leg, sends no `alternatives` parameter at all: OSRM only offers alternatives for a plain two-point request and returns the single through-route regardless for anything longer, so the UI shows "alternatives unavailable" instead of a list that looks live but cannot change.

**Reasoning:** Reordering by deviation would put the road route that happens to match the logged kilometres first, which sounds helpful until the logged number is itself the thing in question -- that is exactly the deviation this app exists to surface, not launder by promoting whichever route agrees with it. OSRM's own order is the routing service's opinion of what a driver would actually take, which is what "alternative routes" means to a user. Keeping the two concerns separate, order by what a driver would pick, label by how far it sits from the logged trip, means neither number can quietly stand in for the other's job.

**Related:** [Task 72](./_tasks/_done/72-route-map-origin-destination/); [ADR-008](#adr-008-remove-frontend-calculation-duplication) (the deviation math has one home); [docs/features/route-maps.md](./docs/features/route-maps.md).

### ADR-039: `distance_km` is never rewritten from a route's road distance

**Superseded by [ADR-048](#adr-048-the-routed-distance-can-be-written-back-behind-the-warning-this-adr-asked-for):** the Decision below is no longer true. `apply_route_distance` writes `distance_km` from a route's road distance. What survives is the Reasoning: the write is never a side effect, it names the consumption period and the 20 % margin it moves before it happens, and it carries the odometer cascade with it. This ADR named "a follow-up task ... carrying exactly that warning" as the intended path; ADR-048 is that task.

**Context:** A generated or edited route's road distance routinely differs from the trip's recorded `distance_km` -- that gap is exactly what the deviation percentage exists to display. Now that Direct mode can produce an accurate, road-following distance for a real A-to-B trip, overwriting the logged value with it is technically easy and would make the two numbers agree.

**Decision:** Nothing route-map related ever writes `distance_km`. `generate_route_internal`, `route_direct_internal` and `save_trip_route_internal` all take the trip's distance as an immutable input (`target_km`) and never call back into the trips table. Reconciling a deviation -- deciding the logged kilometres were wrong and should be corrected -- stays a decision the user makes explicitly on the trip row, never a side effect of looking at a map.

**Reasoning:** `distance_km` feeds the consumption rate (l/100km) and the [20% legal margin](#biz-003-legal-margin-limit), both computed straight from the logged number. A route-map save silently nudging it would move which fuel-consumption period a fill-up lands in and which side of the margin a period sits on, with no warning and no record of why the number changed. A follow-up task is expected to add an explicit "apply this distance to the trip" action carrying exactly that warning; until it ships, the map stays read-only with respect to the number it is illustrating.

**Related:** [Task 72](./_tasks/_done/72-route-map-origin-destination/); [BIZ-003](#biz-003-legal-margin-limit); [ADR-048](#adr-048-the-routed-distance-can-be-written-back-behind-the-warning-this-adr-asked-for).

### ADR-040: The waypoint editor is mode-agnostic

**Context:** [Task 72](./_tasks/_done/72-route-map-origin-destination/) also deferred re-anchoring the genetic algorithm at an arbitrary geocoded point, so a distant Loop row (a "Bratislava -- Bratislava" trip that actually visited a distant town) still loops around the home base -- doing better needs a distance matrix the app does not have. Something still has to make that recoverable without one.

**Decision:** `insert_waypoint` and the drag-to-edit flow in `route_direct_internal` know nothing about how the route was produced. A route is just an ordered list of `{lat, lon}` waypoints; dragging the line inserts a new point into that list by nearest-vertex geometry against whichever polyline is currently drawn, whether that polyline came from the genetic algorithm (Loop) or from geocoded endpoints (Direct). The frontend's `reroute()` sets `mode = 'direct'` the moment an edit happens: editing produces a concrete road route, so an edited loop becomes a direct route, which is the escape hatch itself. **Amended by [ADR-060](#adr-060-an-edited-loop-stays-a-loop-amends-adr-040):** an edited loop now stays a loop.

**Reasoning:** Building a distance matrix good enough to re-anchor the GA is real work with no clear payoff size (how often does a Loop row's home base genuinely need to move?). A mode-agnostic editor sidesteps the question: a user who notices a loop passing nowhere near the right town can already drag it there today, one via point at a time, using the same mechanism Direct mode's own editing needed anyway. The interim answer costs nothing extra to have built, because it was going to be built for Direct mode regardless.

**Related:** [Task 72](./_tasks/_done/72-route-map-origin-destination/) -- deferred: re-anchoring the GA; [ADR-029](#adr-029-waypoints-persist-as-coordinates-not-dataset-indices) (coordinates as identity is what makes a waypoint list mode-independent in the first place).

### ADR-041: Round-trip normalisation is symmetric, and lives entirely in Rust

**Context:** Task 20 (within [Task 72](./_tasks/_done/72-route-map-origin-destination/)) persists a `round_trip` flag and appends a closing leg back to the route's own start when it is set. The append/strip logic first lived at each frontend call site that could reach `route_direct`, keyed on "if `round_trip` is true, close the list." That guard was one-directional, and the same bug -- a closed waypoint list reaching `route_direct_internal` with `round_trip: false` -- recurred three times against three different frontend entry points: reopening an already-saved round trip and re-ticking the box, cold-loading a saved round trip and unticking it as the very first action before any recalculation, and `runDirect`'s own catch block nulling `baseWaypoints` on a failed OSRM request so the next call fell back to the still-closed `savedRoute.waypoints`.

**Decision:** `route_direct_internal` normalises the waypoint list to match `round_trip` on every call, in both directions: append a clone of the first point when `round_trip` is true and the list is open, strip the trailing point back off when `round_trip` is false and the list is already closed. A closed list arriving with `round_trip: false` can only mean "this function closed it before," because `mode_for` already routes a same-place row through Loop, never Direct -- so the guard is unambiguous regardless of what shape the frontend hands it.

**Reasoning:** Three fix rounds against three call sites is a pattern, not three unrelated bugs: the frontend has as many places that can leak a stale shape as it has ways to reach this function, and patching them one at a time only ever fixes the ones found so far. Per ADR-008 one Rust function is supposed to be authoritative; making it defend its own invariant on every call, rather than trusting a caller to hand it pre-normalised state, is what actually closes the class of bug instead of the next instance of it.

**Related:** [Task 72](./_tasks/_done/72-route-map-origin-destination/) -- Task 20 (persist the round trip flag); [ADR-008](#adr-008-remove-frontend-calculation-duplication).

---

## 2026-09-07: Development Environment

### ADR-036: The development environment is Linux-first

**Context:** [Task 73](./_tasks/_done/73-web-first-migration/) deleted the desktop app. The only shipped artifact is a Debian container, and `test.yml` runs the whole integration suite on `ubuntu-latest`. The product code was already platform-clean, but the dev harness was not. Three parts of it were Windows-bound, and the worst failed **silently**: the `test:integration:*` npm scripts used the cmd.exe form `set X=Y&&`. Under `sh`, `set TIER=1` sets positional parameters and exports nothing. The wdio config then ran all four tier globs, and `test:integration:docker` spawned a local binary on port 3457 instead of driving the container on 3456. No error was raised. The wrong thing just happened.

**Options considered:**
1. Keep PowerShell and install `pwsh` on the Linux machine.
2. Use bare `TIER=1 npm run ...` in the scripts - POSIX-clean, but it breaks cmd.exe.
3. Move to `cross-env` and port the committed hooks to bash.

**Decision:** Option 3. The development environment is Linux-first.

- Committed Claude Code hooks are **bash**. `.claude/hooks/pre-commit.ps1` is now `pre-commit.sh`.
- npm scripts that set environment variables use **`cross-env`**.
- `.gitattributes` pins line endings with `* text=auto eol=lf`, so line endings are a property of the repo and not of each developer's `core.autocrlf`.

**Reasoning:** The dev machine should match what CI runs and what the image is. `settings.json` has no per-platform hook selection, so one hook form must work everywhere. bash is on all three platforms (git-bash on Windows), `pwsh` is not, and installing PowerShell on the Linux machine would keep two implementations of one hook alive for no gain. This repo is public and CI keeps a `windows-latest` leg, so the fix had to keep Windows working. `cross-env` is one small dev-only dependency that does exactly that, which bare `VAR=value` does not.

Linux also buys a capability Windows cannot give: `--network=host`. Several integration specs start a mock HTTP server in the test process and hand the backend a `127.0.0.1` URL. Docker Desktop for Windows cannot put a container in the host's network namespace, so `paperless-integration.spec.ts` never passed locally there. On Linux it passes, and local Docker-mode runs finally match CI exactly.

**Consequence:** A new `.ps1` hook is a regression. The `windows-latest` and `macos-latest` backend CI legs stay - they are cheap, and once no human runs Windows they are the only guard on the `#[cfg(not(unix))]` branch in [main.rs](./src-tauri/web/src/main.rs).

## 2026-09-06: Place Book

### ADR-032: Places are placed by a human, never by a confidence heuristic

**Context:** The place book ([task 75](./_tasks/_done/75-place-book/)) gives every place string in the logbook a coordinate. The brainstorm assumed a rule that would auto-accept a geocoder result when it looked confident enough, leaving only the doubtful ones for review. Profiling the production database killed the sketched rule outright: the strings are **street addresses**, not town names, so "the geocoder's returned name equals the query" can never fire for them.

**Options considered:**
1. Accept when exactly one candidate's name matches the query — impossible for addresses.
2. Accept when only one candidate comes back at all.
3. Accept when the top candidate leads the runner-up by a margin on Nominatim's `importance` score.
4. No auto-accept: a human confirms every place, once.

**Decision:** Option 4. Nothing is placed without a person accepting a suggestion or dropping a pin.

**Reasoning:** The list is **closed at 47 places** and grows by a handful a year, so the entire exercise is one pass of roughly fifteen minutes — the clicking a heuristic saves is nearly free to do by hand. Any threshold would be tuned to one geocoder's scoring and would break silently when the provider is swapped, which the design's `GeocodeProvider` trait exists to allow. Decisively: a wrongly accepted pin does not announce itself — it surfaces later as a map of the wrong place attached to an export that is legal evidence. The cheapest way not to guess wrong is not to guess.

### ADR-033: Aggregates over trips are computed, not stored

**Superseded in part by [ADR-055](#adr-055-places-are-entities-trips-and-routes-reference-them-by-id):** for places. The place list is now a table, and trips point to a place by ID. The route counters (`usage_count`, `last_used`) stay derived.

**Context:** The Miesta section lists every place a trip refers to. It could equally be a stored list that `create_trip` / `update_trip` / `delete_trip` keep in step. The same question applies to [routes](./src-tauri/core/src/db.rs), whose `usage_count` and `last_used` are stored aggregates of exactly that kind ([task 76](./_tasks/76-route-usage-counter-drift/)).

**Decision:** **Aggregates over trips are computed, not stored**, in both places.

- The place list is derived — the distinct normalised place strings in `trips`, left joined onto a `places` table that stores nothing but coordinates and how they were set.
- `routes.usage_count` and `routes.last_used` are likewise derived in `get_routes_for_vehicle`, leaving only `distance_km` stored. An inner join drops orphan rows for free, and no counter backfill is needed because nothing is being corrected — the stored numbers stop existing.

**Reasoning:** This codebase already contains the counterexample. [routes](./src-tauri/core/src/db.rs) stores a `usage_count` maintained by write paths, and it is **wrong in 52 of its 96 rows** ([task 76](./_tasks/76-route-usage-counter-drift/)): `update_trip` counts a second time, deleting a trip never decrements, and rows outlive every trip that justified them. Three write paths had to agree forever, and they did not. A derived list cannot drift — a place appears when a trip names it and disappears when the last one stops — costs nothing at tens of rows, and needs no backfill migration. The accepted cost is an orphan: a `places` row whose trips are all deleted keeps its coordinates on disk, invisible in the list. That is a point nobody asks for, not a wrong answer.

The decisive evidence for `routes` specifically: the stored counter has **no observable effect today**. It is read in exactly one place — the `ORDER BY usage_count DESC` at `db.rs:477` — and [TripRow.svelte](./src/lib/components/TripRow.svelte) then flattens the result into a `Set` and re-sorts it alphabetically, discarding the ordering entirely. There is no behaviour to preserve, which is why deriving costs nothing and maintaining would mean holding three invariants forever to feed a value nobody reads.

### ADR-034: The book displays the spelling trips already use, not the geocoder's

**Superseded in part by [ADR-055](#adr-055-places-are-entities-trips-and-routes-reference-them-by-id):** the display name is now the stored `places.name`. Trips no longer hold a spelling.

**Context:** A geocoder returns an official rendering — full diacritics, canonical street form, country suffix. The logbook's own strings are plain ASCII and were normalised by a one-off cleanup on 2026-09-06.

**Decision:** `places.display_name` holds **the trip's own spelling, verbatim**. The geocoder's label is shown while choosing and then discarded, never stored.

**Reasoning:** The trip-entry autocomplete offers `display_name`. If that were the geocoder's rendering, picking a suggestion would write a *new* string into the trip — one differing from every row already using the plain form — and the spelling fragmentation the cleanup had just removed would grow straight back, one autocomplete selection at a time. The book's job is to point at places, not to rename them.

### ADR-035: The geocoder is not restricted by country

**Context:** [Task 72](./_tasks/72-route-map-origin-destination/)'s design pinned Nominatim to `countrycodes=sk`, on the assumption that a Slovak logbook names Slovak places.

**Decision:** No country filter is applied.

**Reasoning:** The production data contradicts the assumption: five of the 47 places are in Czechia or Hungary, and a single Czech address accounts for 39 trips. The restriction would fail those outright, with a pin-by-hand as the only fallback for the most-travelled foreign destination in the book. The usage obligations that actually matter — an identifying User-Agent and one request per second — are unaffected by dropping it.

---


## 2026-09-04: Image Publishing Channels

### ADR-031: Two Channels — `:main` Moves, `:latest` Is Cut

**Builds on** [ADR-030](#adr-030-the-desktop-app-is-deleted-the-container-is-the-only-build).

**Context:** ADR-030 made the ghcr image the only artifact this project ships, and a `v*` tag the only thing that publishes one. That left a gap between releases: [test.yml](./.github/workflows/test.yml) builds the image on every push to `main`, runs three integration tiers and the env-pinned suite against it, and then **throws it away** — the tar is a one-day artifact. Running the tip of `main` on the homelab meant building it by hand, so changes went untested-in-real-use until someone decided to cut a version.

**Decision:** Publish two channels with a hard ownership boundary.

| Tag | Moves | Published by | Means |
|-----|-------|--------------|-------|
| `:main` | yes, per green build | [test.yml](./.github/workflows/test.yml) `publish-main-image` | tip of `main`, all tests green |
| `:main-<short-sha>` | never | same job | that exact commit, pinnable |
| `:latest` | yes, per release | [release.yml](./.github/workflows/release.yml) (promotes `:main-<short-sha>` since [ADR-051](#adr-051-a-release-promotes-the-tested-image-and-publishes-upgrade-notes)) | last version someone cut |
| `vX.Y.Z` | never | same job | that release |

CI never touches `:latest` or `vX.Y.Z`; [`/release`](./.claude/skills/release-skill/SKILL.md) never touches `:main`. Both halves are stated in the workflow comments and in the release skill so neither drifts into the other's tags.

**Reasoning, point by point:**

1. **The tested tar is republished, not rebuilt.** `integration-build-docker` already uploads the built image as an artifact so the tier jobs can share it; the publish job downloads that same artifact, `docker load`s it and re-tags. The bytes on ghcr.io are therefore the bytes the suite passed against — a rebuild could differ (base-image drift, a dependency resolving differently) and would prove nothing that the first build already proved, at the cost of several minutes.

2. **`needs` is the whole gate, and it needs no `always()`.** The job depends on `backend-tests`, `integration-build-docker`, `integration-test-docker` and `integration-test-docker-env`. A job-level `if` without a status-check function still requires every `needs` job to have succeeded, and matrix needs require *all* legs — so a single red tier or a failing Windows backend run publishes nothing.

3. **`:main-<short-sha>` exists because a floating tag cannot be rolled back.** If a green-but-broken build moves `:main`, the alternatives without a pinned tag are "wait for the next green main" or "drop back to `:latest`", which can be many commits behind. One extra `docker tag` line buys a real rollback target. The cost is one manifest per main commit; pruning is a problem for later, not a reason to skip it now.

4. **`:main` over `:prerelease` or `:edge`.** The tag names the branch it tracks, so its provenance is unambiguous at a glance in a compose file, and the scheme extends if another branch is ever published. `:edge` is the Docker-ecosystem idiom but says nothing about where the bytes came from.

5. **No `workflow_dispatch` escape hatch.** [check-file-changes](./.github/actions/check-file-changes/action.yml) short-circuits to `has_code_changes=true` for every non-PR event, so the docs-only skip applies to pull requests only and *every* push to `main` already runs the full suite and publishes. A manual trigger would duplicate a path that cannot be skipped.

**Consequences:**

- **A green `main` is now a published artifact, so main is a deployment target.** Anything merged is immediately pullable by the homelab. This raises the stakes on merging directly to `main` — the safety net is that the publish gate is the full suite, not a subset.
- **Pull requests publish nothing.** The `if` requires `github.event_name == 'push'` on `refs/heads/main`; fork PRs get a read-only `GITHUB_TOKEN` and must never be able to move a published tag regardless.
- **Both channels remain linux/amd64 only.** Neither this job nor `release.yml` builds arm64, so a Raspberry Pi still needs its own build. Unchanged by this decision, and worth its own task if it ever matters.

**Related:** [Task 74](./_tasks/_done/74-main-branch-image-channel/), [ADR-030](#adr-030-the-desktop-app-is-deleted-the-container-is-the-only-build), [docs/features/server-mode.md](./docs/features/server-mode.md).

---

## 2026-09-04: Web-First Migration

### ADR-030: The Desktop App Is Deleted; the Container Is the Only Build

**Supersedes** [ADR-001](#adr-001-desktop-app-with-tauri--sveltekit). **Completes** [ADR-024](#adr-024-homelab-server-is-the-canonical-deployment-desktop-becomes-a-browser-client).

**Context:** ADR-024 named the always-on Docker deployment canonical and demoted the desktop app to "a browser client that keeps working". That left two of everything: two export paths, two harnesses, two release pipelines, and a CI run that spent ~15 minutes per push proving a desktop build nobody launched still worked. [Task 58](./_tasks/_done/58-tauri-workspace-split/) had already moved every piece of business logic into `kniha-jazd-core`, so the desktop crate held 2 tests against core's 569. Keeping it was paying full price for a second product.

**Decision:** Delete it. `ghcr.io/mcsdodo/kniha-jazd-web:vX.Y.Z` is the only artifact this project builds, ships and tests.

1. **`src-tauri/desktop/` is gone**, along with the updater, the signing keys, the frontend's `@tauri-apps` dependencies, and the custom-database-location feature — one `/data` volume needs no path picker and no multi-PC lock dance. The workspace directory keeps the name `src-tauri/` because renaming it would rewrite every path in the repo's history for no functional gain.
2. **A `v*` tag publishes the ghcr image and nothing else** — no GitHub Release, no installer, no release notes. `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_KEY_PASSWORD` become dead repository secrets. *(Changed by [ADR-051](#adr-051-a-release-promotes-the-tested-image-and-publishes-upgrade-notes): a tag now also creates a GitHub Release with notes only.)*
3. **Docker + Chrome is the only test harness.** The tauri-driver path is gone, and with it the EdgeDriver version-chasing block whose own comment recorded CI jobs hanging "for hours via retries". WebdriverIO now spawns the headless `kniha-jazd-web` binary locally, or talks to a container.
4. **Playwright and vitest are deleted rather than wired up** (D1). Both were test scripts no CI job invoked; vitest matched zero files, and per [ADR-008](#adr-008-remove-frontend-calculation-duplication) the frontend holds no logic to unit-test. A test script that exists but runs nowhere is worse than no script, because it reads as coverage.
5. **Receipt-processing progress is an accepted loss** (D3). The desktop path emitted progress events over `app.emit`; no SSE or polling replacement is built, and the UI that consumed them is deleted rather than stubbed. ADR-024 already made Paperless the sole intake channel.

**Reasoning:** The deletion had to be paid for before it was taken. Web-mode export ignored the user's hidden columns and sort direction, and dropped the synthetic "Prvý záznam" row carrying the year-opening odometer — so deleting desktop first would have silently degraded the printed logbook. Both closed before anything was removed. The same rule drove the test work: every mode-conditional skip was fixed and proven green under the surviving harness *while the Tauri harness still existed*, so coverage this migration would otherwise have dropped showed up as a red job rather than as a deleted file.

That surfaced three tests that were not covering what they claimed. `export.spec.ts` had never asserted anything under the desktop harness — that path opens the system browser, creating no WebDriver window, so every assertion sat inside an `if` that could not be true. The BEV badge test was skipped as flaky but failed deterministically on a case mismatch against a CSS `text-transform`. And the env-pinned suite, covering [Task 68](./_tasks/_done/68-env-managed-settings-ui/) and [Task 69](./_tasks/_done/69-pin-gated-secret-reveal/), had never run in CI at all.

**Two consequences worth stating outright:**

- **GitHub Releases stop entirely.** Already-installed desktop copies are not migrated or redirected; they keep polling an updater endpoint that will never serve another release, which is harmless. They are simply obsolete. The only announcement is the [CHANGELOG](./CHANGELOG.md) entry — no in-app notice, no farewell build.
- **Folder-scanned receipts survive as an unmaintained path, not the intake channel.** The local scanning UI still works and is still tested, but Paperless is the supported route. Deleting the folder path is a separate decision about a feature, not about a deployment target.

**Coverage invariants this migration was held to** — both mechanically checked:

- **I1:** every `test:*` script in [package.json](./package.json) is invoked by a job in [test.yml](./.github/workflows/test.yml), or the script no longer exists. The tier scripts satisfy this by delegating to `test:integration`, which the Docker jobs run.
- **I2:** `grep -rnE "describeNotIn[A-Za-z]+\(|it\.skip\(|this\.skip\(\)" tests/integration/specs/` returns nothing. All nine skip constructs were fixed, removed with their feature, or made moot by there being one mode.

**Related:** [Task 73](./_tasks/_done/73-web-first-migration/), [ADR-017](#adr-017-lan-only-cors-without-authentication) (unchanged — still no authentication), [ADR-018](#adr-018-workspace-members-over-feature-flags), [docs/features/server-mode.md](./docs/features/server-mode.md).

---

## 2026-09-03: Copy Trip Row

### BIZ-024: A Copied Row Is Dated Today, Clamped Into the Year Being Viewed

**Context:** [Task 71](./_tasks/_done/71-copy-trip-row/) adds a copy button that duplicates a trip's route into a new row dated today. "Today" is unambiguous only while the grid shows the current year. The year picker means the user may well be looking at 2025 in September 2026 — and the literal current date then belongs to a year the open grid cannot display.

**Decision:** The target date is resolved against the year the grid is showing ([trip_copy.rs](./src-tauri/core/src/calculations/trip_copy.rs)):

| Viewed year | Target date |
|-------------|-------------|
| the current year | today |
| a past year | 31 December of that year |
| a future year | 1 January of that year |

**Reasoning:** Saving a trip into 2026 while the user is looking at 2025 makes the row vanish the instant it is written, with no error and nothing on screen to explain it — the worst kind of failure, because it looks like the save was lost. Clamping keeps the row where the user is looking. The direction of the clamp follows from which end of the year is nearest to "now": a past year is behind us, so its last day is closest; a future year is ahead, so its first is.

**Consequence — only the time-of-day travels, never the source date.** The copied row takes the source trip's start `HH:MM` and its end `HH:MM` **plus the source's day span**. Carrying the day offset is what keeps a 22:00 → 02:00 trip overnight; dropping it would land the end four hours *before* the start. One accepted edge: an overnight trip copied into a past year starts 31 December and ends 1 January of the next — the start stays inside the viewed year, which is what the grid needs.

**Not copied: fuel, energy, costs, notes, invoice links.** A fill-up is a one-off event, not a property of a route. Copying `fuel_liters` would feed a fabricated fill-up into the consumption rate and the [20 % margin](#biz-003-legal-margin-limit) calculation. The command returns a `CopiedTripDefaults` struct that has no such fields, so the exclusion holds at compile time rather than relying on a frontend that remembers to skip them.

**Not copied either: an implausible distance.** A stored `distance_km` outside `(0, 9999]` is corruption from the old delta-accumulation bug, and `tryAutoFillDistance` already refuses to seed a new row from such a route. The copy path is another way to seed a row, so it applies the same bound and returns `0.0`, which the frontend renders as an empty field for the user to fill.

**A copied distance is a default, not a decision.** The seeded km is treated as auto-filled, not user-typed: changing the route on a copied row replaces it, exactly as picking a route on a blank row fills it. Without that, the row would keep the old route's km while its times re-inferred around the new one — a 400 km journey saved as 47 km, feeding the consumption and margin math. A distance the user actually types wins over both.

**Per [ADR-008](#adr-008-remove-frontend-calculation-duplication) the rule lives in Rust**, split the same way [BIZ-014](#biz-014-opt-in-auto-fill-of-trip-startend-times)'s time inference is: a pure function taking `(source, year, today)` with no clock and no DB, plus a thin wrapper supplying both. `year` arrives off the wire in server mode, so an out-of-range value returns `Err` rather than panicking inside `from_ymd_opt(...).expect(...)`.

**Known limitation — "today" is the host's day, not the viewer's.** The wrapper reads `Local`, which is the user's calendar day on the desktop but the *server's* in server mode: a container on `TZ=UTC` serving a browser on UTC+2 dates a 01:00 copy to the previous day. The grid's own `defaultNewDate` derives its date in UTC, so the two new-row paths can also disagree by a day near midnight. Resolving it properly means passing the client's date in as a parameter; until then the year clamp still guarantees the row lands in the visible grid.

**Related:** [Task 71](./_tasks/_done/71-copy-trip-row/) — [01-task.md](./_tasks/_done/71-copy-trip-row/01-task.md), [02-plan.md](./_tasks/_done/71-copy-trip-row/02-plan.md); [BIZ-014](#biz-014-opt-in-auto-fill-of-trip-startend-times) (whose jitter the copy deliberately suppresses); [BIZ-008](#biz-008-odo-auto-calculation).

---

## 2026-08-10: Route Map Integration

### ADR-028: Only the Polyline Is Persisted; Tiles Live in a Disposable Cache

**Context:** [Task 70](./_tasks/70-route-map-integration/) generates a plausible driving route for a trip, draws it in the app, and rasterises it into the printed export as an attachment page. Three artefacts fall out of that pipeline and each could plausibly be stored: the chosen route (waypoints + the OSRM polyline), the OSM raster tiles the printed image is composited from, and the finished PNG itself. Storing all three is the obvious reading of "save the map" — and it is the expensive one. A rendered attachment is several hundred KB; a year of them would grow the database by roughly 10 MB, land in every automatic backup, and force [Task 32](./_tasks/32-portable-csv-backup/)'s portable CSV backup to base64 a binary column that no other table needs.

**Decision:** The database stores **only what cannot be recomputed**: the waypoints, the encoded polyline OSRM returned, the target and road distances, the dataset version and a timestamp — a few KB per trip, in a `trip_routes` table ([migration](./src-tauri/core/migrations/2026-08-10-100000_add_trip_routes/)).

1. **No image is persisted anywhere.** The attachment PNG is rasterised at export time and base64-embedded into the HTML document; nothing writes it to disk ([render.rs](./src-tauri/core/src/route_map/render.rs)).
2. **OSM tiles are cached**, in a cache subdirectory of the app data dir (`tile_cache_dir` in [route_maps.rs](./src-tauri/core/src/commands_internal/route_maps.rs)) — a directory deliberately separate from the database and the backups folder, so that deleting it is always safe.
3. **The bounding box and the GA seed are not stored either.** The box is derived from the polyline in microseconds; the seed has nothing to replay, because "regenerate" means *a fresh random route*, not the same one again.

**Reasoning:** Cache loss must cost a re-fetch and nothing else, and that property is what keeps the rest of the app untouched by this feature. The now-removed Move Database feature moved the database and its backups folder; the tile cache stayed behind and simply refilled. Backups need no new format. The portable CSV backup stays textual. Had the PNG been a column, every one of those would have needed a decision.

**Two guards keep cache loss cheap rather than lossy** ([tiles.rs](./src-tauri/core/src/route_map/tiles.rs)):

- **Failures are never cached.** A non-2xx response and an empty body both return an error *before* anything is written. Caching an error page or zero bytes poisons that tile for every future export, and the only cure is finding and deleting a directory the user does not know exists.
- **Tiles are written to a temp file and renamed.** A crash or a full disk mid-write leaves either the whole tile or nothing — never a truncated PNG that is then served from cache indefinitely.

**Trade-offs accepted:** A cold cache makes the first export slower, and OSM's tile usage policy caps concurrency at two connections, so that cost is real. It is bounded in practice: every route starts at the same home base, so successive maps overlap heavily at the zoom levels involved. Regenerating a saved map is also impossible by design — the polyline *is* the saved result, and a user who wants a different route generates and saves a new one.

**Related:** [Task 70](./_tasks/70-route-map-integration/) — [01-task.md](./_tasks/70-route-map-integration/01-task.md), [02-design.md](./_tasks/70-route-map-integration/02-design.md); [ADR-029](#adr-029-waypoints-persist-as-coordinates-not-dataset-indices); [docs/features/route-maps.md](./docs/features/route-maps.md).

---

### ADR-029: Waypoints Persist as Coordinates, Not Dataset Indices

**Context:** Routes are assembled by a genetic algorithm choosing settlements from a bundled 67-node Slovak dataset ([Task 61](./_tasks/61-route-map-poc/)). Inside that algorithm a route *is* a list of indices into the dataset — that is the whole representation, and the [POC](./_tasks/61-route-map-poc/02-design.md) persisted nothing else. Storing indices is smaller, self-validating, and reads naturally. It is also a shape that cannot express a point which is not in the dataset.

**Decision:** A waypoint persists as `{ lat, lon, name?, node_idx? }` ([models.rs](./src-tauri/core/src/models.rs)). The **coordinates are the identity**; `node_idx` is optional provenance recording that the generator picked this point out of the dataset, and is absent for any point that did not come from there.

**Reasoning:** V1 has exactly one route producer, but the planned V2 editor adds a second: a user dragging a point onto a road that is not one of the 67 nodes. An index-only column cannot represent that waypoint at all, so V2 would have to migrate every stored route — rewriting rows whose original meaning ("node 14") is only recoverable by consulting the same dataset version that wrote them. Paying two floats per waypoint now avoids a migration that gets harder the more routes exist. Storing coordinates also decouples saved routes from the dataset: regenerating the node set (or changing the home base) cannot silently re-point an existing map at a different village.

**Consequence — `node_idx` must never be defaulted.** `0` is a valid index: it is the home base, the node every route begins and ends at. A `#[serde(default)]`, an `unwrap_or(0)`, or a `NOT NULL DEFAULT 0` column would turn "a human placed this point" into "this point is home". It is `Option<i32>`, and is omitted from the stored JSON entirely when absent — never written as a zero.

**Trade-offs accepted:** The stored waypoint list can drift from the dataset — a node renamed or moved in a future dataset version leaves old routes carrying the old name and coordinates. That is the correct behaviour for a logbook: a saved map is evidence of what was recorded, not a live query. `dataset_version` records which node set produced the route, and is nullable so that a V2 route containing hand-placed points can record that it corresponds to no single dataset version.

**Related:** [Task 70](./_tasks/70-route-map-integration/) — [02-design.md](./_tasks/70-route-map-integration/02-design.md); [ADR-028](#adr-028-only-the-polyline-is-persisted-tiles-live-in-a-disposable-cache); [docs/features/route-maps.md](./docs/features/route-maps.md).

---

## 2026-08-10: PIN-Gated Secret Reveal

### ADR-027: Secrets Leave the Backend Only Through a Throttled, PIN-Gated Command

**Context:** [ADR-025](#adr-025-env-pinned-secrets-are-echoed-back-to-the-settings-page) accepted that "a pinned token is readable by anyone who can reach the app", on the grounds that this is "the same trust boundary [ADR-017](#adr-017-lan-only-cors-without-authentication) already accepts for the data itself". That reasoning had a hole: ADR-017's boundary is a **CORS allowlist**, and CORS is a browser control. It governs what a page from another origin may do; it does nothing about a direct HTTP client. Verified against a running instance — `curl` with no `Origin` header reached every RPC command, and `get_receipt_settings` returned the Gemini key in full. Three commands were handing out credentials with no challenge: `get_receipt_settings`, `get_local_settings_for_ha`, and (from ADR-025) `token_env_value` on the two settings responses.

**Decision:**

1. **No ordinary read returns a secret.** Settings responses report only `hasToken` / `has_gemini_api_key`. `get_local_settings_for_ha` is deleted outright — it returned the full HA token and nothing referenced it.
2. **One dedicated command, `reveal_secret(field, pin)`**, with `field` a closed enum so it cannot be aimed at arbitrary settings. It returns the *effective* value (env override included), because the point of revealing is to see what is live.
3. **Authorization is decided by code path, not by a claim.** The Tauri wrapper passes `RevealAuth::LocalTrusted`; the HTTP dispatcher always passes `RevealAuth::Pin`, and a missing `pin` argument becomes `Pin("")` rather than a local caller. The dispatcher cannot construct `LocalTrusted`, so the desktop exemption is structural rather than a permission flag to bypass.
4. **The PIN comes from `KNIHA_JAZD_REVEAL_PIN`**, is compared in constant time, and is required on **every** reveal — no session, no caching. With the variable unset, reveal is disabled on the server; the server still starts, because a forgotten variable should cost an eye icon, not the homelab.
5. **Throttled**: 5 consecutive failures lock reveal out for 60s, escalating to 5/15/60 minutes. The counter is global, not per-IP — a per-IP counter is defeated by rotating source addresses on a LAN.

**Reasoning:** Credentials are qualitatively different from the app's own data: they grant access to Google, Home Assistant, and Paperless, far beyond anything in this database. ADR-017's no-login model remains right for trips and invoices, and this changes nothing there. Throttling is what makes a short (4-character) PIN meaningful — 10,000 combinations fall in seconds unthrottled, so without it the gate would be decoration.

**Supersedes:** the trade-off paragraph of [ADR-025](#adr-025-env-pinned-secrets-are-echoed-back-to-the-settings-page). Revealing the live value is still the behavior — the operator wants to confirm *which* credential is active — but it is no longer free to anyone on the network.

**Trade-offs accepted:** losing the PIN loses in-app reveal (the values remain readable where they were set); and an attacker on the tailnet can lock the operator out by burning attempts, which on a closed network is the right failure direction — denial beats disclosure.

**Related:** [Task 69](./_tasks/69-pin-gated-secret-reveal/) — [01-task.md](./_tasks/69-pin-gated-secret-reveal/01-task.md), [02-design.md](./_tasks/69-pin-gated-secret-reveal/02-design.md); [docs/features/settings-architecture.md](./docs/features/settings-architecture.md).

---

## 2026-08-10: Command Side Effects Belong in Core

### ADR-026: A Command's Side Effects Live in Core, Not in the Tauri Wrapper

**Context:** `get_trip_grid_data` pushed the suggested fillup to a Home Assistant `input_text` helper. That push lived in the Tauri wrapper ([desktop/src/commands/statistics.rs](./src-tauri/desktop/src/commands/statistics.rs)), while the server's RPC dispatcher called `build_trip_grid_data` and returned. Both paths computed identical data; only one had the side effect. When [ADR-024](#adr-024-homelab-server-is-the-canonical-deployment-desktop-becomes-a-browser-client) made the server canonical, the push silently stopped — no error, no log, nothing to notice. The helper's doc comment even recorded the (then-true) reasoning: "consumed only by other desktop wrappers."

**Decision:** A Tauri command's **side effects** live in core alongside its calculation, and the server dispatcher performs them too. Concretely:

1. **Both frontends share one rule.** `ha_fillup_push_payload(vehicle, grid) -> Option<(entity_id, value)>` decides *whether and what* to push; `push_ha_input_text` performs it. Both live in [core's integrations module](./src-tauri/core/src/commands_internal/integrations.rs) and are called from both frontends.
2. **A command belongs to exactly one dispatcher.** `get_trip_grid_data` moved from `dispatch_sync` to [dispatcher_async.rs](./src-tauri/core/src/server/dispatcher_async.rs) (the push needs a runtime), and the sync arm was **deleted** rather than left as a second implementation — two arms for one command is how they drift.
3. **Side effects are regression-tested at the server boundary**, not only as units: a test dispatches the real command against a stub HA and asserts the request arrives.

**Reasoning:** "Desktop-only" was a property of the deployment, not of the code, and deployments change. Anything a wrapper does beyond delegating is invisible to the other frontend, and the failure is silent by construction — a fire-and-forget side effect that never fires looks exactly like one that isn't configured.

**Scope check:** an audit of the desktop wrappers found no other divergence. The remaining multi-line wrappers are either pure delegation with long argument lists (`create_trip`, `create_vehicle`) or legitimately desktop-only capabilities — native dialogs (`move_database`, `export_to_browser`), the updater, and server control (`start_server`).

**Related:** [ADR-024](#adr-024-homelab-server-is-the-canonical-deployment-desktop-becomes-a-browser-client), [Task 52](./_tasks/_done/52-ha-suggested-fillup-push/) (which introduced the push), [docs/features/home-assistant.md](./docs/features/home-assistant.md).

---

## 2026-08-08: Env-Managed Settings in the UI

### ADR-025: Env-Pinned Secrets Are Echoed Back to the Settings Page

**Context:** [ADR-024](#adr-024-homelab-server-is-the-canonical-deployment-desktop-becomes-a-browser-client)'s Docker deployment configures Gemini/HA/Paperless through environment variables, which win over [local.settings.json](./local.settings.json.sample) at every read (`LocalSettings::load_effective` in [settings.rs](./src-tauri/core/src/settings.rs)) and cause the setter commands to refuse writes. The Settings page knew none of this: it rendered ordinary editable inputs holding env-provided values, and the guard only surfaced as a red error toast *after* the user typed. Task 68 makes the pinning visible. Doing that for a masked token forces a choice — reveal the variable *name*, or the variable's *value*.

**Decision:**

1. **Pinned fields render disabled**, each marked with a badge naming its variable (`HA_API_TOKEN`, `PAPERLESS_URL`, …) and an "env-managed" hint. Marking is per-field, not per-section: a deployment may pin `HA_URL` and leave the token file-managed.
2. **The eye icon reveals the actual value** for an env-pinned secret. `get_ha_settings` / `get_paperless_settings` gained `tokenEnvValue`, populated **only** when the variable pins the field; file-stored tokens keep today's write-only `hasToken: bool` and are never sent.
3. **The backend guards stay the enforcement boundary.** Disabling inputs is UX only — a browser client can POST `/api/rpc` directly, so the guards in [integrations.rs](./src-tauri/core/src/commands_internal/integrations.rs) keep refusing pinned writes.
4. **The page sends `null` for pinned fields** instead of their current value, so pinning one field doesn't block editing its neighbour.

**Reasoning:** On a homelab box the operator wants to confirm *which* token is actually live — the name of a variable they typed into their own compose file tells them nothing they don't know. The exposure is narrow by construction: only values the operator already controls through the deployment, never a secret that was typed into the app. For Gemini and Home Assistant this is not even new — `get_receipt_settings` and `get_local_settings_for_ha` already returned those values in full.

**Trade-offs accepted:** Server mode serves this page over LAN/tailnet, so a pinned token is readable by anyone who can reach the app. That is the same trust boundary [ADR-017](#adr-017-lan-only-cors-without-authentication) already accepts for the data itself. Rejected: revealing only the variable name (safer, but answers a question the operator isn't asking) and hiding env-managed sections entirely (loses the connection status, which is the main reason to open the page).

**Related:** [Task 68](./_tasks/68-env-managed-settings-ui/) — [02-design.md](./_tasks/68-env-managed-settings-ui/02-design.md), [docs/features/settings-architecture.md](./docs/features/settings-architecture.md), [ADR-024](#adr-024-homelab-server-is-the-canonical-deployment-desktop-becomes-a-browser-client).

---

## 2026-08-07: Always-On Homelab Deployment

### ADR-024: Homelab Server is the Canonical Deployment; Desktop Becomes a Browser Client

**Context:** The app so far ran as a desktop install whose SQLite database was synced between PCs via a gdrive-synced folder (with lock files guarding multi-PC access). Server mode ([docs/features/server-mode.md](./docs/features/server-mode.md)) and the standalone web binary ([ADR-018](#adr-018-workspace-members-over-feature-flags)) made a browser-only deployment viable, and restore-backup parity closed the last functional gap for browser users. Task 67 asks: where should the single source of truth live?

**Decision:** The canonical instance is the always-on Docker deployment on the user's homelab, reachable at `https://kniha-jazd.lacny.me` over LAN + Tailscale only (no public exposure). Concretely:

1. **Single server-side data home:** database, settings, and backups all consolidate into the container's `/data` directory (one volume to back up, one place where state lives).
2. **gdrive-synced database retired:** with one always-on server there is nothing to sync; the multi-PC lock-file dance becomes unnecessary for daily use.
3. **No auth, tailnet-extended trust:** extends [ADR-017](#adr-017-lan-only-cors-without-authentication)'s LAN trust model to the Tailscale tailnet — both are closed, owner-controlled networks, so the "trusted network, no login flow" reasoning carries over unchanged.
4. **Paperless-only receipt intake:** going forward receipts come exclusively via Paperless-ngx. Legacy folder-scanned receipt images are intentionally left behind on the old desktop machine; their metadata rows stay in the database.
5. **Versioned ghcr image is the deployment artifact:** each `v*` release publishes `ghcr.io/mcsdodo/kniha-jazd-web:vX.Y.Z` (+ `latest`) via the `docker-image` job in [release.yml](./.github/workflows/release.yml); the homelab pins/pulls these tags instead of building from source.
6. **Desktop demoted to a browser client:** existing desktop installs keep working but point at the server URL rather than owning a local database copy.

**Reasoning:** One always-on canonical instance eliminates the whole class of sync/lock/conflict problems the gdrive setup existed to mitigate, while server mode already proved the browser UI is feature-complete for daily use. Publishing a versioned image makes homelab upgrades a tag bump with a clean rollback path. Keeping exposure to LAN + tailnet preserves the no-auth simplicity that [ADR-017](#adr-017-lan-only-cors-without-authentication) committed to.

**Trade-offs accepted:**
- Availability now depends on the homelab being up (mitigated by Tailscale reachability and the `/data` backup story).
- Legacy folder-scanned receipt **images** are no longer reachable from the app (metadata retained); re-scanning into Paperless is the recovery path if ever needed.

**Related:** [Task 67](./_tasks/67-online-always-on-runner/) — [02-design.md](./_tasks/67-online-always-on-runner/02-design.md), [docs/features/server-mode.md](./docs/features/server-mode.md), [ADR-017](#adr-017-lan-only-cors-without-authentication), [ADR-018](#adr-018-workspace-members-over-feature-flags).

---

## 2026-07-15: Multi-Invoice Support (1 Fuel + N Other per Trip)

### BIZ-023: Invoice Cardinality, Sum-on-Assign, and Cent-Exact Money Math

**Context:** A trip could hold at most ONE invoice total (`receipts.trip_id UNIQUE`, `paperless_trip_links.trip_id PRIMARY KEY`), but real rides carry a fuel-up plus parking/wash/toll documents. Task 66 removes the constraint; the business rules below govern how multiple invoices interact with the trip's authoritative fields (see [docs/features/multi-invoice.md](./docs/features/multi-invoice.md)).

**Decision:**

1. **Cardinality:** max **1 Fuel** invoice per trip across BOTH sources combined (local receipt + Paperless — a trip has exactly one fill-up by design); **unlimited Other** invoices. Enforced by partial unique indexes within each store and by the backend assign pre-check across stores (error surfaced as „Jazda už má doklad o tankovaní"; the trip picker greys out fuel-covered trips via `can_attach = false`).
2. **Trip stays authoritative; sum-on-assign for Other:** assigning an Other invoice adds its amount to `trip.other_costs_eur` and appends the note; unassigning subtracts. Invoices are attached proof — manual entry without documents keeps working, and export reads trip fields only (untouched).
3. **Manual overwrite allowed, divergence surfaced:** the user can hand-edit `other_costs_eur` at any time; when it diverges from the sum of attached Other invoices, the grid shows a sum-mismatch warning (with both numbers) — never a block. Trips where any attached Other invoice has an unknown amount (legacy backfill) are excluded from the check entirely (no false warnings).
4. **Cent-exact money math (HARD requirement):** every EUR add/subtract goes through integer cents (`to_cents`/`from_cents`/`money_add`/`money_sub` in [calculations/mod.rs](./src-tauri/core/src/calculations/mod.rs)) — never raw `f64` arithmetic. Repeated assign/unassign cycles are bit-exact. All amount comparisons (double-count guard, sum-mismatch, picker compatibility) are done in cents, **replacing the ±0.01 epsilon** — picker verdict and assign behavior can never disagree on borderline values. `money_sub` clamps at 0; a zero result is stored as `None`, not `Some(0.0)`.
5. **`applied_amount_cents` snapshot rule:** each assignment stores the exact cents it added to the trip. Unassign subtracts **the snapshot**, never the live invoice price (the user may edit the price after assigning; the sum-mismatch indicator is what surfaces such edits). `NULL` snapshot = link-only assignment (double-count guard, unknown-amount invoice, legacy pre-migration link) — subtracts nothing. Fuel unassign never touches other costs; unassigning an orphaned receipt (trip deleted) just clears the link.
6. **Double-count guard (cent-exact):** if the trip has zero Other invoices and `other_costs_eur` already equals the invoice amount to the cent, assignment is link-only — the "manually pre-entered, now attaching proof" case.

**Reasoning:** Sum-on-assign keeps the trip the single source of truth for reporting while making the common flow (assign documents, totals follow) automatic. The snapshot decouples "what this invoice contributed" from "what the invoice says now", so unassign is always an exact reversal. Integer cents eliminate float drift that would otherwise accumulate over assign/unassign cycles and make cent-exact comparisons meaningless.

**Supersedes:** the schema half of [ADR-019](#adr-019-paperless-trip-link-table-is-symmetric-trip_id-primary-key) — [paperless_trip_links](./src-tauri/core/migrations/2026-07-15-100000_multi_invoice/up.sql) was rebuilt with `paperless_document_id` as PRIMARY KEY plus `assignment_type`/`amount_eur`/`title`/`applied_amount_cents` snapshots (the sum check must work offline; the grid never calls the Paperless server).

**Related:** [Task 66](./_tasks/66-multi-invoice/), [docs/features/multi-invoice.md](./docs/features/multi-invoice.md), [migration 2026-07-15-100000_multi_invoice](./src-tauri/core/migrations/2026-07-15-100000_multi_invoice/up.sql), [ADR-012](#) (forward-only migrations — the rebuild is one atomic migration directory).

---

## 2026-05-21: Datetime Is The Only Source of Trip Order

### ADR-022: Drop `sort_order`; `start_datetime` Drives Both Display and Calculation

**Context:** Trips had a separate `sort_order` integer column (defined in the [baseline migration](./src-tauri/core/migrations/2026-01-08-095218-0000_baseline/up.sql)) that could drift from `start_datetime`. The "+" button used `sort_order` for UI insertion, which propagated the drift and produced confusing "date-warning" red rows for users with chronologically valid data. Two orderings (display vs. calculation) coexisted, and they were free to disagree.

**Decision:** Drop the `sort_order` column entirely (migration [2026-05-21-100000_drop_sort_order](./src-tauri/core/migrations/2026-05-21-100000_drop_sort_order/)). `start_datetime` is the only source of trip order. New trips are auto-positioned by their datetime. The only way to change a trip's position is to change its datetime.

**Consequences:**
- Manual reordering (up/down arrows, drag-and-drop hypotheticals, the `reorder_trip` Tauri command and its `shift_trips_from_position` DB helper) is removed.
- Same-datetime trips are tiebroken by `created_at` ASC, then by `id` for full determinism.
- The `calculate_date_warnings` Rust helper, the `date_warnings` field on [TripGridData](./src-tauri/core/src/models.rs), and the `.date-warning` CSS class are all removed — date-order drift is structurally impossible, so the warning concept no longer applies.
- Migration drops the column with no data repair needed — order is computed at query time, so existing inconsistent `sort_order` values simply cease to matter.

**Reference:** [Task 65](./_tasks/_done/65-datetime-is-order/).

---

## 2026-05-04: Unified Invoice Picker

### ADR-020: Inline `InvoiceData` at the IPC Boundary (vs. `load_invoice(InvoiceRef)`)

**Superseded (2026-09-11) by [ADR-050](#adr-050-paperless-ngx-is-the-only-invoice-source):** the `InvoiceRef` enum and the inline `InvoiceData` indirection are deleted. Paperless is the only source, so the commands take a concrete document id. The reasoning below is kept because it explains why the indirection existed.

**Context:** Task 64 unifies the trip-picker for both local OCR'd receipts and Paperless-ngx documents behind a single `Invoice` trait + `check_invoice_trip_compatibility(&dyn Invoice, &Trip)` compat check (see [docs/features/unified-invoice-picker.md](./docs/features/unified-invoice-picker.md)). The original design ([02-design.md](./_tasks/_done/64-unified-invoice-picker/02-design.md)) proposed a centralized `load_invoice(db, &InvoiceRef) -> Box<dyn Invoice>` boundary function: pass an `InvoiceRef`, get back a fully-loaded invoice regardless of source. For local receipts that's trivial (`db.get_receipt_by_id`). For Paperless documents it isn't — the [paperless_trip_links](./src-tauri/core/migrations/2026-05-03-100000_add_paperless_trip_links/up.sql) table only stores `(trip_id, doc_id)`, with no doc data cached locally. Document state lives in Paperless-ngx and is fetched live.

**Decision:** Carry **inline `InvoiceData`** through the IPC boundary alongside `InvoiceRef`. The frontend already has the full Paperless row from `get_paperless_invoices`; it passes the relevant fields (datetime, liters, total_price_eur, title, assignment_type) inline. Receipts ignore the inline data — backend loads from DB by ID. Paperless docs use the inline data directly via `PaperlessInvoiceView<'a>` (a thin trait adapter at the boundary).

**Alternatives considered:**

- **Add a `paperless_documents_cache` table.** Rejected — significant scope creep just to enable a uniform load fn signature. The cache would need invalidation rules, sync logic, and would duplicate Paperless's source-of-truth role.
- **Make `load_invoice` async and fetch single doc from Paperless API per modal-open.** Rejected — adds a network round-trip in the hot UI path (proximity-sorted trip list rendered after every Assign click), and would require restructuring the sync compat check + dispatcher into async.

**Trade-offs accepted:**

- Two boundary functions instead of one (Tauri command body deserializes `InvoiceRef + InvoiceData`; sync `_internal` matches on `InvoiceRef` to either load from DB or wrap inline data). Outside this two-line dispatch, the entire codebase consumes `&dyn Invoice` — the trait abstraction goal is preserved.
- Frontend must remember to send `invoiceData = null` for receipts (caught at compile time via TS types: `Receipt`-backed adapter's `getData(): null` vs `PaperlessInvoiceRow`-backed adapter's `getData(): InvoiceData`).

**Consequences:**

- Source-dispatch confined to two named locations: [commands_internal/invoices.rs](./src-tauri/core/src/commands_internal/invoices.rs) (Rust `match InvoiceRef`) and [src/lib/invoice.ts](./src/lib/invoice.ts) (TS `adaptInvoice` factory). Outside these spots, source-checking is a smell.
- Adding a third invoice source = one Rust trait impl, one TS adapter class, one match arm in each boundary fn.
- 8 receipt-side compat tests (regression net for the compat-check refactor) all preserved their behavior — proves the trait abstraction is faithful.

**Related:** [Task 64](./_tasks/_done/64-unified-invoice-picker/), [docs/features/unified-invoice-picker.md](./docs/features/unified-invoice-picker.md), [ADR-008](#). Builds on [ADR-019](#) (Paperless schema).

---

### ADR-021: `mismatch_override` is Receipt-Only (Paperless Path Accepts-and-Ignores)

**Superseded (2026-09-11) by [ADR-050](#adr-050-paperless-ngx-is-the-only-invoice-source):** no longer true. `paperless_trip_links` now carries a `mismatch_override` column, the assign command persists the flag, and `revert_paperless_override` clears it. The "deferred until a real user need surfaces" position below is closed.

**Context:** Local receipts can be assigned to a trip even when their data conflicts with the trip's existing `fuel_liters` / `fuel_cost_eur` / `other_costs_eur`. The user explicitly confirms via the modal's "Assign and confirm" button, which sets `mismatch_override = true` on the [receipts](./src-tauri/core/migrations/2026-02-03-100000_receipt_assignment_type/up.sql) row. This persists across sessions: the assigned receipt card shows a "✓ Potvrdené" badge, signalling the user has reviewed and accepted the discrepancy. The [paperless_trip_links](./src-tauri/core/migrations/2026-05-03-100000_add_paperless_trip_links/up.sql) table has no equivalent column.

**Decision:** The unified `assign_invoice_to_trip_internal` accepts `mismatch_override: bool` for both sources, but for the Paperless arm the flag is documented as accepted-and-ignored (`let _ = mismatch_override;` with a doc comment). Schema extension to add an override column to `paperless_trip_links` is deferred until a real user need surfaces.

**Trade-offs accepted:** Paperless docs assigned with a mismatch don't surface a "Potvrdené" badge after the fact. The user can still proceed with the assignment via the same modal flow; only the persisted "I confirmed this" state is missing.

**Related:** [Task 64](./_tasks/_done/64-unified-invoice-picker/), [02-design.md "Out of Scope"](./_tasks/_done/64-unified-invoice-picker/02-design.md), [03-plan.md "Loss of mismatch_override for Paperless"](./_tasks/_done/64-unified-invoice-picker/03-plan.md).

---

## 2026-05-03: Paperless-ngx Integration Foundations

### ADR-019: Paperless Trip-Link Table is Symmetric (`trip_id PRIMARY KEY`)

**Superseded in part (2026-09-11) by [ADR-050](#adr-050-paperless-ngx-is-the-only-invoice-source):** the receipt half of the symmetry argument is gone with the `receipts` table. The link table itself stays, and its shape was already changed by the multi-invoice rebuild -- `trip_id` is no longer the primary key.

> **Superseded (2026-07-15) by [BIZ-023](#biz-023-invoice-cardinality-sum-on-assign-and-cent-exact-money-math):** multi-invoice support ([Task 66](./_tasks/66-multi-invoice/)) rebuilt the table — `paperless_document_id` is now the PRIMARY KEY (a trip can carry many links), and rows carry `assignment_type`, `amount_eur`/`title`, and `applied_amount_cents` snapshots. The UPSERT is keyed on `paperless_document_id` only. See [migration 2026-07-15-100000_multi_invoice](./src-tauri/core/migrations/2026-07-15-100000_multi_invoice/up.sql) and [docs/features/multi-invoice.md](./docs/features/multi-invoice.md).

**Context:** [paperless_trip_links](./src-tauri/core/migrations/2026-05-03-100000_add_paperless_trip_links/up.sql) mirrors the receipt↔trip 1:1 relationship. The existing [receipts](./src-tauri/core/migrations/2026-01-08-095218-0000_baseline/up.sql) table uses `id PRIMARY KEY, trip_id UNIQUE` because receipts carry their own metadata (OCR fields, file path, currency, etc.). Paperless documents live remotely; the link row holds nothing but the IDs.

**Decision:** Use `trip_id TEXT PRIMARY KEY` and `paperless_document_id INTEGER UNIQUE`. A separate surrogate `id` would add no information.

**Consequences:** UPSERT requires deleting both potential prior links (by `trip_id` *and* by `paperless_document_id`) before inserting — encapsulated in [db::upsert_paperless_link](./src-tauri/core/src/db.rs). Tests in [db_tests.rs](./src-tauri/core/src/db_tests.rs) cover the create-then-replace and the unique-doc-invariant cases.

**Related:** [Task 60](./_tasks/60-paperless-integration/), [paperless_trip_links migration](./src-tauri/core/migrations/2026-05-03-100000_add_paperless_trip_links/up.sql).

---

### BIZ-015: Paperless DRF Auth Header is `Token`, Not `Bearer`

**Context:** The Home Assistant integration uses `Authorization: Bearer <token>` because HA's REST API expects OAuth2-style bearer tokens. Paperless-ngx uses Django REST Framework token authentication, which expects `Authorization: Token <token>`. A future maintainer copy-pasting the HA wrapper would silently break Paperless auth (responses become 401).

**Decision:** Hardcode `Token` in [test_paperless_connection_internal](./src-tauri/core/src/commands_internal/integrations.rs) and [PaperlessClient::auth](./src-tauri/core/src/paperless.rs); cover with an explicit regression test ([test_paperless_connection_uses_token_auth_header_not_bearer](./src-tauri/core/src/commands_internal/integrations_tests.rs)) and a complementary negative test ([test_paperless_connection_rejects_bearer_header](./src-tauri/core/src/commands_internal/integrations_tests.rs)).

**Consequences:** Every new Paperless HTTP call must use the `Token` prefix. Future Paperless-related issues should grep for `Authorization` first.

**Related:** [Task 60](./_tasks/60-paperless-integration/), [DRF token authentication docs](https://www.django-rest-framework.org/api-guide/authentication/#tokenauthentication).

---

### BIZ-016: Paperless v1 is Single-Vehicle Scoped (`vehicle_id` Intentionally Unused)

**Context:** [get_paperless_invoices_internal(app_dir, db, vehicle_id, year)](./src-tauri/core/src/commands_internal/paperless_cmd.rs) takes a `vehicle_id` parameter but does not filter Paperless results by it. Paperless documents have no native vehicle dimension; the user's tagging scheme uses only `fuel` / `car` for the kniha-jazd integration. Today the user has a single primary vehicle, so multi-vehicle visibility is invisible.

**Decision:** Keep `vehicle_id` on the signature for forward compatibility but intentionally ignore it in v1. Document the deferral via `let _ = vehicle_id;` and a doc-comment in the function so it doesn't read as a bug.

**Alternatives considered:**
- *Drop the parameter from v1.* Rejected — Tasks 13/14 (frontend) already use a vehicle-scoped pattern; changing the IPC contract later is more churn than carrying a no-op param.
- *Implement vehicle scoping via a `vehicle:{name}` Paperless tag now.* Rejected — adds a tagging contract the user hasn't asked for, and the current single-vehicle user has no reason to bear that complexity yet.

**Trade-offs accepted:**
- Multi-vehicle users would see the same invoice list on every vehicle's [doklady](./src/routes/doklady/+page.svelte) page. Acceptable: the current user is single-vehicle; multi-vehicle support is a future iteration gated on explicit user demand.

**Related:** [Task 60](./_tasks/60-paperless-integration/), [paperless_cmd.rs:get_paperless_invoices_internal](./src-tauri/core/src/commands_internal/paperless_cmd.rs).

---

## 2026-04-27: Default-OFF for Route-Based Time Inference

### BIZ-014: Opt-In Auto-Fill of Trip Start/End Times

**Context:** Version 0.33.0 introduced silent auto-fill of new-row start/end datetimes from the most recent matching route (with ±15 min / ±15% jitter; see [calculations/time_inference.rs](./src-tauri/core/src/calculations/time_inference.rs)). The feature is technically correct but UX-hostile: the user types `startDatetime` and `endDatetime`, then picks origin and destination, and their typed values are silently overwritten. There was no indication that this was intentional and no escape hatch — even users who knew about the feature could not opt out short of code changes.

**Decision:** Make `infer_trip_times: Option<bool>` an opt-in setting on [LocalSettings](./src-tauri/core/src/settings.rs) that defaults to OFF (`None` and `Some(false)` both mean disabled). When enabled, surface every inference with a 6-second toast that includes a `Vrátiť` ("Undo") button restoring the pre-inference values for that single row and clearing the row's `inferredKey` so the user can deliberately re-trigger inference if they change their mind.

**Alternatives considered:**
- *Default ON with a discovery toast.* Preserves prior behavior for existing users while adding an in-app way to learn about the feature. Rejected because the very first inference still surprises the user — the no-surprise principle wins over discoverability for an action that overwrites typed input.
- *Default ON without any toast.* The 0.33.0 status quo. Rejected as user-hostile.
- *Remove the feature entirely.* Rejected — users who legitimately repeat the same routes find auto-fill valuable; an opt-in toggle keeps the value while removing the surprise.

**Trade-offs accepted:**
- Existing users who relied on the auto-fill lose it silently after upgrade. Mitigation: prominent [CHANGELOG](./CHANGELOG.md) entry and the in-app discovery path via the toast (visible the first time they enable the toggle).

**Implementation note:** The gate lives at the public command boundary (`get_inferred_trip_time_for_route_internal` in [commands_internal/trips.rs](./src-tauri/core/src/commands_internal/trips.rs)), not inside the pure helpers `compute_inferred_times` / `inferred_trip_time_for_route`. ADR-008 (frontend calculation duplication) and ADR-014 (jitter stays in Rust) are preserved: the calculation core stays a pure function (testable with deterministic jitter); the user setting is read at the orchestration layer.

**Related:** [Task 59](./_tasks/59-time-inference-toggle/), original feature in [v0.33.0 changelog entry](./CHANGELOG.md).

---

## 2026-04-26: Cargo Workspace Split for Tauri/Web Boundary

### ADR-018: Workspace Members Over Feature Flags

**Context:** The headless [`web` binary](./src-tauri/web/src/main.rs) lived in the same crate as the Tauri desktop app, so Cargo linked the entire transitive Tauri/GTK/WebKit dependency graph into the binary even though it never called any Tauri API. The Docker runtime image therefore had to ship ~150 MB of GUI runtime libraries that were never used. Two solutions were on the table: (a) feature-gate `tauri` behind a `desktop` Cargo feature (`#[cfg(feature = "desktop")]` on every wrapper), or (b) split [`src-tauri/`](./src-tauri/) into a workspace with separate crates ([`core/`](./src-tauri/core/), [`desktop/`](./src-tauri/desktop/), [`web/`](./src-tauri/web/)).

**Decision:** Workspace split (option b). [`kniha-jazd-core`](./src-tauri/core/Cargo.toml) is a pure library with no Tauri deps; [`kniha-jazd-desktop`](./src-tauri/desktop/Cargo.toml) holds the Tauri shell + thin `#[tauri::command]` wrappers; [`kniha-jazd-web`](./src-tauri/web/Cargo.toml) depends only on core. Boundary enforced by Cargo's per-crate dep graph, not by `#[cfg]` discipline.

**Reasoning:**
- The `wrapper → _internal` pattern from [Task 55 Server Mode](./_tasks/_done/55-server-mode/) was already screaming for a crate boundary — every `_internal` function was framework-free, every wrapper was Tauri-only.
- Workspace split is **self-enforcing**: a future contributor cannot accidentally couple core code to Tauri because the dep does not exist in [`core/Cargo.toml`](./src-tauri/core/Cargo.toml). With feature flags, that discipline lives in `#[cfg(feature = "desktop")]` annotations on ~74 wrapper functions — easy to forget, easy to break.
- Calendar cost was roughly equal (~3 days for either option).
- Side benefit: two binaries that need separate version metadata, separate publishing cadence, and separate CI build steps line up naturally with two crate manifests.

**Trade-offs accepted:**
- Three Cargo manifests instead of one — slightly more boilerplate when adding new deps (decide which crate gets it).
- Desktop wrappers became thin delegators — extra layer of indirection for any `#[tauri::command]`.
- Migration was mechanical but touched ~30 files in 27 commits.

**Result:** Web binary's dep graph (`cargo tree -p kniha-jazd-web`) contains zero Tauri packages. [Dockerfile.web](./Dockerfile.web) drops GTK/WebKit runtime libs (~150 MB savings, image goes from ~300 MB to ~80 MB target). All 280 backend tests preserved across the move.

**Related:** [Task 58](./_tasks/_done/58-tauri-workspace-split/) (implementation; tech debt #06, its origin, was deleted as moot after Task 73).

---

## 2026-04-23: Server Mode Architecture

### ADR-017: LAN-Only CORS Without Authentication

**Context:** The embedded HTTP server exposes the full app API on the local network. Should it require authentication (password, token, etc.)?

**Decision:** No authentication. CORS allowlist restricts origins to RFC 1918 private IP ranges (`10.x.x.x`, `172.16-31.x.x`, `192.168.x.x`) and `localhost`. Any request from a non-LAN origin is blocked by the browser's CORS preflight.

**Reasoning:**
- Target environment is a home or small office LAN — all devices on the network are trusted
- Adding authentication would require password management UI, token storage, and login flow — significant complexity for minimal benefit
- CORS enforcement happens in the browser, which is the only client (no curl/API use case)
- If the user's LAN is compromised, authentication wouldn't help much anyway (attacker could sniff traffic on unencrypted HTTP)
- Same trust model as other LAN devices (printers, NAS, smart home)

**Trade-offs:**
- Anyone on the same LAN can access the app without a password
- No protection against malicious devices on the network (accepted risk for simplicity)

---

### ADR-016: _internal Extraction Pattern for Command Reuse

**Context:** Tauri commands take `tauri::State<Database>` wrappers injected by the framework. The Axum RPC dispatcher has `Arc<Database>` directly. How should both call paths share the same business logic?

**Decision:** Extract pure `_internal` functions from each Tauri command. These take `&Database` and/or `&AppState` as plain references. The Tauri `#[command]` wrapper extracts from `State<>`, the RPC dispatcher passes `&state.db` directly. Both call the same `_internal` function.

**Pattern:**
```
Tauri command (thin wrapper) ──→ _internal(db, args) ←── RPC dispatcher
```

**Reasoning:**
- Zero behavior change — existing tests verify the `_internal` functions work correctly
- No new traits or abstractions needed — just function extraction
- Tauri wrappers become trivially thin (extract state, call internal, return)
- Clean separation: framework concerns (State extraction) vs business logic (pure functions)
- 68 out of 72 commands extracted; 4 remain Tauri-only (file dialogs, DB replacement)

**Rejected alternatives:**
- *Trait-based abstraction* — over-engineered for what is a simple call delegation
- *Separate REST routes* — would require maintaining a parallel API surface (see ADR-015)

---

### ADR-015: RPC Over REST for Server Mode API

**Context:** The embedded HTTP server needs to expose the same 68 commands that Tauri IPC provides. Should we create individual REST endpoints (`GET /api/vehicles`, `POST /api/trips`, etc.) or use a single RPC endpoint?

**Decision:** Single `POST /api/rpc` endpoint accepting `{ "command": "get_vehicles", "args": { ... } }` JSON. The dispatcher maps command names to `_internal` functions.

**Reasoning:**
- Mirrors the Tauri IPC model exactly — `invoke("command", args)` maps 1:1 to `POST /api/rpc` with `{ command, args }`
- No need to design, document, or version 68 separate REST routes
- Frontend adapter is trivial: swap `invoke()` for `fetch('/api/rpc')` based on runtime detection
- Adding new commands requires zero HTTP routing changes — just register in the dispatcher
- Not a public API — only consumed by the same frontend code, so REST conventions (proper HTTP methods, status codes per resource) add no value

**Trade-offs:**
- Not RESTful — all operations are POST, no resource-based URLs
- No HTTP caching (all POST) — acceptable for a LAN app with local-speed responses
- Error responses are always 400 with a string message — no structured error codes

---

## 2026-04-15: Time Inference for New Trip Rows

### ADR-014: Jitter Stays in Rust; Testability via `Jitter` Trait

**Context:** Task 56 introduces auto-fill of start/end datetimes on new trip rows from the most recent matching `(vehicle_id, origin, destination)` trip. To prevent machine-identical timestamps across days, the inferred start is jittered by ±15 minutes and duration by ±15 %. The question was where the jitter should live: Rust backend (consistent with ADR-008) or Svelte frontend (where non-determinism is "easier to test" by injecting a mock random fn).

**Decision:** All inference logic — DB lookup, base-time extraction, **and** the random jitter — lives in the Rust backend. The Tauri command `get_inferred_trip_time_for_route` returns the *final* ISO start/end strings; the frontend writes them directly without any computation.

**Testability pattern:** A `Jitter` trait abstracts the source of randomness:

```rust
pub trait Jitter {
    fn minutes(&mut self) -> i64;        // [-15, 15]
    fn duration_factor(&mut self) -> f64; // [0.85, 1.15]
}
pub struct ThreadRngJitter;     // production: rand::thread_rng
struct StubJitter { /* test */ } // tests: deterministic returns
```

Unit tests (4 in `time_inference.rs`, 4 in `commands_tests.rs`) supply a `StubJitter` so assertions are exact. Production code constructs `ThreadRngJitter` inside the thin `#[tauri::command]` wrapper and calls the same pure helper.

**Reasoning:**
- ADR-008 protects against having calculation logic in two places. Jitter that produces values written into trip records *is* business logic — same category as consumption rates, not the same category as `toFixed()` formatting.
- The trait split keeps tests pure (no `rand::thread_rng()` calls in test code) without requiring randomness to cross the Tauri boundary.
- Future requirement changes (e.g., "use ±10 min instead of ±15") become a one-line change in one place.

**Rejected alternatives:**
- *Frontend jitter (initially proposed)* — would have meant a value-producing computation in Svelte, breaking ADR-008. Rejected during design review.
- *Eager seeding inside `compute_inferred_times`* — would have hard-coded `rand::thread_rng()` and made tests non-deterministic.

---

## 2026-02-12: HA Sensor Display Conversion

### ADR-013: HA Sensor Percentage-to-Liters Conversion Lives in Frontend

**Context:** The new HA real fuel level feature fetches a percentage (0-100%) from a Home Assistant sensor and needs to convert it to liters (`value × tankSize / 100`) for display on the zostatok line. ADR-008 requires all business logic calculations in the Rust backend only.

**Decision:** This conversion stays in the Svelte frontend as display formatting.

**Reasoning:**
- ADR-008 protects against **duplicating calculation logic** (consumption rates, margins, zostatok from trip data). This conversion transforms an external HA sensor reading for display only.
- The backend never uses this value for any calculation — it calculates zostatok independently from trip/fillup data.
- Same category as `toFixed()` or `toLocaleString()` — formatting an external value for display.
- No duplication risk: the HA fuel level and the computed zostatok are independent data sources shown side by side.

---

## 2026-01-29: No Backward Compatibility for Older App Versions

### ADR-012: Forward-Only Database Migration Strategy

**Context:** When adding new database columns or changing schemas, we previously considered maintaining backward compatibility so older app versions could still read databases modified by newer versions.

**Decision:** We are **NOT** enforcing backward compatibility for older app versions reading newer databases.

**What this means:**
- Older app versions may fail to read databases migrated by newer versions
- We don't need to keep legacy columns populated (e.g., `end_time` alongside `end_datetime`)
- Migration strategy is forward-only: users must upgrade the app to use migrated databases
- Code should not include "backward compat" workarounds for legacy fields

**What we DO maintain:**
- Data integrity during migrations (no data loss)
- Clean upgrade path (migrations run automatically on app start)
- Backup creation before migrations (existing behavior)

**Reasoning:**
- Simplifies code by removing legacy field sync logic
- Single-user desktop app - no need for multi-version DB access
- Auto-update ensures users get latest version quickly
- Reduces maintenance burden of dual-column strategies

**Impact on CLAUDE.md:** The database migration guidelines about "older app versions must be able to READ data" should be removed or updated to reflect this decision.

---

## 2026-01-29: Commands Module Split

### ADR-011: Split commands.rs into Feature Modules

**Context:** `commands.rs` has grown to 3,908 lines with 68 Tauri commands. While internally organized with section comments, the file size makes navigation and maintenance difficult.

**Decision:** Split into 9 feature-based modules under `src-tauri/src/commands/`:

| Module | Lines | Commands | Purpose |
|--------|-------|----------|---------|
| `common.rs` | ~180 | 0 | Shared helpers, macros (`check_read_only!`), types |
| `vehicles.rs` | ~130 | 5 | Vehicle CRUD |
| `trips.rs` | ~220 | 8 | Trip CRUD, routes, year-start helpers |
| `statistics.rs` | ~1,170 | 3 | Grid data, calculations, magic fill |
| `backup.rs` | ~400 | 11 | Backup/restore operations |
| `export.rs` | ~280 | 2 | HTML export |
| `receipts.rs` | ~710 | 8 | Receipt scanning, assignment |
| `settings.rs` | ~310 | 15 | Theme, columns, DB location |
| `integrations.rs` | ~180 | 8 | Home Assistant, Gemini API |

**Key decisions:**
- `statistics.rs` exports 3 public helpers for use by `export.rs`: `calculate_period_rates()`, `calculate_fuel_remaining()`, `calculate_fuel_consumed()`
- Year-start helpers (`get_year_start_*`) live in `trips.rs` but are `pub(crate)` for statistics/export
- Tests remain in `commands_tests.rs` initially (can split later)
- `lib.rs` invoke_handler imports from submodules

**Phased approach:**
1. Extract low-risk: `common`, `vehicles`, `backup`
2. Extract complex: `statistics`, `export`, `trips`
3. Extract integrations: `receipts`, `settings`, `integrations`

**Reasoning:**
- Reduces cognitive load when editing a specific feature
- Clearer module boundaries and dependencies
- Enables parallel development on different features
- No functional changes - pure refactoring

---

## 2026-01-12: Additional Costs Recognition

### BIZ-013: Other Cost Invoice Recognition and Assignment

**Context:** Users want to scan and assign non-fuel receipts (car wash, parking, service, etc.) to trips, similar to existing fuel receipt workflow.

**Options considered:**
1. New `ReceiptType` enum with categories (Fuel, CarWash, Parking, Toll, Service, Other)
2. Separate `CostInvoice` table parallel to `Receipt`
3. Binary classification using existing `liters` field (null = other cost)

**Decision:** Use multi-stage matching for classification.

- **Fuel receipt**: `liters != null` AND trip exists where `date + liters + price` match
- **Other cost receipt**: `liters == null` OR no matching trip found

**Why multi-stage:** A receipt for windshield washer fluid (2L / 5€) has liters but isn't fuel. Since no trip has "2L fuel for 5€", it won't match and becomes "other cost" automatically.

**Additional decisions:**
- **Single cost per trip:** One "other cost" invoice per trip. Assignment blocked if `other_costs_eur` already populated.
- **No type categories:** User writes description manually in `other_costs_note` field.
- **Same folder:** All receipts (fuel + other) in same folder, AI auto-classifies.
- **Minimal schema change:** Only 2 new columns: `vendor_name`, `cost_description`.

**Reasoning:**
- Simplest implementation (~6h vs ~13h for enum approach)
- No new enums or types to maintain
- Existing `liters` field already indicates receipt type
- Backward compatible - existing fuel receipts unchanged
- User already has freedom to write any description in note field

**Trade-offs:**
- Cannot filter by specific cost type (parking vs car wash) - only fuel vs other
- User accepted this limitation in favor of simplicity

---

## 2026-01-05: Fuel Carryover

### BIZ-012: Year-End Fuel Carryover Between Years

**Context:** ADR-009 originally specified "zostatok starts fresh (full tank assumption)" for each new year. However, this didn't reflect reality - fuel doesn't magically reset on January 1st.

**Previous behavior:** Each year started with full tank assumption, ignoring actual fuel state from December 31st.

**Decision:** Fuel (zostatok) now carries over from the previous year's ending state.

**Implementation:**
- `get_year_start_zostatok()` calculates carryover from previous year's last trip
- If no previous year data exists, falls back to full tank assumption
- This also prepares for EV support where battery SoC carries over between years

**Reasoning:**
- Matches real-world behavior (fuel doesn't reset on Jan 1)
- Provides accurate consumption tracking across year boundaries
- Enables proper EV battery state tracking (future feature)

**Note:** This supersedes the "zostatok starts fresh" part of ADR-009. The ODO carryover behavior from ADR-009 remains unchanged.

---

## 2025-12-30: Receipt Organization

### ADR-010: Receipt Year Filtering

**Superseded (2026-09-11) by [ADR-050](#adr-050-paperless-ngx-is-the-only-invoice-source):** local receipts are deleted, so the year filter described below no longer has a table to filter. Paperless documents are filtered by year on the Paperless side.

**Context:** Users may organize receipts in different folder structures - either flat (all files in one folder) or year-based (files in YYYY subfolders like `2024/`, `2025/`). The app needs to handle both cases and filter receipts by year while maintaining clear behavior.

**Decision:**
- **Flat mode:** Files directly in receipts folder → shown in all years (no year filtering)
- **Year-based mode:** Files in YYYY subfolders (e.g., `2024/`) → filtered by selected year
- **Invalid structure:** Mixed content (files + folders) or non-year folders → warning shown, files not loaded
- **Year determination priority:**
  1. Primary: Use `receipt_date.year()` from OCR recognition
  2. Fallback: Use `source_year` from folder name (for unprocessed receipts)
- **Mismatch warning:** When folder year differs from OCR-detected receipt date year, show indicator to user

**Reasoning:**
- Users have different organizational preferences; supporting both flat and year-based is flexible
- OCR date is more accurate than folder placement (user may misfile receipts)
- Folder year serves as fallback for new/unprocessed receipts before OCR runs
- Warning on mismatch helps users identify misfiled receipts without blocking workflow

---

## 2025-12-25: Year Picker

### ADR-009: Year-Scoped Vehicle Logbook

**Context:** Each year is a standalone "kniha jázd" for legal purposes.

**Decision:**
- Year picker in header next to vehicle dropdown
- Stats and trips scoped to selected year
- App starts on current calendar year
- Export only shows years with actual data
- ODO carries over from previous year, zostatok starts fresh (full tank assumption)

**Reasoning:** Slovak legal requirements treat each year as independent logbook. Fresh zostatok per year simplifies accounting.

---

## 2025-12-25: Architecture Refactor

### ADR-008: Remove Frontend Calculation Duplication

**Context:** Frontend (`src/lib/calculations.ts`) duplicated Rust backend calculations (`src-tauri/src/calculations.rs`) "for instant UI responsiveness."

**Problem:**
- ~500 lines of duplicate code
- 21 frontend tests duplicating 41 backend tests
- Risk of logic divergence between frontend and backend
- Double maintenance burden

**Options considered:**
1. Keep duplication - test both implementations
2. Move all to Rust - frontend calls Tauri commands
3. Move all to frontend - backend becomes thin data layer

**Decision:** Move all calculations to Rust backend only.

**Reasoning:**
- Tauri IPC is local and fast (microseconds, not network)
- No other clients will ever exist - single desktop app
- Rust backend already has 41 well-tested calculation functions
- Single source of truth eliminates divergence risk
- Frontend becomes simpler display-only logic

**Implementation:** Add `get_trip_grid_data` Tauri command returning pre-calculated values.

---

## 2025-12-23: UI/UX Decisions

### ADR-007: Database Backup/Restore

**Context:** User needs ability to backup and restore database for data safety.

**Decision:**
- Backups stored in `{app_data_dir}/backups/`
- Manual trigger only (no auto-backup)
- Filename: `kniha-jazd-backup-YYYY-MM-DD-HHmmss.db`
- Restore: Full DB replacement with confirmation showing date, counts, warning
- Keep all backups (no auto-deletion)

**Reasoning:** Simple, transparent backup system. User controls when to backup/restore.

---

### ADR-006: Navigation Header

**Context:** Settings button was buried at bottom of page, requiring scroll.

**Decision:** Top header bar with "Kniha jázd | Nastavenia" navigation links.

**Reasoning:** Always visible, no scrolling needed, clear app structure.

---

### ADR-005: Totals Section Redesign

**Context:** Original single-row totals were cramped and unclear.

**Decision:**
- Two-row layout for totals
- Rename "Km" to "Celkovo najazdené" for clarity
- Show fuel totals and cost summary on separate row

**Reasoning:** Better readability, clearer labels for legal documentation.

---

## 2025-12-23: Calculation Logic Fixes

### BIZ-011: Legal Limit Based on Average Consumption

**Context:** Should the 20% over-limit warning use the last fill-up rate or overall average?

**Decision:** Use **average consumption** (total_fuel / total_km × 100) for legal compliance check.

**Reasoning:** Legal compliance is about the overall picture, not a single fill-up. If average is 6.00 and limit is 6.12 (5.1 × 1.2), we're compliant even if one fill-up was higher.

---

### BIZ-010: Retroactive Consumption Rate Application

**Context:** When a fill-up occurs, which trips should use that rate?

**Decision:** Apply the rate **retroactively** to ALL trips since the previous fill-up.

**Example:** If trips A, B, C happen, then fill-up on C gives rate 6.0 → A, B, and C all show 6.0 l/100km.

**Reasoning:** Matches Excel behavior. The rate represents the consumption for that entire period.

---

### BIZ-009: Same-Day Trip Ordering

**Context:** Multiple trips on the same date need deterministic ordering for correct calculations.

**Decision:** Sort by date, then by **odometer** as tiebreaker.

**Reasoning:** Odometer is sequential and represents actual trip order. Using created_at would fail for imported data.

---

### BIZ-008: ODO Auto-Calculation

**Context:** Manual ODO entry is error-prone and redundant since ODO = previous ODO + km driven.

**Decision:** Auto-calculate ODO when km is entered: `ODO = previousODO + km`. User can still manually override.

**Reasoning:** Reduces data entry errors, matches Excel workflow where this was a formula.

---

## 2024-12-23: Business Logic Decisions

### BIZ-007: Fill-up Detection

**Context:** How to distinguish regular trips from fill-ups?

**Decision:** Auto-detect. If liters field is filled → it's a fill-up. No separate entry types.

**Reasoning:** Simpler UX, matches Excel behavior.

---

### BIZ-006: UI Display Order vs Export Order

**Context:** How to show trips in UI vs PDF export?

**Decision:**
- UI: Newest trips on top (reverse chronological) - easier access
- Export: Oldest first (chronological) - matches Excel/legal format

---

### BIZ-005: Route Distance Memory

**Context:** User often drives same routes.

**Decision:** Store origin→destination pairs with their distances. When user selects a known route, auto-fill the km field.

**Reasoning:** Reduces data entry, fewer errors.

---

### BIZ-004: Compensation Trip Suggestions

**Context:** How to help user plan trips to stay within legal margin?

**Decision:**
1. Calculate km needed to bring margin under limit
2. First, try to find existing route from current location matching needed km (±10%)
3. Fallback: Suggest buffer trip with configurable purpose (e.g., "služobná cesta")
4. Target margin: 16-19% (provides safety buffer below 20% limit)

**Reasoning:** Maintaining a buffer below the 20% limit helps ensure compliance even with measurement variations.

---

### BIZ-003: Legal Margin Limit

**Context:** What's the allowed over-consumption?

**Decision:** Max 20% over the vehicle's TP (technical passport) consumption rate.

**Example:** TP = 5.1 l/100km → Max allowed = 6.12 l/100km

---

### BIZ-002: Pouzita Spotreba (Used Consumption Rate)

**Context:** What rate is used to calculate fuel consumption between fill-ups?

**Decision:**
- Initial value: TP rate from vehicle (e.g., 5.1 l/100km)
- After first fill-up: Use the calculated l/100km from that fill-up
- Rate carries forward until next fill-up recalculates it

**Validation:** Matches Excel pattern - each fill-up sets the rate for subsequent trips.

---

### BIZ-001: Consumption Rate Calculation

**Context:** How is l/100km calculated?

**Decision:** On each fill-up: `l/100km = liters_filled / km_since_last_fillup × 100`

**Validation:** Verified against Excel data - formula matches exactly.

---

## 2024-12-23: Architecture Decisions

### ADR-004: Code in English, UI in Slovak

**Context:** User is Slovak, app is for Slovak legal requirements.

**Decision:**
- All code, variables, comments: English
- UI text: Slovak with i18n support for future translation

**Reasoning:**
- English code is industry standard, easier to maintain
- Slovak UI serves the primary user
- i18n-ready for potential future users

---

### ADR-003: Test-Driven Development

**Context:** Need reliable calculations for legal compliance (20% margin rule).

**Decision:** TDD with focus on business logic tests only

**Reasoning:**
- Calculation errors = legal compliance issues
- Tests must be meaningful, not filler
- Focus: consumption calculations, margin checks, compensation suggestions
- Skip: trivial CRUD, UI rendering, getters/setters

---

### ADR-002: SQLite for Local Storage

**Context:** Need to store trips, vehicles, and calculated data.

**Decision:** SQLite (single local file)

**Reasoning:**
- Simple, portable, robust
- Single file easy to backup/move
- Can still export to Excel/CSV for accountants
- No server needed for personal logbook

---

### ADR-001: Desktop App with Tauri + SvelteKit

**Context:** Need to build a vehicle logbook app to replace Excel spreadsheet.

**Options considered:**
1. Electron + React/Vue - Cross-platform, larger bundle (~150MB+)
2. Tauri + SvelteKit - Cross-platform, Rust backend, small bundle (~10-20MB)
3. Python + PyQt - Good for data apps, simpler
4. C# WPF - Windows-only, excellent Excel interop
5. .NET MAUI + Blazor - Cross-platform, C# everywhere

**Decision:** Tauri + SvelteKit

**Reasoning:**
- User said "don't limit ourselves" - open to learning Rust
- Best end-user experience (small, fast, native)
- Svelte is the simplest modern frontend framework
- No need for Excel interop - reimplementing functionality, not integrating
