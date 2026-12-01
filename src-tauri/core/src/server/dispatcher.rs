//! Sync RPC dispatcher — routes command name strings to `_internal` functions.

use serde_json::Value;

use super::ServerState;

/// Deserialize JSON args into a typed struct, returning a human-readable error.
fn parse_args<T: serde::de::DeserializeOwned>(args: Value) -> Result<T, String> {
    serde_json::from_value(args).map_err(|e| format!("Invalid args: {e}"))
}

/// The Fuelio commands work only when Dropbox is configured (Task 90).
fn fuelio_configured() -> bool {
    crate::fuelio::dropbox::DropboxConfig::from_env().is_some()
}

/// Dispatch a synchronous command by name.
///
/// Returns `Ok(Value)` on success or `Err(message)` on failure.
/// Unknown commands produce an `Err` with "Unknown command: …".
#[allow(clippy::too_many_lines)]
pub fn dispatch_sync(command: &str, args: Value, state: &ServerState) -> Result<Value, String> {
    match command {
        // ====================================================================
        // Vehicles
        // ====================================================================
        "get_vehicles" => {
            let v = crate::commands_internal::get_vehicles_internal(&state.db)?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "get_active_vehicle" => {
            let v = crate::commands_internal::get_active_vehicle_internal(&state.db)?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "create_vehicle" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                name: String,
                license_plate: String,
                initial_odometer: f64,
                vehicle_type: Option<String>,
                tank_size_liters: Option<f64>,
                tp_consumption: Option<f64>,
                battery_capacity_kwh: Option<f64>,
                baseline_consumption_kwh: Option<f64>,
                initial_battery_percent: Option<f64>,
                vin: Option<String>,
                driver_name: Option<String>,
            }
            let a: Args = parse_args(args)?;
            let v = crate::commands_internal::create_vehicle_internal(
                &state.db,
                &state.app_state,
                a.name,
                a.license_plate,
                a.initial_odometer,
                a.vehicle_type,
                a.tank_size_liters,
                a.tp_consumption,
                a.battery_capacity_kwh,
                a.baseline_consumption_kwh,
                a.initial_battery_percent,
                a.vin,
                a.driver_name,
            )?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "update_vehicle" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                vehicle: crate::models::Vehicle,
            }
            let a: Args = parse_args(args)?;
            crate::commands_internal::update_vehicle_internal(&state.db, &state.app_state, a.vehicle)?;
            Ok(serde_json::to_value(()).unwrap())
        }
        "delete_vehicle" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                id: String,
            }
            let a: Args = parse_args(args)?;
            crate::commands_internal::delete_vehicle_internal(&state.db, &state.app_state, a.id)?;
            Ok(serde_json::to_value(()).unwrap())
        }
        "set_active_vehicle" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                id: String,
            }
            let a: Args = parse_args(args)?;
            crate::commands_internal::set_active_vehicle_internal(&state.db, &state.app_state, a.id)?;
            Ok(serde_json::to_value(()).unwrap())
        }

        // ====================================================================
        // Trips
        // ====================================================================
        "get_trips" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                vehicle_id: String,
            }
            let a: Args = parse_args(args)?;
            let v = crate::commands_internal::get_trips_internal(&state.db, a.vehicle_id)?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "get_trips_for_year" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                vehicle_id: String,
                year: i32,
            }
            let a: Args = parse_args(args)?;
            let v =
                crate::commands_internal::get_trips_for_year_internal(&state.db, a.vehicle_id, a.year)?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "get_years_with_trips" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                vehicle_id: String,
            }
            let a: Args = parse_args(args)?;
            let v = crate::commands_internal::get_years_with_trips_internal(&state.db, a.vehicle_id)?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "create_trip" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                vehicle_id: String,
                start_datetime: String,
                end_datetime: String,
                origin_place_id: String,
                destination_place_id: String,
                distance_km: f64,
                odometer: f64,
                purpose: String,
                fuel_liters: Option<f64>,
                fuel_cost: Option<f64>,
                full_tank: Option<bool>,
                energy_kwh: Option<f64>,
                energy_cost_eur: Option<f64>,
                full_charge: Option<bool>,
                soc_override_percent: Option<f64>,
                other_costs: Option<f64>,
                other_costs_note: Option<String>,
            }
            let a: Args = parse_args(args)?;
            let v = crate::commands_internal::create_trip_internal(
                &state.db,
                &state.app_state,
                a.vehicle_id,
                a.start_datetime,
                a.end_datetime,
                a.origin_place_id,
                a.destination_place_id,
                a.distance_km,
                a.odometer,
                a.purpose,
                a.fuel_liters,
                a.fuel_cost,
                a.full_tank,
                a.energy_kwh,
                a.energy_cost_eur,
                a.full_charge,
                a.soc_override_percent,
                a.other_costs,
                a.other_costs_note,
            )?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "update_trip" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                id: String,
                start_datetime: String,
                end_datetime: String,
                origin_place_id: String,
                destination_place_id: String,
                distance_km: f64,
                odometer: f64,
                purpose: String,
                fuel_liters: Option<f64>,
                fuel_cost_eur: Option<f64>,
                full_tank: Option<bool>,
                energy_kwh: Option<f64>,
                energy_cost_eur: Option<f64>,
                full_charge: Option<bool>,
                soc_override_percent: Option<f64>,
                other_costs_eur: Option<f64>,
                other_costs_note: Option<String>,
            }
            let a: Args = parse_args(args)?;
            let v = crate::commands_internal::update_trip_internal(
                &state.db,
                &state.app_state,
                a.id,
                a.start_datetime,
                a.end_datetime,
                a.origin_place_id,
                a.destination_place_id,
                a.distance_km,
                a.odometer,
                a.purpose,
                a.fuel_liters,
                a.fuel_cost_eur,
                a.full_tank,
                a.energy_kwh,
                a.energy_cost_eur,
                a.full_charge,
                a.soc_override_percent,
                a.other_costs_eur,
                a.other_costs_note,
            )?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "update_trip_cascade" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                id: String,
                start_datetime: String,
                end_datetime: String,
                origin_place_id: String,
                destination_place_id: String,
                distance_km: f64,
                odometer: f64,
                purpose: String,
                fuel_liters: Option<f64>,
                fuel_cost_eur: Option<f64>,
                full_tank: Option<bool>,
                energy_kwh: Option<f64>,
                energy_cost_eur: Option<f64>,
                full_charge: Option<bool>,
                soc_override_percent: Option<f64>,
                other_costs_eur: Option<f64>,
                other_costs_note: Option<String>,
                dry_run: bool,
            }
            let a: Args = parse_args(args)?;
            let v = crate::commands_internal::update_trip_cascade_internal(
                &state.db,
                &state.app_state,
                a.id,
                a.start_datetime,
                a.end_datetime,
                a.origin_place_id,
                a.destination_place_id,
                a.distance_km,
                a.odometer,
                a.purpose,
                a.fuel_liters,
                a.fuel_cost_eur,
                a.full_tank,
                a.energy_kwh,
                a.energy_cost_eur,
                a.full_charge,
                a.soc_override_percent,
                a.other_costs_eur,
                a.other_costs_note,
                a.dry_run,
            )?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "apply_saved_route_distance" => {
            // Trip id and dry run only: the road km comes from trip_routes, not
            // from the browser (task 87, D2).
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                trip_id: String,
                dry_run: bool,
            }
            let a: Args = parse_args(args)?;
            let v = crate::commands_internal::apply_saved_route_distance_internal(
                &state.db,
                &state.app_state,
                a.trip_id,
                a.dry_run,
            )?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "create_trip_cascade" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                vehicle_id: String,
                start_datetime: String,
                end_datetime: String,
                origin_place_id: String,
                destination_place_id: String,
                distance_km: f64,
                purpose: String,
                fuel_liters: Option<f64>,
                fuel_cost: Option<f64>,
                full_tank: Option<bool>,
                energy_kwh: Option<f64>,
                energy_cost_eur: Option<f64>,
                full_charge: Option<bool>,
                soc_override_percent: Option<f64>,
                other_costs: Option<f64>,
                other_costs_note: Option<String>,
                dry_run: bool,
            }
            let a: Args = parse_args(args)?;
            let v = crate::commands_internal::create_trip_cascade_internal(
                &state.db,
                &state.app_state,
                a.vehicle_id,
                a.start_datetime,
                a.end_datetime,
                a.origin_place_id,
                a.destination_place_id,
                a.distance_km,
                a.purpose,
                a.fuel_liters,
                a.fuel_cost,
                a.full_tank,
                a.energy_kwh,
                a.energy_cost_eur,
                a.full_charge,
                a.soc_override_percent,
                a.other_costs,
                a.other_costs_note,
                a.dry_run,
            )?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "delete_trip_cascade" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                id: String,
                dry_run: bool,
            }
            let a: Args = parse_args(args)?;
            let v = crate::commands_internal::delete_trip_cascade_internal(
                &state.db,
                &state.app_state,
                a.id,
                a.dry_run,
            )?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "recalculate_odometers" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                vehicle_id: String,
                year: i32,
                dry_run: bool,
            }
            let a: Args = parse_args(args)?;
            let v = crate::commands_internal::recalculate_odometers_internal(
                &state.db,
                &state.app_state,
                a.vehicle_id,
                a.year,
                a.dry_run,
            )?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "delete_trip" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                id: String,
            }
            let a: Args = parse_args(args)?;
            crate::commands_internal::delete_trip_internal(&state.db, &state.app_state, a.id)?;
            Ok(serde_json::to_value(()).unwrap())
        }
        "get_routes" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                vehicle_id: String,
            }
            let a: Args = parse_args(args)?;
            let v = crate::commands_internal::get_routes_internal(&state.db, a.vehicle_id)?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "get_purposes" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                vehicle_id: String,
            }
            let a: Args = parse_args(args)?;
            let v = crate::commands_internal::get_purposes_internal(&state.db, a.vehicle_id)?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "get_inferred_trip_time_for_route" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                vehicle_id: String,
                origin_place_id: String,
                destination_place_id: String,
                row_date: String,
            }
            let a: Args = parse_args(args)?;
            let v = crate::commands_internal::get_inferred_trip_time_for_route_internal(
                &state.db,
                &state.app_dir,
                a.vehicle_id,
                a.origin_place_id,
                a.destination_place_id,
                a.row_date,
            )?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "get_copied_trip_defaults" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                trip_id: String,
                year: i32,
                // Absent means a plain copy, so older clients keep working.
                #[serde(default)]
                reversed: bool,
            }
            let a: Args = parse_args(args)?;
            let v = crate::commands_internal::get_copied_trip_defaults_internal(
                &state.db,
                a.trip_id,
                a.year,
                a.reversed,
            )?;
            Ok(serde_json::to_value(v).unwrap())
        }

        // ====================================================================
        // Statistics
        // ====================================================================
        "calculate_trip_stats" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                vehicle_id: String,
                year: i32,
            }
            let a: Args = parse_args(args)?;
            let v = crate::commands_internal::calculate_trip_stats_internal(
                &state.db,
                a.vehicle_id,
                a.year,
            )?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "reveal_secret" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                field: crate::commands_internal::reveal::SecretField,
                /// Absent is treated as an empty PIN, which is rejected like
                /// any other wrong one.
                #[serde(default)]
                pin: String,
            }
            let a: Args = parse_args(args)?;
            let value = crate::commands_internal::reveal::reveal_secret_internal(
                &state.app_dir,
                &state.app_state,
                a.field,
                &a.pin,
            )?;
            Ok(serde_json::to_value(value).unwrap())
        }

        // get_trip_grid_data lives in dispatcher_async — it also performs the
        // fire-and-forget HA suggested-fillup push, which needs a runtime.
        "calculate_magic_fill_liters" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                vehicle_id: String,
                year: i32,
                current_trip_km: f64,
                editing_trip_id: Option<String>,
            }
            let a: Args = parse_args(args)?;
            let v = crate::commands_internal::calculate_magic_fill_liters_internal(
                &state.db,
                a.vehicle_id,
                a.year,
                a.current_trip_km,
                a.editing_trip_id,
            )?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "preview_trip_calculation" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                vehicle_id: String,
                year: i32,
                // f64, like `Trip.distance_km` everywhere else. An i32 here
                // rejected a fractional km outright, so the preview never
                // answered and a new row saved odometer 0.
                distance_km: f64,
                fuel_liters: Option<f64>,
                full_tank: bool,
                insert_at_trip_id: Option<String>,
                editing_trip_id: Option<String>,
            }
            let a: Args = parse_args(args)?;
            let v = crate::commands_internal::preview_trip_calculation_internal(
                &state.db,
                a.vehicle_id,
                a.year,
                a.distance_km,
                a.fuel_liters,
                a.full_tank,
                a.insert_at_trip_id,
                a.editing_trip_id,
            )?;
            Ok(serde_json::to_value(v).unwrap())
        }

        // ====================================================================
        // Settings
        // ====================================================================
        "get_settings" => {
            let v = crate::commands_internal::settings_cmd::get_settings_internal(&state.db)?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "save_settings" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                company_name: String,
                company_ico: String,
                buffer_trip_purpose: String,
            }
            let a: Args = parse_args(args)?;
            let v = crate::commands_internal::settings_cmd::save_settings_internal(
                &state.db,
                &state.app_state,
                a.company_name,
                a.company_ico,
                a.buffer_trip_purpose,
            )?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "get_theme_preference" => {
            let v = crate::commands_internal::settings_cmd::get_theme_preference_internal(&state.app_dir)?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "set_theme_preference" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                theme: String,
            }
            let a: Args = parse_args(args)?;
            crate::commands_internal::settings_cmd::set_theme_preference_internal(&state.app_dir, a.theme)?;
            Ok(serde_json::to_value(()).unwrap())
        }
        "get_date_prefill_mode" => {
            let v = crate::commands_internal::settings_cmd::get_date_prefill_mode_internal(&state.app_dir)?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "set_date_prefill_mode" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                mode: crate::settings::DatePrefillMode,
            }
            let a: Args = parse_args(args)?;
            crate::commands_internal::settings_cmd::set_date_prefill_mode_internal(&state.app_dir, a.mode)?;
            Ok(serde_json::to_value(()).unwrap())
        }
        "get_hidden_columns" => {
            let v = crate::commands_internal::settings_cmd::get_hidden_columns_internal(&state.app_dir)?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "set_hidden_columns" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                columns: Vec<String>,
            }
            let a: Args = parse_args(args)?;
            crate::commands_internal::settings_cmd::set_hidden_columns_internal(&state.app_dir, a.columns)?;
            Ok(serde_json::to_value(()).unwrap())
        }
        "get_infer_trip_times" => {
            let v = crate::commands_internal::settings_cmd::get_infer_trip_times_internal(&state.app_dir)?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "set_infer_trip_times" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                enabled: bool,
            }
            let a: Args = parse_args(args)?;
            crate::commands_internal::settings_cmd::set_infer_trip_times_internal(&state.app_dir, a.enabled)?;
            Ok(serde_json::to_value(()).unwrap())
        }
        "get_export_normalized" => {
            let v = crate::commands_internal::settings_cmd::get_export_normalized_internal(&state.app_dir)?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "set_export_normalized" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                enabled: bool,
            }
            let a: Args = parse_args(args)?;
            crate::commands_internal::settings_cmd::set_export_normalized_internal(&state.app_dir, a.enabled)?;
            Ok(serde_json::to_value(()).unwrap())
        }
        "get_show_datetime_picker" => {
            let v = crate::commands_internal::settings_cmd::get_show_datetime_picker_internal(&state.app_dir)?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "set_show_datetime_picker" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                enabled: bool,
            }
            let a: Args = parse_args(args)?;
            crate::commands_internal::settings_cmd::set_show_datetime_picker_internal(&state.app_dir, a.enabled)?;
            Ok(serde_json::to_value(()).unwrap())
        }
        "get_fuelio_filters" => {
            let v = crate::commands_internal::settings_cmd::get_fuelio_filters_internal(&state.app_dir)?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "set_fuelio_filters" => {
            #[derive(serde::Deserialize)]
            struct Args {
                filters: crate::settings::FuelioFilters,
            }
            let a: Args = parse_args(args)?;
            crate::commands_internal::settings_cmd::set_fuelio_filters_internal(&state.app_dir, a.filters)?;
            Ok(serde_json::to_value(()).unwrap())
        }
        "get_db_location" => {
            let v = crate::commands_internal::settings_cmd::get_db_location_internal(&state.app_state)?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "get_app_mode" => {
            let v = crate::commands_internal::settings_cmd::get_app_mode_internal(&state.app_state)?;
            Ok(serde_json::to_value(v).unwrap())
        }
        // The workspace version in src-tauri/Cargo.toml, which `/release` bumps in
        // lockstep with package.json — so this is the ghcr tag the container came from.
        "get_app_version" => Ok(serde_json::to_value(env!("CARGO_PKG_VERSION")).unwrap()),

        // ====================================================================
        // Invoices -- sync
        // ====================================================================
        //
        // get_trips_for_paperless_assignment and assign_paperless_invoice live
        // in dispatcher_async: they await the Paperless fetch.
        "revert_paperless_override" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                doc_id: i64,
            }
            let a: Args = parse_args(args)?;
            crate::commands_internal::invoices::revert_paperless_override_internal(
                &state.db,
                &state.app_state,
                a.doc_id,
            )?;
            Ok(serde_json::to_value(()).unwrap())
        }
        "unassign_paperless_invoice" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                doc_id: i64,
            }
            let a: Args = parse_args(args)?;
            crate::commands_internal::invoices::unassign_paperless_invoice_internal(
                &state.db,
                &state.app_state,
                a.doc_id,
            )?;
            Ok(serde_json::to_value(()).unwrap())
        }

        // ====================================================================
        // Backup
        // ====================================================================
        "create_backup" => {
            let v = crate::commands_internal::create_backup_internal(
                &state.app_dir,
                &state.db,
                &state.app_state,
            )?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "create_backup_with_type" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                backup_type: String,
                update_version: Option<String>,
            }
            let a: Args = parse_args(args)?;
            let v = crate::commands_internal::create_backup_with_type_internal(
                &state.app_dir,
                &state.db,
                &state.app_state,
                a.backup_type,
                a.update_version,
            )?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "get_cleanup_preview" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                keep_count: u32,
            }
            let a: Args = parse_args(args)?;
            let v = crate::commands_internal::get_cleanup_preview_internal(
                &state.app_dir,
                a.keep_count,
            )?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "cleanup_pre_update_backups" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                keep_count: u32,
            }
            let a: Args = parse_args(args)?;
            let v = crate::commands_internal::cleanup_pre_update_backups_internal(
                &state.app_dir,
                a.keep_count,
            )?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "get_backup_retention" => {
            let v = crate::commands_internal::get_backup_retention_internal(&state.app_dir)?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "set_backup_retention" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                retention: crate::settings::BackupRetention,
            }
            let a: Args = parse_args(args)?;
            crate::commands_internal::set_backup_retention_internal(
                &state.app_dir,
                &state.app_state,
                a.retention,
            )?;
            Ok(serde_json::to_value(()).unwrap())
        }
        "list_backups" => {
            let v = crate::commands_internal::list_backups_internal(&state.app_dir)?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "get_backup_info" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                filename: String,
            }
            let a: Args = parse_args(args)?;
            let v =
                crate::commands_internal::get_backup_info_internal(&state.app_dir, a.filename)?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "delete_backup" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                filename: String,
            }
            let a: Args = parse_args(args)?;
            crate::commands_internal::delete_backup_internal(
                &state.app_dir,
                &state.app_state,
                a.filename,
            )?;
            Ok(serde_json::to_value(()).unwrap())
        }
        "restore_backup" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                filename: String,
            }
            let a: Args = parse_args(args)?;
            crate::commands_internal::restore_backup_internal(
                &state.app_dir,
                &state.db,
                &state.app_state,
                a.filename,
            )?;
            Ok(serde_json::to_value(()).unwrap())
        }

        // ====================================================================
        // Integrations — sync only
        // ====================================================================
        "get_ha_settings" => {
            let v = crate::commands_internal::integrations::get_ha_settings_internal(&state.app_dir)?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "save_ha_settings" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                url: Option<String>,
                token: Option<String>,
            }
            let a: Args = parse_args(args)?;
            crate::commands_internal::integrations::save_ha_settings_internal(
                &state.app_dir,
                &state.app_state,
                a.url,
                a.token,
            )?;
            Ok(serde_json::to_value(()).unwrap())
        }
        "get_paperless_settings" => {
            let v = crate::commands_internal::integrations::get_paperless_settings_internal(&state.app_dir)?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "save_paperless_settings" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                url: Option<String>,
                token: Option<String>,
                enabled: Option<bool>,
                field_name_datetime: Option<String>,
                field_name_liters: Option<String>,
                field_name_total: Option<String>,
            }
            let a: Args = parse_args(args)?;
            crate::commands_internal::integrations::save_paperless_settings_internal(
                &state.app_dir,
                &state.app_state,
                a.url,
                a.token,
                a.enabled,
                a.field_name_datetime,
                a.field_name_liters,
                a.field_name_total,
            )?;
            Ok(serde_json::to_value(()).unwrap())
        }

        // ====================================================================
        // Route maps — sync
        // ====================================================================
        //
        // generate_route and route_direct live in dispatcher_async -- they
        // await OSRM. start_route_for_trip stays here: the book's endpoints
        // come from a database lookup, not a geocode, so it awaits nothing.
        "start_route_for_trip" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                trip_id: String,
            }
            let a: Args = parse_args(args)?;
            let v = crate::commands_internal::start_route_for_trip_internal(&state.db, a.trip_id)?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "get_trip_route" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                trip_id: String,
            }
            let a: Args = parse_args(args)?;
            let v = crate::commands_internal::get_trip_route_internal(&state.db, a.trip_id)?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "save_trip_route" => {
            // datasetVersion and createdAt are deliberately absent: the backend
            // stamps both, so a client cannot misreport what it used.
            //
            // roundTrip is `#[serde(default)]`, unlike `mode`: a payload that
            // does not mention a round trip is not describing one, so `false`
            // is the truthful default (design decision 1, Task 20) -- not a
            // guess the way defaulting `mode` would be.
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                trip_id: String,
                waypoints: Vec<crate::models::Waypoint>,
                polyline: String,
                road_km: f64,
                mode: crate::models::RouteMode,
                #[serde(default)]
                round_trip: bool,
                // Task 85. Defaulted: a payload that predates it avoided nothing.
                #[serde(default)]
                avoid: Vec<String>,
                // Task 86. Absent = unknown, stored as NULL.
                #[serde(default)]
                provider: Option<crate::route_map::RouteProviderKind>,
                // Task 87. No default: a save now writes the trip's km, so a
                // client that forgets the flag must be refused, not guessed.
                dry_run: bool,
            }
            let a: Args = parse_args(args)?;
            let v = crate::commands_internal::save_trip_route_internal(
                &state.db,
                &state.app_state,
                a.trip_id,
                a.waypoints,
                a.polyline,
                a.road_km,
                a.mode,
                a.round_trip,
                a.avoid,
                a.provider,
                a.dry_run,
            )?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "save_trip_round_trip_route" => {
            // No `waypoints`, `polyline`, `roadKm` or `mode`: the backend
            // assembles all four from the two legs (ADR-008). Everything here
            // is a value the routing response itself produced.
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                trip_id: String,
                outbound_waypoints: Vec<crate::models::Waypoint>,
                inbound_waypoints: Vec<crate::models::Waypoint>,
                outbound_polyline: String,
                inbound_polyline: String,
                outbound_road_km: f64,
                inbound_road_km: f64,
                // Task 85. Defaulted: a payload that predates it avoided nothing.
                #[serde(default)]
                avoid: Vec<String>,
                // Task 86. Absent = unknown, stored as NULL.
                #[serde(default)]
                provider: Option<crate::route_map::RouteProviderKind>,
                // Task 87. No default, same reason as `save_trip_route`.
                dry_run: bool,
            }
            let a: Args = parse_args(args)?;
            let v = crate::commands_internal::save_trip_round_trip_route_internal(
                &state.db,
                &state.app_state,
                a.trip_id,
                a.outbound_waypoints,
                a.inbound_waypoints,
                a.outbound_polyline,
                a.inbound_polyline,
                a.outbound_road_km,
                a.inbound_road_km,
                a.avoid,
                a.provider,
                a.dry_run,
            )?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "get_route_providers" => {
            let v = crate::commands_internal::get_route_providers_internal();
            Ok(serde_json::to_value(v).unwrap())
        }
                "delete_trip_route" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                trip_id: String,
            }
            let a: Args = parse_args(args)?;
            crate::commands_internal::delete_trip_route_internal(
                &state.db,
                &state.app_state,
                a.trip_id,
            )?;
            Ok(serde_json::to_value(()).unwrap())
        }

        // ====================================================================
        // Place book — sync
        // ====================================================================
        //
        // geocode_place lives in dispatcher_async — it awaits Nominatim.
        "list_places" => {
            let v = crate::commands_internal::list_places_internal(&state.db)?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "set_home_place" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                // `deserialize_with` makes the key required: `{}` is an
                // error, and only `{ "id": null }` clears the home.
                #[serde(deserialize_with = "Option::deserialize")]
                id: Option<String>,
            }
            let a: Args = parse_args(args)?;
            crate::commands_internal::set_home_place_internal(&state.db, &state.app_state, a.id)?;
            Ok(serde_json::to_value(()).unwrap())
        }
        "create_place" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args { name: String, lat: f64, lon: f64, source: crate::models::PlaceSource }
            let a: Args = parse_args(args)?;
            let v = crate::commands_internal::create_place_internal(&state.db, &state.app_state, a.name, a.lat, a.lon, a.source)?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "rename_place" => {
            #[derive(serde::Deserialize)]
            struct Args { id: String, name: String }
            let a: Args = parse_args(args)?;
            let v = crate::commands_internal::rename_place_internal(&state.db, &state.app_state, a.id, a.name)?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "set_place_position" => {
            #[derive(serde::Deserialize)]
            struct Args { id: String, lat: f64, lon: f64, source: crate::models::PlaceSource }
            let a: Args = parse_args(args)?;
            let v = crate::commands_internal::set_place_position_internal(&state.db, &state.app_state, a.id, a.lat, a.lon, a.source)?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "delete_place" => {
            #[derive(serde::Deserialize)]
            struct Args { id: String }
            let a: Args = parse_args(args)?;
            crate::commands_internal::delete_place_internal(&state.db, &state.app_state, a.id)?;
            Ok(serde_json::to_value(()).unwrap())
        }
        "find_place" => {
            #[derive(serde::Deserialize)]
            struct Args { name: String }
            let a: Args = parse_args(args)?;
            let v = crate::commands_internal::find_place_internal(&state.db, a.name)?;
            Ok(serde_json::to_value(v).unwrap())
        }

        // ====================================================================
        // Fuelio (Task 90): cross-check, sync, and trip writes
        // ====================================================================
        // Only the DROPBOX_* secrets set Fuelio up (a bare folder does not).
        "is_fuelio_available" => Ok(serde_json::to_value(fuelio_configured()).unwrap()),
        "set_fuelio_drives_ignored" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                vehicle_id: String,
                drive_ids: Vec<String>,
                ignored: bool,
            }
            let a: Args = parse_args(args)?;
            crate::commands_internal::require_fuelio_internal(fuelio_configured())?;
            crate::commands_internal::set_fuelio_drives_ignored_internal(
                &state.db,
                &state.app_state,
                &a.vehicle_id,
                &a.drive_ids,
                a.ignored,
            )?;
            Ok(Value::Null)
        }
        "get_fuelio_crosscheck" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                vehicle_id: String,
                year: i32,
                // The merge rules from the page; absent = the defaults.
                max_gap_min: Option<i64>,
                max_jump_km: Option<f64>,
                loose_min_km_pct: Option<f64>,
                // The manual joins of the page; absent = none.
                #[serde(default)]
                joins: std::collections::HashSet<String>,
            }
            let a: Args = parse_args(args)?;
            crate::commands_internal::require_fuelio_internal(fuelio_configured())?;
            let default = crate::fuelio::MergeRules::default();
            let rules = crate::fuelio::MergeRules {
                max_gap_min: a.max_gap_min.unwrap_or(default.max_gap_min),
                max_jump_m: a.max_jump_km.map_or(default.max_jump_m, |km| km * 1000.0),
                loose_min_km_pct: a.loose_min_km_pct.unwrap_or(default.loose_min_km_pct),
            };
            let v = crate::commands_internal::get_fuelio_crosscheck_internal(
                &state.db,
                &state.app_dir,
                &a.vehicle_id,
                a.year,
                rules,
                &a.joins,
            )?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "get_fuelio_track" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                drive_ids: Vec<String>,
                trip_id: Option<String>,
            }
            let a: Args = parse_args(args)?;
            crate::commands_internal::require_fuelio_internal(fuelio_configured())?;
            let v = crate::commands_internal::get_fuelio_track_internal(
                &state.db,
                &state.app_dir,
                &a.drive_ids,
                a.trip_id.as_deref(),
            )?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "apply_fuelio_to_trip" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                trip_id: String,
                drive_ids: Vec<String>,
                fields: crate::commands_internal::FuelioFields,
                dry_run: bool,
            }
            let a: Args = parse_args(args)?;
            crate::commands_internal::require_fuelio_internal(fuelio_configured())?;
            let v = crate::commands_internal::apply_fuelio_to_trip_internal(
                &state.db,
                &state.app_state,
                &state.app_dir,
                &a.trip_id,
                &a.drive_ids,
                a.fields,
                a.dry_run,
            )?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "get_fuelio_add_preview" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                drive_ids: Vec<String>,
            }
            let a: Args = parse_args(args)?;
            crate::commands_internal::require_fuelio_internal(fuelio_configured())?;
            let v = crate::commands_internal::get_fuelio_add_preview_internal(
                &state.db,
                &state.app_dir,
                &a.drive_ids,
            )?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "add_fuelio_trip" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                vehicle_id: String,
                drive_ids: Vec<String>,
                // Task 93: per end, a place id or a new place name.
                #[serde(default)]
                origin_place_id: Option<String>,
                #[serde(default)]
                destination_place_id: Option<String>,
                #[serde(default)]
                new_origin_name: Option<String>,
                #[serde(default)]
                new_destination_name: Option<String>,
                purpose: String,
                with_route: bool,
                dry_run: bool,
            }
            let a: Args = parse_args(args)?;
            crate::commands_internal::require_fuelio_internal(fuelio_configured())?;
            use crate::commands_internal::TripEnd;
            let origin = TripEnd::from_args(a.origin_place_id, a.new_origin_name)
                .map_err(|e| format!("Origin: {e}"))?;
            let destination = TripEnd::from_args(a.destination_place_id, a.new_destination_name)
                .map_err(|e| format!("Destination: {e}"))?;
            let v = crate::commands_internal::add_fuelio_trip_internal(
                &state.db,
                &state.app_state,
                &state.app_dir,
                &a.vehicle_id,
                &a.drive_ids,
                &origin,
                &destination,
                &a.purpose,
                a.with_route,
                a.dry_run,
            )?;
            Ok(serde_json::to_value(v).unwrap())
        }
        // ====================================================================
        // Phone pages (Task 93). Not Fuelio: the manual flow uses it too.
        // ====================================================================
        "get_places_near" => {
            #[derive(serde::Deserialize)]
            struct Args {
                lat: f64,
                lon: f64,
            }
            let a: Args = parse_args(args)?;
            let v = crate::commands_internal::get_places_near_internal(&state.db, a.lat, a.lon)?;
            Ok(serde_json::to_value(v).unwrap())
        }
        "get_manual_trip_defaults" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                vehicle_id: String,
                end_datetime: String,
            }
            let a: Args = parse_args(args)?;
            let v = crate::commands_internal::get_manual_trip_defaults_internal(
                &state.db,
                &a.vehicle_id,
                &a.end_datetime,
            )?;
            Ok(serde_json::to_value(v).unwrap())
        }
        // Task 94: the route the user chose on the phone, stored after the
        // trip commit. A second write: the trip stays if it fails.
        "save_manual_trip_route" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                trip_id: String,
                polyline: String,
                road_km: f64,
                #[serde(default)]
                provider: Option<crate::route_map::RouteProviderKind>,
                // Task 99: the points of a loop. Absent for a direct route.
                #[serde(default)]
                waypoints: Option<Vec<crate::models::Waypoint>>,
            }
            let a: Args = parse_args(args)?;
            crate::commands_internal::save_manual_trip_route_internal(
                &state.db,
                &state.app_state,
                &a.trip_id,
                a.polyline,
                a.road_km,
                a.provider,
                a.waypoints,
            )?;
            Ok(serde_json::Value::Null)
        }
        // Task 99: the start of a loop after a new end time. The loop stays.
        "get_manual_trip_start" => {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                end_datetime: String,
                duration_min: i64,
            }
            let a: Args = parse_args(args)?;
            let start =
                crate::commands_internal::get_manual_trip_start_internal(&a.end_datetime, a.duration_min)?;
            Ok(serde_json::Value::String(start))
        }
        // ====================================================================
        // Unknown
        // ====================================================================
        _ => Err(format!("Unknown command: {command}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn test_state() -> ServerState {
        ServerState {
            db: std::sync::Arc::new(crate::db::Database::in_memory().unwrap()),
            app_state: std::sync::Arc::new(crate::app_state::AppState::new()),
            app_dir: std::env::temp_dir(),
            static_dir: std::env::temp_dir(),
        }
    }

    #[test]
    fn reveal_secret_over_rpc_is_disabled_without_a_configured_pin() {
        let _env = crate::settings::test_env::lock();
        let state = test_state();
        let err = dispatch_sync(
            "reveal_secret",
            json!({ "field": "haApiToken", "pin": "4269" }),
            &state,
        )
        .unwrap_err();
        assert!(err.contains("KNIHA_JAZD_REVEAL_PIN"), "got: {err}");
    }

    #[test]
    fn reveal_secret_over_rpc_requires_the_correct_pin() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = crate::settings::LocalSettings::default();
        s.ha_api_token = Some("file-ha".into());
        s.save(dir.path()).unwrap();

        crate::settings::test_env::with_env_vars(&[("KNIHA_JAZD_REVEAL_PIN", "4269")], || {
            let state = ServerState {
                db: std::sync::Arc::new(crate::db::Database::in_memory().unwrap()),
                app_state: std::sync::Arc::new(crate::app_state::AppState::new()),
                app_dir: dir.path().to_path_buf(),
                static_dir: std::env::temp_dir(),
            };

            let err = dispatch_sync(
                "reveal_secret",
                json!({ "field": "haApiToken", "pin": "0000" }),
                &state,
            )
            .unwrap_err();
            assert!(err.to_lowercase().contains("pin"), "got: {err}");

            let ok = dispatch_sync(
                "reveal_secret",
                json!({ "field": "haApiToken", "pin": "4269" }),
                &state,
            )
            .unwrap();
            assert_eq!(ok, json!("file-ha"));
        });
    }

    /// A missing "pin" argument must not be mistaken for a local caller.
    #[test]
    fn reveal_secret_over_rpc_without_a_pin_argument_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = crate::settings::LocalSettings::default();
        s.ha_api_token = Some("file-ha".into());
        s.save(dir.path()).unwrap();

        crate::settings::test_env::with_env_vars(&[("KNIHA_JAZD_REVEAL_PIN", "4269")], || {
            let state = ServerState {
                db: std::sync::Arc::new(crate::db::Database::in_memory().unwrap()),
                app_state: std::sync::Arc::new(crate::app_state::AppState::new()),
                app_dir: dir.path().to_path_buf(),
                static_dir: std::env::temp_dir(),
            };
            let err = dispatch_sync("reveal_secret", json!({ "field": "haApiToken" }), &state)
                .unwrap_err();
            assert!(!err.contains("file-ha"), "omitting the pin revealed the secret: {err}");
        });
    }

    /// The frontend sends these exact camelCase argument names.
    #[test]
    fn place_commands_round_trip_with_frontend_argument_names() {
        let state = test_state();
        let created = dispatch_sync(
            "create_place",
            json!({ "name": "Nitra", "lat": 48.3, "lon": 18.1, "source": "geocoder" }),
            &state,
        )
        .unwrap();
        let id = created["id"].as_str().unwrap().to_string();
        assert_eq!(created["name"], "Nitra");
        assert_eq!(created["source"], "geocoder");

        let renamed = dispatch_sync("rename_place", json!({ "id": id, "name": "Nitra 2" }), &state).unwrap();
        assert_eq!(renamed["name"], "Nitra 2");

        let moved = dispatch_sync(
            "set_place_position",
            json!({ "id": id, "lat": 48.31, "lon": 18.09, "source": "manual" }),
            &state,
        )
        .unwrap();
        assert_eq!(moved["id"], id.as_str());
        assert_eq!(moved["source"], "manual");

        let found = dispatch_sync("find_place", json!({ "name": "nitra 2" }), &state).unwrap();
        assert_eq!(found["id"], id.as_str());

        dispatch_sync("delete_place", json!({ "id": id }), &state).unwrap();
        let gone = dispatch_sync("find_place", json!({ "name": "Nitra 2" }), &state).unwrap();
        assert!(gone.is_null());
    }

    #[test]
    fn an_unknown_place_source_is_rejected_at_argument_parsing() {
        let state = test_state();
        assert!(dispatch_sync(
            "create_place",
            json!({ "name": "Nitra", "lat": 48.3, "lon": 18.1, "source": "gps" }),
            &state,
        )
        .is_err());
        let p = crate::commands_internal::create_place_internal(
            &state.db, &state.app_state, "Levice".into(), 48.2, 18.6, crate::models::PlaceSource::Manual,
        )
        .unwrap();
        assert!(dispatch_sync(
            "set_place_position",
            json!({ "id": p.id.to_string(), "lat": 48.2, "lon": 18.6, "source": "gps" }),
            &state,
        )
        .is_err());
        assert!(state.db.all_places().unwrap().len() == 1, "nothing was created");
    }

    #[test]
    fn set_home_place_needs_the_id_key() {
        // `{}` cleared the home without an error (code review, 2026-10-05).
        // To clear it, send `{ "id": null }` on purpose.
        let state = test_state();
        let id = state.db.ensure_place_for_test("Home St 1, Hometown").to_string();
        dispatch_sync("set_home_place", json!({ "id": id }), &state).unwrap();

        let err = dispatch_sync("set_home_place", json!({}), &state).unwrap_err();
        assert!(err.contains("id"), "got: {err}");
        assert!(state.db.get_home_place().unwrap().is_some(), "home must stay set");

        dispatch_sync("set_home_place", json!({ "id": null }), &state).unwrap();
        assert!(state.db.get_home_place().unwrap().is_none());
    }

    #[test]
    fn unknown_command_returns_error() {
        let state = test_state();
        let result = dispatch_sync("nonexistent", json!({}), &state);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Unknown"));
    }

    #[test]
    fn get_vehicles_returns_empty_list() {
        let state = test_state();
        let result = dispatch_sync("get_vehicles", json!({}), &state).unwrap();
        assert_eq!(result, json!([]));
    }

    #[test]
    fn create_vehicle_then_get() {
        let state = test_state();
        let args = json!({
            "name": "Test Car",
            "licensePlate": "BA-123AB",
            "initialOdometer": 50000.0,
            "vehicleType": "Ice",
            "tankSizeLiters": 50.0,
            "tpConsumption": 6.5
        });
        let created = dispatch_sync("create_vehicle", args, &state).unwrap();
        assert_eq!(created["name"], "Test Car");

        let vehicles = dispatch_sync("get_vehicles", json!({}), &state).unwrap();
        assert_eq!(vehicles.as_array().unwrap().len(), 1);
    }

    #[test]
    fn write_command_fails_in_read_only_mode() {
        let state = test_state();
        state.app_state.enable_read_only("Test read-only");

        let result = dispatch_sync(
            "create_vehicle",
            json!({
                "name": "Test",
                "licensePlate": "XX",
                "initialOdometer": 0.0,
                "vehicleType": "Ice",
                "tankSizeLiters": 50.0,
                "tpConsumption": 6.5
            }),
            &state,
        );
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("režime len na čítanie"));
    }

    #[test]
    fn restore_backup_roundtrip() {
        // File-backed DB matching get_db_paths_for_dir layout:
        // <app_dir>/kniha-jazd.db, backups in <app_dir>/backups.
        let dir = tempfile::tempdir().unwrap();
        let db =
            crate::db::Database::new(dir.path().join(crate::constants::paths::DB_FILENAME))
                .unwrap();
        let state = ServerState {
            db: std::sync::Arc::new(db),
            app_state: std::sync::Arc::new(crate::app_state::AppState::new()),
            app_dir: dir.path().to_path_buf(),
            static_dir: std::env::temp_dir(),
        };

        let vehicle_args = |name: &str, plate: &str| {
            json!({
                "name": name,
                "licensePlate": plate,
                "initialOdometer": 0.0,
                "vehicleType": "Ice",
                "tankSizeLiters": 50.0,
                "tpConsumption": 6.5
            })
        };

        // One vehicle → snapshot → second vehicle → restore → one vehicle again.
        dispatch_sync("create_vehicle", vehicle_args("Original", "BA-111AA"), &state).unwrap();
        let backup = dispatch_sync("create_backup", json!({}), &state).unwrap();
        let filename = backup["filename"].as_str().unwrap().to_string();

        dispatch_sync("create_vehicle", vehicle_args("Second", "BA-222BB"), &state).unwrap();
        let vehicles = dispatch_sync("get_vehicles", json!({}), &state).unwrap();
        assert_eq!(vehicles.as_array().unwrap().len(), 2);

        dispatch_sync("restore_backup", json!({ "filename": filename }), &state).unwrap();

        let vehicles = dispatch_sync("get_vehicles", json!({}), &state).unwrap();
        assert_eq!(vehicles.as_array().unwrap().len(), 1);
        assert_eq!(vehicles[0]["name"], "Original");
    }

    /// The argument names are a contract with `src/lib/api.ts`: a mismatch
    /// compiles cleanly in both languages and only shows up at runtime.
    ///
    /// This payload deliberately OMITS `roundTrip` -- unlike the live
    /// `api.ts::saveTripRoute`, which always sends it (Task 20). That
    /// omission is the point: it pins the backward-compatibility guarantee
    /// that `#[serde(default)] round_trip: bool` exists to give, the same
    /// way an older client (or a caller that predates this field) still
    /// parses and stores `false`. See `save_trip_route_without_round_trip_field_stores_false`
    /// below for the same guarantee pinned explicitly against `get_trip_route`.
    #[test]
    fn route_map_commands_round_trip_with_frontend_argument_names() {
        let state = test_state();
        let vehicle =
            crate::models::Vehicle::new_ice("V".into(), "BA-1".into(), 50.0, 6.5, 0.0);
        state.db.create_vehicle(&vehicle).unwrap();
        let mut trip = crate::models::Trip::test_ice_trip(
            chrono::NaiveDate::from_ymd_opt(2026, 3, 1).unwrap(),
            120.0,
            None,
            true,
        );
        trip.vehicle_id = vehicle.id;
        state.db.create_trip(&state.db.with_places_for_test(&trip)).unwrap();
        let trip_id = trip.id.to_string();

        dispatch_sync(
            "save_trip_route",
            json!({
                "tripId": trip_id,
                "waypoints": [{ "lat": 48.935, "lon": 20.553, "name": "Domov", "nodeIdx": 0 }],
                "polyline": "_p~iF~ps|U",
                "dryRun": false,
                "roadKm": 118.4,
                "mode": "loop",
            }),
            &state,
        )
        .unwrap();

        let loaded = dispatch_sync("get_trip_route", json!({ "tripId": trip_id }), &state).unwrap();
        assert_eq!(loaded["tripId"], trip_id);
        assert_eq!(loaded["roadKm"], 118.4);
        assert!(
            !loaded["coordinates"].as_array().unwrap().is_empty(),
            "the map must arrive decoded and ready to draw: {loaded}"
        );

        dispatch_sync("delete_trip_route", json!({ "tripId": trip_id }), &state).unwrap();
        assert!(dispatch_sync("get_trip_route", json!({ "tripId": trip_id }), &state)
            .unwrap()
            .is_null());
    }

    #[test]
    fn save_trip_route_over_rpc_stores_the_provider_and_get_returns_it() {
        let state = test_state();
        let trip_id = seed_trip_for_route(&state);
        dispatch_sync(
            "save_trip_route",
            json!({
                "tripId": trip_id,
                "waypoints": [
                    { "lat": 48.935, "lon": 20.553, "name": "A" },
                    { "lat": 48.145, "lon": 17.127, "name": "B" }
                ],
                "polyline": "_p~iF~ps|U",
                "dryRun": false,
                "roadKm": 356.9,
                "mode": "direct",
                "provider": "osrm",
            }),
            &state,
        )
        .unwrap();
        let loaded = dispatch_sync("get_trip_route", json!({ "tripId": trip_id }), &state).unwrap();
        assert_eq!(loaded["provider"], "osrm");
    }

    #[test]
    fn save_trip_route_without_dry_run_is_refused() {
        // dryRun has no default: a client that forgets it must not write the
        // trip's km by accident (task 87).
        let state = test_state();
        let trip_id = seed_trip_for_route(&state);
        let err = dispatch_sync(
            "save_trip_route",
            json!({
                "tripId": trip_id,
                "waypoints": [{ "lat": 48.935, "lon": 20.553, "name": "Domov", "nodeIdx": 0 }],
                "polyline": "_p~iF~ps|U",
                "roadKm": 118.4,
                "mode": "loop",
            }),
            &state,
        )
        .unwrap_err();
        assert!(err.to_string().contains("dryRun"), "{err}");
        assert!(dispatch_sync("get_trip_route", json!({ "tripId": trip_id }), &state)
            .unwrap()
            .is_null());
    }

    #[test]
    fn save_trip_route_over_rpc_rejects_an_unknown_provider() {
        let state = test_state();
        let trip_id = seed_trip_for_route(&state);
        let err = dispatch_sync(
            "save_trip_route",
            json!({
                "tripId": trip_id,
                "waypoints": [{ "lat": 48.935, "lon": 20.553, "name": "A" }],
                "polyline": "_p~iF~ps|U",
                "dryRun": false,
                "roadKm": 1.0,
                "mode": "loop",
                "provider": "google",
            }),
            &state,
        );
        assert!(err.is_err(), "an unknown provider must not be stored");
    }

    #[test]
    fn get_route_providers_offers_osrm_and_a_default_it_offers() {
        let state = test_state();
        let v = dispatch_sync("get_route_providers", json!({}), &state).unwrap();
        let available: Vec<&str> =
            v["available"].as_array().unwrap().iter().map(|x| x.as_str().unwrap()).collect();
        assert!(available.contains(&"osrm"), "OSRM needs no key: {v}");
        assert!(available.contains(&v["default"].as_str().unwrap()), "{v}");
    }

    /// A trip and vehicle to save a route against, shared by the round-trip
    /// pair below.
    fn seed_trip_for_route(state: &ServerState) -> String {
        let vehicle = crate::models::Vehicle::new_ice("V".into(), "BA-1".into(), 50.0, 6.5, 0.0);
        state.db.create_vehicle(&vehicle).unwrap();
        let mut trip = crate::models::Trip::test_ice_trip(
            chrono::NaiveDate::from_ymd_opt(2026, 3, 1).unwrap(),
            120.0,
            None,
            true,
        );
        trip.vehicle_id = vehicle.id;
        state.db.create_trip(&state.db.with_places_for_test(&trip)).unwrap();
        trip.id.to_string()
    }

    /// A payload omitting `roundTrip` (every caller before Task 20) must still
    /// parse and store `false` -- `#[serde(default)] round_trip: bool` is the
    /// backward-compatibility guarantee. Paired with the test below that sends
    /// `roundTrip: true`: alone, this test would pass even if the dispatcher
    /// hardcoded `false` regardless of input.
    #[test]
    fn save_trip_route_without_round_trip_field_stores_false() {
        let state = test_state();
        let trip_id = seed_trip_for_route(&state);

        dispatch_sync(
            "save_trip_route",
            json!({
                "tripId": trip_id,
                "waypoints": [
                    { "lat": 48.1486, "lon": 17.1077, "name": "Bratislava" },
                    { "lat": 48.9444, "lon": 20.5675, "name": "Spišská" },
                ],
                "polyline": "_p~iF~ps|U",
                "dryRun": false,
                "roadKm": 400.0,
                "mode": "direct",
            }),
            &state,
        )
        .unwrap();

        let loaded = dispatch_sync("get_trip_route", json!({ "tripId": trip_id }), &state).unwrap();
        assert_eq!(
            loaded["roundTrip"], false,
            "a payload omitting roundTrip must store false, got: {loaded}"
        );
    }

    /// The other half of the pair above: an explicit `roundTrip: true` on a
    /// direct route must be threaded through and stored, not just defaulted.
    #[test]
    fn save_trip_route_with_round_trip_true_stores_true() {
        let state = test_state();
        let trip_id = seed_trip_for_route(&state);

        dispatch_sync(
            "save_trip_route",
            json!({
                "tripId": trip_id,
                "waypoints": [
                    { "lat": 48.1486, "lon": 17.1077, "name": "Bratislava" },
                    { "lat": 48.9444, "lon": 20.5675, "name": "Spišská" },
                    { "lat": 48.1486, "lon": 17.1077, "name": "Bratislava" },
                ],
                "polyline": "_p~iF~ps|U",
                "dryRun": false,
                "roadKm": 400.0,
                "mode": "direct",
                "roundTrip": true,
            }),
            &state,
        )
        .unwrap();

        let loaded = dispatch_sync("get_trip_route", json!({ "tripId": trip_id }), &state).unwrap();
        assert_eq!(
            loaded["roundTrip"], true,
            "an explicit roundTrip: true must be stored, got: {loaded}"
        );
    }

    /// start_route_for_trip must be routed here (the book's endpoints come
    /// from a database lookup, not a geocode, so it awaits nothing) and must
    /// take `tripId`, the name `src/lib/api.ts` sends. A missing id fails
    /// during parsing, so this pins the name without touching the database.
    #[test]
    fn start_route_for_trip_over_rpc_takes_trip_id() {
        let state = test_state();
        let err = dispatch_sync("start_route_for_trip", json!({}), &state).unwrap_err();
        assert!(err.contains("tripId"), "got: {err}");
    }

    /// A same-place row is planned entirely offline: no endpoint is geocoded,
    /// so this exercises the real command through the dispatcher without a
    /// stub or a network call.
    #[test]
    fn start_route_for_trip_plans_a_loop_without_geocoding() {
        let state = test_state();
        let vehicle = crate::models::Vehicle::new_ice("V".into(), "BA-1".into(), 50.0, 6.5, 0.0);
        state.db.create_vehicle(&vehicle).unwrap();
        let trip = crate::db_tests::seed_trip_between(&state.db, &vehicle.id, "Domov", "domov ");

        let plan = dispatch_sync(
            "start_route_for_trip",
            json!({ "tripId": trip.id.to_string() }),
            &state,
        )
        .unwrap();

        assert_eq!(plan["mode"], "loop");
        // Both names fold to one place, and the endpoint is that place, read
        // from the book (the test helper places it).
        assert_eq!(plan["origin"]["name"], "Domov", "got: {plan}");
        assert_eq!(plan["origin"]["id"], plan["destination"]["id"], "got: {plan}");
    }

    #[test]
    fn restore_backup_fails_in_read_only_mode() {
        let state = test_state();
        state.app_state.enable_read_only("Test read-only");
        let result = dispatch_sync("restore_backup", json!({ "filename": "x.db" }), &state);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("režime len na čítanie"));
    }

    /// With versioned ghcr tags as the deployment unit, "which image am I running"
    /// is the question the settings page most needs to answer.
    #[test]
    fn get_app_version_reports_the_crate_version() {
        let state = test_state();
        let v = dispatch_sync("get_app_version", json!({}), &state).unwrap();
        assert_eq!(v.as_str().unwrap(), env!("CARGO_PKG_VERSION"));
        assert!(!v.as_str().unwrap().is_empty());
    }

    // ------------------------------------------------------------------
    // recalculate_odometers (Task 3): the controller's override removed the
    // `api.ts` wrapper, so this dispatcher arm is the command's only
    // reachable path in this repo. Nothing else exercises it.
    // ------------------------------------------------------------------

    /// Same shape as `seed_trip_for_route`: one vehicle (initial odometer
    /// 0.0), one trip whose stored odometer (10000.0, from
    /// `Trip::test_ice_trip`) does not match the running total (0.0 + 120.0
    /// km), so a dry run always has something to report.
    fn seed_vehicle_id_with_one_trip(state: &ServerState) -> String {
        let vehicle = crate::models::Vehicle::new_ice("V".into(), "BA-1".into(), 50.0, 6.5, 0.0);
        state.db.create_vehicle(&vehicle).unwrap();
        let mut trip = crate::models::Trip::test_ice_trip(
            chrono::NaiveDate::from_ymd_opt(2026, 3, 1).unwrap(),
            120.0,
            None,
            true,
        );
        trip.vehicle_id = vehicle.id;
        state.db.create_trip(&state.db.with_places_for_test(&trip)).unwrap();
        vehicle.id.to_string()
    }

    /// Pins the wire contract: a JSON array whose objects carry the
    /// camelCase keys `tripId`, `tripNumber`, `oldOdometer`, `newOdometer` --
    /// the fields `api.ts` would need if it ever called this. A typo in the
    /// command string, a wrong field in `Args`, or a serde rename mismatch
    /// on `Vec<OdometerChange>` would be caught by nothing else in this repo.
    #[test]
    fn recalculate_odometers_over_rpc_returns_camelcase_changes() {
        let state = test_state();
        let vehicle_id = seed_vehicle_id_with_one_trip(&state);

        let result = dispatch_sync(
            "recalculate_odometers",
            json!({ "vehicleId": vehicle_id, "year": 2026, "dryRun": true }),
            &state,
        )
        .unwrap();

        let changes = result.as_array().expect("must return a JSON array");
        assert!(
            !changes.is_empty(),
            "the seeded trip's stored odometer does not match the running \
             total, so a dry run must propose at least one change: {result}"
        );
        let change = &changes[0];
        assert!(change.get("tripId").is_some(), "got: {change}");
        assert!(change.get("tripNumber").is_some(), "got: {change}");
        assert!(change.get("oldOdometer").is_some(), "got: {change}");
        assert!(change.get("newOdometer").is_some(), "got: {change}");

        // Presence alone lets every field serialize to null and still pass:
        // `Value::get` returns `Some(Value::Null)` for a present-but-null key.
        // The fixture's numbers are deterministic -- one trip, so trip number
        // 1; initial odometer 0.0 plus the trip's 120.0 km gives a running
        // total of 120.0 against the stored 10000.0 from `test_ice_trip`.
        assert_eq!(change["tripNumber"], 1, "got: {change}");
        assert_eq!(change["oldOdometer"], 10000.0, "got: {change}");
        assert_eq!(change["newOdometer"], 120.0, "got: {change}");
    }

    /// `Args::dry_run` has no `#[serde(default)]`, so an omitted `dryRun`
    /// must fail closed rather than silently defaulting to a write -- the
    /// right behaviour on a write command. Pins it so nobody adds a default
    /// later without noticing.
    #[test]
    fn recalculate_odometers_over_rpc_requires_dry_run_field() {
        let state = test_state();
        let vehicle_id = seed_vehicle_id_with_one_trip(&state);

        let result = dispatch_sync(
            "recalculate_odometers",
            json!({ "vehicleId": vehicle_id, "year": 2026 }),
            &state,
        );
        assert!(
            result.is_err(),
            "an omitted dryRun must be refused, not defaulted, on a write command"
        );
    }

    /// Task 90: the Fuelio overwrite writes trips, so an omitted `dryRun`
    /// must fail closed too.
    #[test]
    fn apply_fuelio_to_trip_over_rpc_requires_dry_run_field() {
        let state = test_state();
        let result = dispatch_sync(
            "apply_fuelio_to_trip",
            json!({
                "tripId": "x",
                "driveIds": ["1"],
                "fields": { "start": true, "end": false, "distance": false, "route": false }
            }),
            &state,
        );
        let err = result.unwrap_err();
        assert!(err.contains("dryRun") || err.contains("dry_run"), "got: {err}");
    }

    /// Task 90: a `<DATA_DIR>/fuelio` folder alone does not set Fuelio up.
    /// Only the DROPBOX_* secrets do, so without them the commands refuse.
    #[test]
    fn fuelio_commands_over_rpc_are_refused_without_dropbox() {
        if fuelio_configured() {
            return; // a developer shell with real DROPBOX_* secrets
        }
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join(crate::fuelio::FOLDER_NAME)).unwrap();
        let state = ServerState { app_dir: dir.path().to_path_buf(), ..test_state() };
        let available = dispatch_sync("is_fuelio_available", json!({}), &state).unwrap();
        assert_eq!(available, json!(false));
        let err = dispatch_sync(
            "get_fuelio_crosscheck",
            json!({ "vehicleId": "x", "year": 2026 }),
            &state,
        )
        .unwrap_err();
        assert!(err.contains("Dropbox is not configured"), "got: {err}");
        let err = dispatch_sync(
            "set_fuelio_drives_ignored",
            json!({ "vehicleId": "x", "driveIds": ["1"], "ignored": true }),
            &state,
        )
        .unwrap_err();
        assert!(err.contains("Dropbox is not configured"), "got: {err}");
    }

    #[test]
    fn add_fuelio_trip_over_rpc_requires_dry_run_field() {
        let state = test_state();
        // Task 93: each end is a place id or a new name; both are optional
        // keys, so only `dryRun` can fail the parse here.
        let result = dispatch_sync(
            "add_fuelio_trip",
            json!({
                "vehicleId": "x", "driveIds": ["1"], "originPlaceId": "a",
                "newDestinationName": "Chata", "purpose": "", "withRoute": true
            }),
            &state,
        );
        let err = result.unwrap_err();
        assert!(err.contains("dryRun") || err.contains("dry_run"), "got: {err}");
    }

    /// Task 93: the manual phone flow needs the nearby places without Fuelio.
    #[test]
    fn get_places_near_over_rpc_works_without_dropbox() {
        let state = test_state();
        let v = dispatch_sync("get_places_near", json!({ "lat": 48.1, "lon": 17.1 }), &state)
            .unwrap();
        assert_eq!(v, json!({ "places": [], "preselectId": null }));
        let err = dispatch_sync("get_places_near", json!({ "lat": 48.1 }), &state).unwrap_err();
        assert!(err.contains("lon"), "got: {err}");
    }

    /// Task 93: the origin default of the manual phone flow, camelCase both ways.
    #[test]
    fn get_manual_trip_start_over_rpc_takes_camel_case_args() {
        let state = test_state();
        let v = dispatch_sync(
            "get_manual_trip_start",
            json!({ "endDatetime": "2026-11-05T12:00", "durationMin": 51 }),
            &state,
        )
        .unwrap();
        assert_eq!(v, json!("2026-11-05T11:09"));
        let err = dispatch_sync("get_manual_trip_start", json!({ "endDatetime": "2026-11-05T12:00" }), &state)
            .unwrap_err();
        assert!(err.contains("durationMin"), "got: {err}");
    }

    #[test]
    fn get_manual_trip_defaults_over_rpc_takes_camel_case_args() {
        let state = test_state();
        let v = dispatch_sync(
            "get_manual_trip_defaults",
            json!({ "vehicleId": "x", "endDatetime": "2026-11-05T15:30" }),
            &state,
        )
        .unwrap();
        assert_eq!(v, json!({ "originPlaceId": null }));
        let err = dispatch_sync("get_manual_trip_defaults", json!({ "vehicleId": "x" }), &state)
            .unwrap_err();
        assert!(err.contains("endDatetime"), "got: {err}");
    }

    /// Task 94: the phone route save takes camelCase args.
    #[test]
    fn save_manual_trip_route_over_rpc_takes_camel_case_args() {
        let state = test_state();
        let err = dispatch_sync(
            "save_manual_trip_route",
            json!({ "tripId": uuid::Uuid::new_v4().to_string(), "polyline": "p", "roadKm": 1.0, "provider": "osrm" }),
            &state,
        )
        .unwrap_err();
        assert!(err.contains("Trip not found"), "got: {err}");
        let err = dispatch_sync("save_manual_trip_route", json!({ "tripId": "x", "polyline": "p" }), &state)
            .unwrap_err();
        assert!(err.contains("roadKm"), "got: {err}");
    }

    // ------------------------------------------------------------------
    // update_trip_cascade / create_trip_cascade / delete_trip_cascade
    // (Task 4): the three arms that expose Task 3's cascade planner over
    // RPC. `dryRun` is required, never defaulted -- a missing field must
    // fail closed on a command that writes the legal odometer chain.
    // ------------------------------------------------------------------

    /// One vehicle (`initialOdometer` 50000) with two chained 2026 trips: 50
    /// km ending at 50050 on 2026-03-01T00:00:00, then 70 km ending at 50120
    /// on 2026-03-02T00:00:00. Returns the state, the vehicle id and the
    /// FIRST trip's id -- the anchor the cascade tests edit or delete.
    ///
    /// The first trip's `startDatetime` is pinned to exactly what the
    /// `update_trip_cascade` test submits, so the edit is not mistaken for a
    /// re-date (which would zero out the cascade). The second trip's date is
    /// picked to fall after what the `create_trip_cascade` test inserts, so
    /// the new row lands between them rather than after both.
    fn seed_two_trip_chain() -> (ServerState, String, String) {
        let state = test_state();
        let vehicle =
            crate::models::Vehicle::new_ice("V".into(), "BA-1".into(), 50.0, 6.5, 50000.0);
        state.db.create_vehicle(&vehicle).unwrap();

        let mut trip1 = crate::models::Trip::test_ice_trip(
            chrono::NaiveDate::from_ymd_opt(2026, 3, 1).unwrap(),
            50.0,
            None,
            false,
        );
        trip1.vehicle_id = vehicle.id;
        trip1.odometer = 50050.0;
        state.db.create_trip(&state.db.with_places_for_test(&trip1)).unwrap();

        let mut trip2 = crate::models::Trip::test_ice_trip(
            chrono::NaiveDate::from_ymd_opt(2026, 3, 2).unwrap(),
            70.0,
            None,
            false,
        );
        trip2.vehicle_id = vehicle.id;
        trip2.odometer = 50120.0;
        state.db.create_trip(&state.db.with_places_for_test(&trip2)).unwrap();

        (state, vehicle.id.to_string(), trip1.id.to_string())
    }

    /// The modal reads `deltaFromDistance` and `deltaFromRepair` by name. A
    /// snake_case response would render an empty explanation.
    #[test]
    fn update_trip_cascade_over_rpc_returns_a_camelcase_plan() {
        let (state, vehicle_id, trip_id) = seed_two_trip_chain();

        let v = dispatch_sync(
            "update_trip_cascade",
            json!({
                "id": trip_id,
                "startDatetime": "2026-03-01T00:00:00",
                "endDatetime": "2026-03-01T00:00:00",
                "originPlaceId": state.db.ensure_place_for_test("A").to_string(),
                "destinationPlaceId": state.db.ensure_place_for_test("B").to_string(),
                "distanceKm": 60.0,
                "odometer": 50050.0,
                "purpose": "work",
                "dryRun": true
            }),
            &state,
        )
        .unwrap();

        assert_eq!(v["plan"]["delta"], 10.0, "got: {v}");
        assert_eq!(v["plan"]["deltaFromDistance"], 10.0, "got: {v}");
        assert_eq!(v["plan"]["deltaFromRepair"], 0.0, "got: {v}");
        assert_eq!(v["plan"]["yearEndOdometerMoved"], true, "got: {v}");
        assert_eq!(v["plan"]["changes"][0]["newOdometer"], 50130.0, "got: {v}");
        assert!(v["trip"].is_null(), "a dry run saves nothing: {v}");
        let _ = vehicle_id;
    }

    /// The backend derives the odometer from the anchor. An `odometer` field
    /// in the args would let the browser overrule the book (ADR-008).
    #[test]
    fn create_trip_cascade_over_rpc_takes_no_odometer() {
        let (state, vehicle_id, _trip_id) = seed_two_trip_chain();

        let v = dispatch_sync(
            "create_trip_cascade",
            json!({
                "vehicleId": vehicle_id,
                "startDatetime": "2026-03-01T12:00:00",
                "endDatetime": "2026-03-01T13:00:00",
                "originPlaceId": state.db.ensure_place_for_test("B").to_string(),
                "destinationPlaceId": state.db.ensure_place_for_test("C").to_string(),
                "distanceKm": 25.0,
                "purpose": "work",
                "dryRun": true
            }),
            &state,
        )
        .unwrap();

        assert_eq!(v["plan"]["newOdometer"], 50075.0, "got: {v}");
        assert_eq!(v["plan"]["delta"], 25.0, "got: {v}");
        assert_eq!(v["plan"]["deltaFromRepair"], 0.0, "got: {v}");
    }

    #[test]
    fn delete_trip_cascade_over_rpc_returns_a_plan() {
        let (state, _vehicle_id, trip_id) = seed_two_trip_chain();

        let v = dispatch_sync(
            "delete_trip_cascade",
            json!({ "id": trip_id, "dryRun": true }),
            &state,
        )
        .unwrap();

        assert_eq!(v["delta"], -50.0, "got: {v}");
        assert_eq!(v["changes"][0]["newOdometer"], 50070.0, "got: {v}");
    }

    /// Defaulting `dryRun` to `false` would make a missing field write the
    /// book. `Args::dry_run` has no `#[serde(default)]`.
    #[test]
    fn update_trip_cascade_over_rpc_requires_the_dry_run_field() {
        let (state, _vehicle_id, trip_id) = seed_two_trip_chain();

        let result = dispatch_sync(
            "update_trip_cascade",
            json!({
                "id": trip_id,
                "startDatetime": "2026-03-01T00:00:00",
                "endDatetime": "2026-03-01T00:00:00",
                "originPlaceId": state.db.ensure_place_for_test("A").to_string(),
                "destinationPlaceId": state.db.ensure_place_for_test("B").to_string(),
                "distanceKm": 60.0,
                "odometer": 50050.0,
                "purpose": "work"
            }),
            &state,
        );

        assert!(
            result.is_err(),
            "an omitted dryRun must be refused, not defaulted, on a write command"
        );
    }
}
