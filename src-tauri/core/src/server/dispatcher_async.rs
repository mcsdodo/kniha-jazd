//! Async RPC dispatcher — handles commands that require `.await`.

use serde_json::Value;

use super::ServerState;

/// Deserialize JSON args into a typed struct, returning a human-readable error.
fn parse_args<T: serde::de::DeserializeOwned>(args: Value) -> Result<T, String> {
    serde_json::from_value(args).map_err(|e| format!("Invalid args: {e}"))
}

/// Older callers omit `sortDirection`; keep their behaviour (oldest first).
fn default_sort_direction() -> String {
    "asc".to_string()
}

/// Try to dispatch an async command.
///
/// Returns `None` if the command is not handled here (caller should fall
/// through to the sync dispatcher).  Returns `Some(Ok(Value))` or
/// `Some(Err(message))` for known async commands.
pub async fn dispatch_async(
    command: &str,
    args: Value,
    state: &ServerState,
) -> Option<Result<Value, String>> {
    match command {
        // ====================================================================
        // Statistics — async because of the fire-and-forget HA push
        // ====================================================================
        //
        // Handled here rather than in dispatch_sync because the push needs an
        // async runtime. The push once lived outside the dispatcher entirely,
        // which is exactly how it silently stopped working when the server
        // became the canonical deployment (ADR-024).
        "get_trip_grid_data" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                vehicle_id: String,
                year: i32,
            }
            let a: Args = match parse_args(args) {
                Ok(a) => a,
                Err(e) => return Some(Err(e)),
            };
            let grid_data =
                match crate::commands_internal::build_trip_grid_data(&state.db, &a.vehicle_id, a.year)
                {
                    Ok(g) => g,
                    Err(e) => return Some(Err(e)),
                };

            if let Ok(Some(vehicle)) = state.db.get_vehicle(&a.vehicle_id) {
                if let Some((entity_id, value)) =
                    crate::commands_internal::integrations::ha_fillup_push_payload(
                        &vehicle, &grid_data,
                    )
                {
                    let app_dir = state.app_dir.clone();
                    tokio::spawn(crate::commands_internal::integrations::push_ha_input_text(
                        app_dir, entity_id, value,
                    ));
                }
            }

            Some(Ok(serde_json::to_value(grid_data).unwrap()))
        }

        // ====================================================================
        // Integrations — async (6)
        // ====================================================================
        "test_ha_connection" => {
            let result =
                crate::commands_internal::integrations::test_ha_connection_internal(&state.app_dir).await;
            Some(result.map(|v| serde_json::to_value(v).unwrap()))
        }
        "fetch_ha_odo" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                sensor_id: String,
            }
            let a: Args = match parse_args(args) {
                Ok(a) => a,
                Err(e) => return Some(Err(e)),
            };
            let result =
                crate::commands_internal::integrations::fetch_ha_odo_internal(&state.app_dir, a.sensor_id).await;
            Some(result.map(|v| serde_json::to_value(v).unwrap()))
        }
        "test_paperless_connection" => {
            let result =
                crate::commands_internal::integrations::test_paperless_connection_internal(&state.app_dir).await;
            Some(result.map(|v| serde_json::to_value(v).unwrap()))
        }
        "get_paperless_invoices" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args { vehicle_id: String, year: i32 }
            let a: Args = match parse_args(args) {
                Ok(a) => a,
                Err(e) => return Some(Err(e)),
            };
            let result = crate::commands_internal::paperless_cmd::get_paperless_invoices_internal(
                &state.app_dir, &state.db, &a.vehicle_id, a.year,
            ).await;
            Some(result.map(|v| serde_json::to_value(v).unwrap()).map_err(|e| e.to_string()))
        }
        "list_paperless_custom_fields" => {
            let result = crate::commands_internal::paperless_cmd::list_paperless_custom_fields_internal(
                &state.app_dir,
            ).await;
            Some(result.map(|v| serde_json::to_value(v).unwrap()).map_err(|e| e.to_string()))
        }
        "count_unlinked_paperless_fuel_invoices" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args { vehicle_id: String, year: i32 }
            let a: Args = match parse_args(args) {
                Ok(a) => a,
                Err(e) => return Some(Err(e)),
            };
            let result = crate::commands_internal::paperless_cmd::count_unlinked_paperless_fuel_invoices_internal(
                &state.app_dir, &state.db, &a.vehicle_id, a.year,
            ).await;
            Some(result.map(|v| serde_json::to_value(v).unwrap()).map_err(|e| e.to_string()))
        }

        // ====================================================================
        // Invoices -- async (2, Paperless fetch required)
        // ====================================================================
        "get_trips_for_paperless_assignment" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                doc_id: i64,
                vehicle_id: String,
                year: i32,
            }
            let a: Args = match parse_args(args) {
                Ok(a) => a,
                Err(e) => return Some(Err(e)),
            };
            let doc = match crate::commands_internal::paperless_cmd::fetch_paperless_doc_by_id(
                &state.app_dir, a.doc_id,
            ).await {
                Ok(doc) => doc,
                Err(e) => return Some(Err(e.to_string())),
            };
            let v = match crate::commands_internal::invoices::get_trips_for_paperless_assignment_internal(
                &state.db, &doc, &a.vehicle_id, a.year,
            ) {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            Some(Ok(serde_json::to_value(v).unwrap()))
        }
        "assign_paperless_invoice" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                doc_id: i64,
                trip_id: String,
                vehicle_id: String,
                assignment_type: crate::models::AssignmentType,
                mismatch_override: bool,
            }
            let a: Args = match parse_args(args) {
                Ok(a) => a,
                Err(e) => return Some(Err(e)),
            };
            let doc = match crate::commands_internal::paperless_cmd::fetch_paperless_doc_by_id(
                &state.app_dir, a.doc_id,
            ).await {
                Ok(doc) => doc,
                Err(e) => return Some(Err(e.to_string())),
            };
            let result = crate::commands_internal::invoices::assign_paperless_invoice_internal(
                &state.db,
                &state.app_state,
                &doc,
                &a.trip_id,
                &a.vehicle_id,
                a.assignment_type,
                a.mismatch_override,
            );
            Some(result.map(|_| serde_json::to_value(()).unwrap()))
        }

        // ====================================================================
        // Export — async (1)
        // ====================================================================
        "export_html" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                vehicle_id: String,
                year: i32,
                labels: crate::export::ExportLabels,
                #[serde(default)]
                hidden_columns: Vec<String>,
                #[serde(default = "default_sort_direction")]
                sort_direction: String,
            }
            let a: Args = match parse_args(args) {
                Ok(a) => a,
                Err(e) => return Some(Err(e)),
            };
            let result = crate::commands_internal::export_html_internal(
                &state.db,
                &state.app_dir,
                a.vehicle_id,
                a.year,
                a.labels,
                a.hidden_columns,
                a.sort_direction,
            )
            .await;
            Some(result.map(|v| serde_json::to_value(v).unwrap()))
        }

        "export_xlsx" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                vehicle_id: String,
                year: i32,
                labels: crate::export::ExportLabels,
                #[serde(default)]
                hidden_columns: Vec<String>,
                #[serde(default = "default_sort_direction")]
                sort_direction: String,
            }
            let a: Args = match parse_args(args) {
                Ok(a) => a,
                Err(e) => return Some(Err(e)),
            };
            let result = crate::commands_internal::export_xlsx_internal(
                &state.db,
                &state.app_dir,
                a.vehicle_id,
                a.year,
                a.labels,
                a.hidden_columns,
                a.sort_direction,
            )
            .await;
            Some(result.map(|v| serde_json::to_value(v).unwrap()))
        }

        // ====================================================================
        // Route maps -- async (2, OSRM geometry fetch)
        // ====================================================================
        //
        // The other four route map commands are sync and live in dispatcher.rs.
        "generate_route" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                target_km: f64,
                // Task 91: the loop starts at this trip's place.
                trip_id: String,
                // A fixed stop count from the page; absent = 1 to 5, the
                // algorithm picks.
                #[serde(default)]
                stops: Option<usize>,
                // Task 85. Defaulted so a caller that predates it still routes.
                #[serde(default)]
                avoid: Vec<String>,
                // Task 86. Absent means the server default (Sygic with a key).
                #[serde(default)]
                provider: Option<crate::route_map::RouteProviderKind>,
            }
            let a: Args = match parse_args(args) {
                Ok(a) => a,
                Err(e) => return Some(Err(e)),
            };
            // A DB read, done before any await.
            let anchor = match crate::commands_internal::loop_anchor_internal(&state.db, &a.trip_id) {
                Ok(Some(anchor)) => anchor,
                Ok(None) => {
                    return Some(Err(
                        "The loop place has no position. Place it on the map first.".into(),
                    ))
                }
                Err(e) => return Some(Err(e)),
            };
            let requested = a.provider;
            let provider = match crate::route_map::avoid::normalise_avoid(a.avoid)
                .and_then(|avoid| crate::route_map::route_provider(requested, avoid))
            {
                Ok(p) => p,
                Err(e) => return Some(Err(e)),
            };
            let result = crate::commands_internal::generate_route_internal(
                provider.as_ref(),
                &anchor,
                a.target_km,
                a.stops,
            )
            .await;
            Some(result.map(|v| serde_json::to_value(v).unwrap()))
        }
        "route_direct" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                waypoints: Vec<crate::models::Waypoint>,
                target_km: f64,
                #[serde(default)]
                insert: Option<crate::commands_internal::InsertPoint>,
                // Defaulted so a caller that predates this field (Task 19) still
                // gets today's one-way behaviour instead of a parse error.
                #[serde(default)]
                round_trip: bool,
                // Task 85. Defaulted so a caller that predates it still routes.
                #[serde(default)]
                avoid: Vec<String>,
                // Task 86. Absent means the server default (Sygic with a key).
                #[serde(default)]
                provider: Option<crate::route_map::RouteProviderKind>,
            }
            let a: Args = match parse_args(args) {
                Ok(a) => a,
                Err(e) => return Some(Err(e)),
            };
            let requested = a.provider;
            let provider = match crate::route_map::avoid::normalise_avoid(a.avoid)
                .and_then(|avoid| crate::route_map::route_provider(requested, avoid))
            {
                Ok(p) => p,
                Err(e) => return Some(Err(e)),
            };
            let result = crate::commands_internal::route_direct_internal(
                provider.as_ref(),
                a.waypoints,
                a.target_km,
                a.insert,
                a.round_trip,
            )
            .await;
            Some(result.map(|v| serde_json::to_value(v).unwrap()))
        }
        // Task 93: the start time of a manual trip from the phone.
        "get_manual_trip_estimate" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                // Per end: a place id, or both lat and lon (a new place at
                // the phone GPS point has no id yet).
                #[serde(default)]
                origin_place_id: Option<String>,
                #[serde(default)]
                origin_lat: Option<f64>,
                #[serde(default)]
                origin_lon: Option<f64>,
                #[serde(default)]
                destination_place_id: Option<String>,
                #[serde(default)]
                destination_lat: Option<f64>,
                #[serde(default)]
                destination_lon: Option<f64>,
                end_datetime: String,
                // Task 94. Absent means the server default, as `route_direct`.
                #[serde(default)]
                provider: Option<crate::route_map::RouteProviderKind>,
            }
            let a: Args = match parse_args(args) {
                Ok(a) => a,
                Err(e) => return Some(Err(e)),
            };
            use crate::commands_internal::EstimateEnd;
            let ends = EstimateEnd::from_args(a.origin_place_id, a.origin_lat, a.origin_lon)
                .map_err(|e| format!("Origin: {e}"))
                .and_then(|o| {
                    EstimateEnd::from_args(a.destination_place_id, a.destination_lat, a.destination_lon)
                        .map_err(|e| format!("Destination: {e}"))
                        .map(|d| (o, d))
                });
            let (origin, destination) = match ends {
                Ok(ends) => ends,
                Err(e) => return Some(Err(e)),
            };
            let provider = match crate::route_map::route_provider(a.provider, vec![]) {
                Ok(p) => p,
                Err(e) => return Some(Err(e)),
            };
            let result = crate::commands_internal::get_manual_trip_estimate_internal(
                &state.db,
                provider.as_ref(),
                &origin,
                &destination,
                &a.end_datetime,
            )
            .await;
            Some(result.map(|v| serde_json::to_value(v).unwrap()))
        }
        // Task 99: a loop of the typed km for a manual trip to the same place.
        "get_manual_trip_loop" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                // A place id, or both lat and lon, as one end of the estimate.
                #[serde(default)]
                place_id: Option<String>,
                #[serde(default)]
                lat: Option<f64>,
                #[serde(default)]
                lon: Option<f64>,
                target_km: f64,
                end_datetime: String,
                #[serde(default)]
                provider: Option<crate::route_map::RouteProviderKind>,
            }
            let a: Args = match parse_args(args) {
                Ok(a) => a,
                Err(e) => return Some(Err(e)),
            };
            let place = match crate::commands_internal::EstimateEnd::from_args(a.place_id, a.lat, a.lon) {
                Ok(place) => place,
                Err(e) => return Some(Err(e)),
            };
            let provider = match crate::route_map::route_provider(a.provider, vec![]) {
                Ok(p) => p,
                Err(e) => return Some(Err(e)),
            };
            let result = crate::commands_internal::get_manual_trip_loop_internal(
                &state.db,
                provider.as_ref(),
                &place,
                a.target_km,
                &a.end_datetime,
            )
            .await;
            Some(result.map(|v| serde_json::to_value(v).unwrap()))
        }
        "route_round_trip" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                outbound: Vec<crate::models::Waypoint>,
                // Absent on the first request after the checkbox is ticked --
                // the backend derives the return leg from the outbound one.
                #[serde(default)]
                inbound: Vec<crate::models::Waypoint>,
                target_km: f64,
                #[serde(default)]
                insert: Option<crate::commands_internal::LegInsertPoint>,
                // Task 85. Defaulted so a caller that predates it still routes.
                #[serde(default)]
                avoid: Vec<String>,
                // Task 86. Absent means the server default (Sygic with a key).
                #[serde(default)]
                provider: Option<crate::route_map::RouteProviderKind>,
            }
            let a: Args = match parse_args(args) {
                Ok(a) => a,
                Err(e) => return Some(Err(e)),
            };
            let requested = a.provider;
            let provider = match crate::route_map::avoid::normalise_avoid(a.avoid)
                .and_then(|avoid| crate::route_map::route_provider(requested, avoid))
            {
                Ok(p) => p,
                Err(e) => return Some(Err(e)),
            };
            let result = crate::commands_internal::route_round_trip_internal(
                provider.as_ref(),
                a.outbound,
                a.inbound,
                a.target_km,
                a.insert,
            )
            .await;
            Some(result.map(|v| serde_json::to_value(v).unwrap()))
        }

        // ====================================================================
        // Place book — async (1, Nominatim geocode)
        // ====================================================================
        //
        // The other three place commands are sync and live in dispatcher.rs.
        //
        // This one writes nothing. Looking and committing are separate calls on
        // purpose: a geocode that saved its first guess would make that guess
        // permanent before anyone saw it, and the whole point of the book is
        // that no coordinate is stored without a human confirming it.
        "geocode_place" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                query: String,
            }
            let a: Args = match parse_args(args) {
                Ok(a) => a,
                Err(e) => return Some(Err(e)),
            };
            let provider = crate::places::HttpGeocodeProvider::public();
            let result = crate::commands_internal::geocode_place_internal(&provider, a.query).await;
            Some(result.map(|v| serde_json::to_value(v).unwrap()))
        }

        // ====================================================================
        // Fuelio — async (Task 90, Dropbox download)
        // ====================================================================
        //
        // Writes files into <DATA_DIR>/fuelio, not the database.
        "sync_fuelio_dropbox" => {
            #[derive(serde::Deserialize)]
            struct Args {
                year: i32,
            }
            let a: Args = match parse_args(args) {
                Ok(a) => a,
                Err(e) => return Some(Err(e)),
            };
            let result = crate::commands_internal::sync_fuelio_dropbox_internal(
                crate::fuelio::dropbox::DropboxConfig::from_env(),
                &state.app_dir,
                a.year,
            )
            .await;
            Some(result.map(|v| serde_json::to_value(v).unwrap()))
        }

        // Not an async command — let the caller fall through to sync dispatch.
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::matchers::{method, path as wm_path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    /// Regression guard for the gap this module's `get_trip_grid_data` arm closes:
    /// the push used to live outside the dispatcher, so the server — the
    /// canonical deployment — never pushed anything to Home Assistant.
    #[tokio::test]
    async fn get_trip_grid_data_pushes_suggested_fillup_to_ha() {
        let _env = crate::settings::test_env::lock();
        let ha = MockServer::start().await;
        Mock::given(method("POST"))
            .and(wm_path("/api/services/input_text/set_value"))
            .respond_with(ResponseTemplate::new(200))
            .mount(&ha)
            .await;

        let dir = tempfile::tempdir().unwrap();
        let mut settings = crate::settings::LocalSettings::default();
        settings.ha_url = Some(ha.uri());
        settings.ha_api_token = Some("ha-token".into());
        settings.save(dir.path()).unwrap();

        let db = std::sync::Arc::new(crate::db::Database::in_memory().unwrap());
        let mut vehicle =
            crate::models::Vehicle::new_ice("Test".into(), "BA-123AB".into(), 50.0, 6.5, 0.0);
        vehicle.ha_fillup_sensor = Some("input_text.kniha_jazd_fillup".into());
        db.create_vehicle(&vehicle).unwrap();

        let state = ServerState {
            db,
            app_state: std::sync::Arc::new(crate::app_state::AppState::new()),
            app_dir: dir.path().to_path_buf(),
            static_dir: std::env::temp_dir(),
        };

        let result = dispatch_async(
            "get_trip_grid_data",
            json!({ "vehicleId": vehicle.id.to_string(), "year": 2026 }),
            &state,
        )
        .await;
        assert!(result.is_some(), "get_trip_grid_data must be handled here, not by dispatch_sync");
        assert!(result.unwrap().is_ok());

        // The push is spawned, so poll rather than assume it already landed.
        let mut requests = Vec::new();
        for _ in 0..50 {
            requests = ha.received_requests().await.unwrap_or_default();
            if !requests.is_empty() {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
        assert_eq!(requests.len(), 1, "server path must push the suggested fillup to HA");

        let body: serde_json::Value = serde_json::from_slice(&requests[0].body).unwrap();
        assert_eq!(body["entity_id"], "input_text.kniha_jazd_fillup");
        // No trips seeded → no open period → "full tank"
        assert_eq!(body["value"], "Plná nádrž");
    }

    /// generate_route must be routed here (it awaits OSRM) and must take
    /// `targetKm`, the name `src/lib/api.ts` sends. Bad args fail during
    /// parsing, so this pins both without touching the network.
    #[tokio::test]
    async fn generate_route_is_an_async_command_taking_target_km() {
        let state = ServerState {
            db: std::sync::Arc::new(crate::db::Database::in_memory().unwrap()),
            app_state: std::sync::Arc::new(crate::app_state::AppState::new()),
            app_dir: std::env::temp_dir(),
            static_dir: std::env::temp_dir(),
        };

        let result = dispatch_async("generate_route", json!({}), &state).await;
        let err = result
            .expect("generate_route must be handled here, not by dispatch_sync")
            .unwrap_err();
        assert!(err.contains("targetKm"), "got: {err}");

        // Task 91: the loop anchors at the trip's place, so the trip id is
        // required too. serde reports one missing field at a time.
        let err = dispatch_async("generate_route", json!({ "targetKm": 43.0 }), &state)
            .await
            .unwrap()
            .unwrap_err();
        assert!(err.contains("tripId"), "got: {err}");
    }

    /// route_direct must be routed here (it awaits OSRM) and must take
    /// `waypoints`, the name `src/lib/api.ts` sends. Bad args fail during
    /// parsing, so this pins both without touching the network.
    #[tokio::test]
    async fn route_direct_is_an_async_command_taking_waypoints() {
        let state = ServerState {
            db: std::sync::Arc::new(crate::db::Database::in_memory().unwrap()),
            app_state: std::sync::Arc::new(crate::app_state::AppState::new()),
            app_dir: std::env::temp_dir(),
            static_dir: std::env::temp_dir(),
        };

        let result = dispatch_async("route_direct", json!({}), &state).await;
        let err = result
            .expect("route_direct must be handled here, not by dispatch_sync")
            .unwrap_err();
        assert!(err.contains("waypoints"), "got: {err}");

        // serde reports only the first missing field, so `waypoints` above
        // pins nothing about `targetKm` -- send a valid waypoint list and
        // check the next missing field by itself.
        let err = dispatch_async(
            "route_direct",
            json!({ "waypoints": [
                { "lat": 48.1, "lon": 17.1 },
                { "lat": 48.7, "lon": 21.2 }
            ] }),
            &state,
        )
        .await
        .expect("route_direct must be handled here, not by dispatch_sync")
        .unwrap_err();
        assert!(err.contains("targetKm"), "got: {err}");
    }

    /// A crafted avoid value is rejected before any provider is built or any
    /// request is sent (the value would end up in a URL).
    #[tokio::test]
    async fn route_direct_rejects_a_bad_avoid_value_before_any_network_call() {
        let state = ServerState {
            db: std::sync::Arc::new(crate::db::Database::in_memory().unwrap()),
            app_state: std::sync::Arc::new(crate::app_state::AppState::new()),
            app_dir: std::env::temp_dir(),
            static_dir: std::env::temp_dir(),
        };
        let result = dispatch_async(
            "route_direct",
            json!({
                "waypoints": [{ "lat": 48.1486, "lon": 17.1077 }, { "lat": 49.1951, "lon": 16.6068 }],
                "targetKm": 130.0,
                "avoid": ["cze:tolls|svk:tolls"]
            }),
            &state,
        )
        .await;
        match result {
            Some(Err(e)) => assert!(e.contains("Unsupported avoid value"), "got: {e}"),
            other => panic!("expected an avoid error, got: {other:?}"),
        }
    }

    /// A payload omitting `roundTrip` (every caller before Task 19, and any
    /// client that has not picked up the new field) must still parse --
    /// `#[serde(default)] round_trip: bool` is the backward-compatibility
    /// guarantee and must be pinned here, not just asserted in prose.
    ///
    /// Routing this through the real network would make the test slow and
    /// flaky, so it leans on `route_direct_internal`'s own "needs a start and
    /// an end" guard: a single waypoint fails there, AFTER argument parsing
    /// succeeded, and before any provider is ever called. If `round_trip`
    /// were a required field instead, parsing itself would fail first and
    /// this exact error text would never be reached.
    #[tokio::test]
    async fn route_direct_without_round_trip_field_still_parses() {
        let state = ServerState {
            db: std::sync::Arc::new(crate::db::Database::in_memory().unwrap()),
            app_state: std::sync::Arc::new(crate::app_state::AppState::new()),
            app_dir: std::env::temp_dir(),
            static_dir: std::env::temp_dir(),
        };

        let err = dispatch_async(
            "route_direct",
            json!({
                "waypoints": [{ "lat": 48.1, "lon": 17.1 }],
                "targetKm": 420.0
            }),
            &state,
        )
        .await
        .expect("route_direct must be handled here, not by dispatch_sync")
        .unwrap_err();

        assert!(
            err.contains("got 1 point"),
            "a payload omitting roundTrip must still parse and reach \
             route_direct_internal's own waypoint-count guard, not fail on a \
             missing field, got: {err}"
        );
    }

    /// route_round_trip awaits OSRM twice, so it must be routed here and not
    /// by dispatch_sync. Like the route_direct tests beside it, this asserts
    /// on the ARGUMENT parsing only -- it leans on the function's own
    /// endpoint guard to fail before any network call is made.
    #[tokio::test]
    async fn route_round_trip_is_an_async_command_and_inbound_is_optional() {
        let state = ServerState {
            db: std::sync::Arc::new(crate::db::Database::in_memory().unwrap()),
            app_state: std::sync::Arc::new(crate::app_state::AppState::new()),
            app_dir: std::env::temp_dir(),
            static_dir: std::env::temp_dir(),
        };

        let result = dispatch_async(
            "route_round_trip",
            json!({
                "outbound": [{ "lat": 48.1, "lon": 17.1 }],
                "targetKm": 50.0
            }),
            &state,
        )
        .await
        .expect("route_round_trip must be handled here, not by dispatch_sync");

        let err = result.unwrap_err();
        assert!(
            err.contains("start and an end"),
            "a one-point outbound leg must reach the function's own guard, not \
             fail on a missing `inbound` field: {err}"
        );
    }

    /// A vehicle without the helper configured must not generate HA traffic.
    #[tokio::test]
    async fn get_trip_grid_data_does_not_push_without_sensor() {
        let _env = crate::settings::test_env::lock();
        let ha = MockServer::start().await;
        Mock::given(method("POST"))
            .and(wm_path("/api/services/input_text/set_value"))
            .respond_with(ResponseTemplate::new(200))
            .mount(&ha)
            .await;

        let dir = tempfile::tempdir().unwrap();
        let mut settings = crate::settings::LocalSettings::default();
        settings.ha_url = Some(ha.uri());
        settings.ha_api_token = Some("ha-token".into());
        settings.save(dir.path()).unwrap();

        let db = std::sync::Arc::new(crate::db::Database::in_memory().unwrap());
        let vehicle =
            crate::models::Vehicle::new_ice("Test".into(), "BA-123AB".into(), 50.0, 6.5, 0.0);
        db.create_vehicle(&vehicle).unwrap();

        let state = ServerState {
            db,
            app_state: std::sync::Arc::new(crate::app_state::AppState::new()),
            app_dir: dir.path().to_path_buf(),
            static_dir: std::env::temp_dir(),
        };

        dispatch_async(
            "get_trip_grid_data",
            json!({ "vehicleId": vehicle.id.to_string(), "year": 2026 }),
            &state,
        )
        .await
        .unwrap()
        .unwrap();

        tokio::time::sleep(std::time::Duration::from_millis(150)).await;
        assert!(ha.received_requests().await.unwrap_or_default().is_empty());
    }

    /// Web-mode export must honour the user's column visibility and sort choice,
    /// and must prepend the synthetic year-opening row. Before Task 73 all three
    /// were hardcoded away, so the browser export silently disagreed with the
    /// grid the user was looking at.
    #[tokio::test]
    async fn export_html_honours_hidden_columns_and_sort_direction() {
        use crate::models::{Settings, Trip};
        use chrono::{NaiveDate, Utc};

        let dir = tempfile::tempdir().unwrap();
        let db = std::sync::Arc::new(crate::db::Database::in_memory().unwrap());

        let vehicle =
            crate::models::Vehicle::new_ice("Test".into(), "BA-123AB".into(), 50.0, 6.5, 10_000.0);
        db.create_vehicle(&vehicle).unwrap();
        db.save_settings(&Settings::default()).unwrap();

        // Two trips on different days, so sort direction is observable.
        let make_trip = |day: u32, destination: &str, odo: f64| Trip {
            origin_place_id: uuid::Uuid::nil(),
            destination_place_id: uuid::Uuid::nil(),
            id: uuid::Uuid::new_v4(),
            vehicle_id: vehicle.id,
            start_datetime: NaiveDate::from_ymd_opt(2026, 3, day)
                .unwrap()
                .and_hms_opt(8, 0, 0)
                .unwrap(),
            end_datetime: None,
            origin: "Bratislava".into(),
            destination: destination.into(),
            distance_km: 60.0,
            odometer: odo,
            purpose: "test".into(),
            fuel_liters: None,
            fuel_cost_eur: None,
            full_tank: false,
            energy_kwh: None,
            energy_cost_eur: None,
            full_charge: false,
            soc_override_percent: None,
            other_costs_eur: None,
            other_costs_note: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        db.create_trip(&db.with_places_for_test(&make_trip(1, "TRNAVA", 10_060.0))).unwrap();
        db.create_trip(&db.with_places_for_test(&make_trip(2, "KOSICE", 10_120.0))).unwrap();

        let state = ServerState {
            db,
            app_state: std::sync::Arc::new(crate::app_state::AppState::new()),
            app_dir: dir.path().to_path_buf(),
            static_dir: std::env::temp_dir(),
        };

        // "time" is one of the five hideable columns (grep `is_visible("` in
        // export.rs for the full set: time, fuelConsumed, fuelRemaining,
        // otherCosts, otherCostsNote). It renders the `col_end_datetime`
        // header, so give THAT label a distinctive marker - presence/absence in
        // the HTML is then unambiguous.
        let mut labels = serde_json::to_value(crate::export::sample_export_labels()).unwrap();
        labels["col_end_datetime"] = serde_json::json!("CAS-MARKER");

        let visible = dispatch_async(
            "export_html",
            serde_json::json!({
                "vehicleId": vehicle.id.to_string(),
                "year": 2026,
                "labels": labels.clone(),
                "hiddenColumns": [],
                "sortDirection": "desc"
            }),
            &state,
        )
        .await
        .unwrap()
        .unwrap();
        let visible = visible.as_str().unwrap();
        assert!(
            visible.contains("CAS-MARKER"),
            "time column should render when not hidden"
        );

        let hidden = dispatch_async(
            "export_html",
            serde_json::json!({
                "vehicleId": vehicle.id.to_string(),
                "year": 2026,
                "labels": labels.clone(),
                "hiddenColumns": ["time"],
                "sortDirection": "desc"
            }),
            &state,
        )
        .await
        .unwrap()
        .unwrap();
        assert!(
            !hidden.as_str().unwrap().contains("CAS-MARKER"),
            "hiddenColumns was ignored - the time column still rendered"
        );

        // sortDirection: "desc" puts the newest trip first. The `visible` render
        // above already used "desc", so compare against an "asc" render.
        let ascending = dispatch_async(
            "export_html",
            serde_json::json!({
                "vehicleId": vehicle.id.to_string(),
                "year": 2026,
                "labels": labels,
                "hiddenColumns": [],
                "sortDirection": "asc"
            }),
            &state,
        )
        .await
        .unwrap()
        .unwrap();
        let ascending = ascending.as_str().unwrap();

        let desc_kosice = visible
            .find("KOSICE")
            .expect("KOSICE missing from desc render");
        let desc_trnava = visible
            .find("TRNAVA")
            .expect("TRNAVA missing from desc render");
        assert!(
            desc_kosice < desc_trnava,
            "sortDirection=desc should put the newer trip (KOSICE) first"
        );

        let asc_kosice = ascending
            .find("KOSICE")
            .expect("KOSICE missing from asc render");
        let asc_trnava = ascending
            .find("TRNAVA")
            .expect("TRNAVA missing from asc render");
        assert!(
            asc_trnava < asc_kosice,
            "sortDirection=asc should put the older trip (TRNAVA) first - \
             the argument was ignored"
        );

        // The synthetic year-opening row. Web mode never emitted it, so after the
        // migration the printed logbook would silently lose the baseline odometer
        // the on-screen grid still shows.
        assert!(
            ascending.contains("Prvý záznam"),
            "the synthetic first-record row is missing from the web export"
        );

        // It must sort FIRST. The row is appended to `trips`, not inserted at the
        // front — its position comes entirely from `trip_numbers[nil] = 0` giving
        // it sort_key 0.0. Asserting the rendered order is what protects that; a
        // bare `contains("10000")` would not, because the first real trip's
        // odo-start cell renders 10000 too (the vehicle's initial odometer).
        let asc_first_record = ascending
            .find("Prvý záznam")
            .expect("first-record row missing from asc render");
        assert!(
            asc_first_record < asc_trnava,
            "the year-opening row must print before the first real trip"
        );

        // The opening row carries no distance, so it must not inflate the totals
        // on what is a legal-compliance document. Two 60 km trips = 120 km; if the
        // synthetic row ever gained a distance this is what would catch it.
        // Matched against the footer's own markup, not a bare "120": the second
        // trip's odometer renders as 10120, which contains "120" and would satisfy
        // a substring check no matter what the totals said.
        assert!(
            ascending.contains(r#"<div class="footer-value">120 km</div>"#),
            "total distance should be 120 km - the synthetic row must contribute none"
        );
    }

    /// export_xlsx returns a named xlsx file and honours the same view
    /// arguments as export_html (it shares build_export_data).
    #[tokio::test]
    async fn export_xlsx_returns_a_named_xlsx_file() {
        use crate::models::{Settings, Trip};
        use base64::Engine;
        use calamine::{open_workbook_from_rs, Reader, Xlsx};
        use chrono::{NaiveDate, Utc};

        let dir = tempfile::tempdir().unwrap();
        let db = std::sync::Arc::new(crate::db::Database::in_memory().unwrap());
        let vehicle =
            crate::models::Vehicle::new_ice("Test".into(), "BA-123AB".into(), 50.0, 6.5, 10_000.0);
        db.create_vehicle(&vehicle).unwrap();
        db.save_settings(&Settings::default()).unwrap();
        let trip = Trip {
            origin_place_id: uuid::Uuid::nil(),
            destination_place_id: uuid::Uuid::nil(),
            id: uuid::Uuid::new_v4(),
            vehicle_id: vehicle.id,
            start_datetime: NaiveDate::from_ymd_opt(2026, 3, 1)
                .unwrap()
                .and_hms_opt(8, 0, 0)
                .unwrap(),
            end_datetime: None,
            origin: "Bratislava".into(),
            destination: "TRNAVA".into(),
            distance_km: 60.0,
            odometer: 10_060.0,
            purpose: "test".into(),
            fuel_liters: None,
            fuel_cost_eur: None,
            full_tank: false,
            energy_kwh: None,
            energy_cost_eur: None,
            full_charge: false,
            soc_override_percent: None,
            other_costs_eur: None,
            other_costs_note: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        db.create_trip(&db.with_places_for_test(&trip)).unwrap();
        let state = ServerState {
            db,
            app_state: std::sync::Arc::new(crate::app_state::AppState::new()),
            app_dir: dir.path().to_path_buf(),
            static_dir: std::env::temp_dir(),
        };

        let mut labels = serde_json::to_value(crate::export::sample_export_labels()).unwrap();
        labels["col_end_datetime"] = serde_json::json!("CAS-MARKER");
        let result = dispatch_async(
            "export_xlsx",
            serde_json::json!({
                "vehicleId": vehicle.id.to_string(),
                "year": 2026,
                "labels": labels,
                "hiddenColumns": ["time"],
                "sortDirection": "desc"
            }),
            &state,
        )
        .await
        .expect("export_xlsx must be handled here")
        .unwrap();

        assert_eq!(result["fileName"], "kniha-jazd-BA-123AB-2026.xlsx");
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(result["base64"].as_str().unwrap())
            .unwrap();
        assert_eq!(&bytes[..2], b"PK", "an xlsx file is a zip");

        let mut book: Xlsx<_> = open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
        let range = book.worksheet_range("Kniha jázd").unwrap();
        let has_marker = range
            .used_cells()
            .any(|(_, _, v)| *v == calamine::Data::String("CAS-MARKER".into()));
        assert!(!has_marker, "hiddenColumns was ignored - the time column is in the file");
        let has_trip = range
            .used_cells()
            .any(|(_, _, v)| *v == calamine::Data::String("TRNAVA".into()));
        assert!(has_trip, "the trip must be in the file");
    }

    /// With the `export_normalized` setting ON, the export is always ascending
    /// and shows every column. The backend decides this, so whatever the grid
    /// sends (hidden columns, desc) has no effect.
    #[tokio::test]
    async fn export_html_normalized_setting_overrides_view_args() {
        use crate::models::{Settings, Trip};
        use chrono::{NaiveDate, Utc};

        let dir = tempfile::tempdir().unwrap();
        let db = std::sync::Arc::new(crate::db::Database::in_memory().unwrap());

        let vehicle =
            crate::models::Vehicle::new_ice("Test".into(), "BA-123AB".into(), 50.0, 6.5, 10_000.0);
        db.create_vehicle(&vehicle).unwrap();
        db.save_settings(&Settings::default()).unwrap();

        let make_trip = |day: u32, destination: &str, odo: f64| Trip {
            origin_place_id: uuid::Uuid::nil(),
            destination_place_id: uuid::Uuid::nil(),
            id: uuid::Uuid::new_v4(),
            vehicle_id: vehicle.id,
            start_datetime: NaiveDate::from_ymd_opt(2026, 3, day)
                .unwrap()
                .and_hms_opt(8, 0, 0)
                .unwrap(),
            end_datetime: None,
            origin: "Bratislava".into(),
            destination: destination.into(),
            distance_km: 60.0,
            odometer: odo,
            purpose: "test".into(),
            fuel_liters: None,
            fuel_cost_eur: None,
            full_tank: false,
            energy_kwh: None,
            energy_cost_eur: None,
            full_charge: false,
            soc_override_percent: None,
            other_costs_eur: None,
            other_costs_note: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        db.create_trip(&db.with_places_for_test(&make_trip(1, "TRNAVA", 10_060.0))).unwrap();
        db.create_trip(&db.with_places_for_test(&make_trip(2, "KOSICE", 10_120.0))).unwrap();

        crate::commands_internal::settings_cmd::set_export_normalized_internal(dir.path(), true)
            .unwrap();

        let state = ServerState {
            db,
            app_state: std::sync::Arc::new(crate::app_state::AppState::new()),
            app_dir: dir.path().to_path_buf(),
            static_dir: std::env::temp_dir(),
        };

        // Same marker trick as the test above: "time" renders `col_end_datetime`.
        let mut labels = serde_json::to_value(crate::export::sample_export_labels()).unwrap();
        labels["col_end_datetime"] = serde_json::json!("CAS-MARKER");

        let html = dispatch_async(
            "export_html",
            serde_json::json!({
                "vehicleId": vehicle.id.to_string(),
                "year": 2026,
                "labels": labels,
                "hiddenColumns": ["time", "fuelConsumed", "fuelRemaining", "otherCosts", "otherCostsNote"],
                "sortDirection": "desc"
            }),
            &state,
        )
        .await
        .unwrap()
        .unwrap();
        let html = html.as_str().unwrap();

        assert!(
            html.contains("CAS-MARKER"),
            "normalized export must show every column - hiddenColumns was applied"
        );
        let trnava = html.find("TRNAVA").expect("TRNAVA missing");
        let kosice = html.find("KOSICE").expect("KOSICE missing");
        assert!(
            trnava < kosice,
            "normalized export must be ascending - sortDirection=desc was applied"
        );
    }

    /// geocode_place must be routed here (it awaits Nominatim) and must take
    /// `query`, the name `src/lib/api.ts` sends. Bad args fail during parsing,
    /// so this pins both without touching the network.
    #[tokio::test]
    async fn geocode_place_is_an_async_command_taking_query() {
        let state = ServerState {
            db: std::sync::Arc::new(crate::db::Database::in_memory().unwrap()),
            app_state: std::sync::Arc::new(crate::app_state::AppState::new()),
            app_dir: std::env::temp_dir(),
            static_dir: std::env::temp_dir(),
        };

        let result = dispatch_async("geocode_place", json!({}), &state).await;
        let err = result
            .expect("geocode_place must be handled here, not by dispatch_sync")
            .unwrap_err();
        assert!(err.contains("query"), "got: {err}");
    }

    /// Task 99: get_manual_trip_loop awaits the router, so it must be routed
    /// here. Missing args and an unknown place fail before any router call.
    #[tokio::test]
    async fn get_manual_trip_loop_is_an_async_command_taking_a_place_a_km_and_an_end() {
        let state = ServerState {
            db: std::sync::Arc::new(crate::db::Database::in_memory().unwrap()),
            app_state: std::sync::Arc::new(crate::app_state::AppState::new()),
            app_dir: std::env::temp_dir(),
            static_dir: std::env::temp_dir(),
        };
        let call = |args: Value| dispatch_async("get_manual_trip_loop", args, &state);

        let err = call(json!({ "endDatetime": "2026-11-05T12:00" }))
            .await
            .expect("handled here, not by dispatch_sync")
            .unwrap_err();
        assert!(err.contains("targetKm"), "got: {err}");
        let err = call(json!({ "targetKm": 45.0, "endDatetime": "2026-11-05T12:00" }))
            .await
            .unwrap()
            .unwrap_err();
        assert!(err.contains("place id"), "got: {err}");
        let err = call(json!({ "placeId": "no-such-id", "targetKm": 45.0, "endDatetime": "2026-11-05T12:00" }))
            .await
            .unwrap()
            .unwrap_err();
        assert!(err.contains("no-such-id"), "got: {err}");
    }

    /// Task 93: get_manual_trip_estimate awaits the router, so it must be
    /// routed here. A bad end or an unknown place fails before any provider
    /// is called, so this needs no network.
    #[tokio::test]
    async fn get_manual_trip_estimate_is_an_async_command_taking_two_places_and_an_end() {
        let state = ServerState {
            db: std::sync::Arc::new(crate::db::Database::in_memory().unwrap()),
            app_state: std::sync::Arc::new(crate::app_state::AppState::new()),
            app_dir: std::env::temp_dir(),
            static_dir: std::env::temp_dir(),
        };
        let call = |args: Value| dispatch_async("get_manual_trip_estimate", args, &state);

        let err = call(json!({})).await.expect("handled here, not by dispatch_sync").unwrap_err();
        assert!(err.contains("endDatetime"), "got: {err}");
        let end = "2026-11-05T12:00";
        // Per end: a place id, or both lat and lon.
        let err = call(json!({ "destinationPlaceId": "b", "endDatetime": end }))
            .await
            .unwrap()
            .unwrap_err();
        assert!(err.starts_with("Origin:"), "got: {err}");
        let err = call(json!({
            "originPlaceId": "a", "destinationLat": 48.1, "endDatetime": end
        }))
        .await
        .unwrap()
        .unwrap_err();
        assert!(err.starts_with("Destination:"), "got: {err}");
        let err = call(json!({
            "originPlaceId": "a", "originLat": 48.1, "originLon": 17.1,
            "destinationLat": 48.7, "destinationLon": 21.2, "endDatetime": end
        }))
        .await
        .unwrap()
        .unwrap_err();
        assert!(err.contains("not both"), "got: {err}");
        // A point end parses: the unknown origin place fails next.
        let err = call(json!({
            "originPlaceId": "a", "destinationLat": 48.7, "destinationLon": 21.2,
            "endDatetime": end
        }))
        .await
        .unwrap()
        .unwrap_err();
        assert!(err.contains("Miesto neexistuje: a"), "got: {err}");
        let err = call(json!({
            "originPlaceId": "a", "destinationPlaceId": "b", "endDatetime": "2026-11-05T12:00"
        }))
        .await
        .unwrap()
        .unwrap_err();
        assert!(err.contains("Miesto neexistuje"), "got: {err}");
    }
}
