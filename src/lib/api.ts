// API wrapper for backend commands

import { apiCall } from './api-adapter';
import type { Vehicle, Trip, Route, Settings, TripStats, BackupInfo, BackupType, CleanupPreview, CleanupResult, BackupRetention, TripGridData, ExportLabels, ExportFile, PreviewResult, VehicleType, TripForAssignment, DatePrefillMode, InferredTripTime, CopiedTripDefaults, HaSettings, SecretField, PaperlessSettings, PaperlessCustomFieldInfo, PaperlessInvoiceRow, GeneratedRoute, RouteMap, Place, GeocodeCandidate, PlaceSource, Waypoint, RouteStart, InsertPoint, LegInsertPoint, RoundTripRoutes, RouteProviderKind, RouteProvidersInfo, CascadePlan, CascadeResult, DistanceWriteback, FuelioReport, FuelioTrack, FuelioFields, FuelioApply, FuelioSyncReport, FuelioAddPreview, FuelioAdd, FuelioAddEnd, NearbyPlaces, ManualTripEstimate, ManualTripDefaults } from './types';

// Vehicle commands
export async function getVehicles(): Promise<Vehicle[]> {
	return await apiCall('get_vehicles');
}

export async function getActiveVehicle(): Promise<Vehicle | null> {
	return await apiCall('get_active_vehicle');
}

export async function createVehicle(
	name: string,
	licensePlate: string,
	initialOdometer: number,
	vehicleType: VehicleType = 'Ice',
	tankSizeLiters?: number | null,
	tpConsumption?: number | null,
	batteryCapacityKwh?: number | null,
	baselineConsumptionKwh?: number | null,
	initialBatteryPercent?: number | null,
	vin?: string | null,
	driverName?: string | null
): Promise<Vehicle> {
	return await apiCall('create_vehicle', {
		name,
		licensePlate,
		initialOdometer,
		vehicleType,
		tankSizeLiters,
		tpConsumption,
		batteryCapacityKwh,
		baselineConsumptionKwh,
		initialBatteryPercent,
		vin,
		driverName
	});
}

export async function updateVehicle(vehicle: Vehicle): Promise<void> {
	return await apiCall('update_vehicle', { vehicle });
}

export async function deleteVehicle(id: string): Promise<void> {
	return await apiCall('delete_vehicle', { id });
}

export async function setActiveVehicle(id: string): Promise<void> {
	return await apiCall('set_active_vehicle', { id });
}

// Trip commands
export async function getTrips(vehicleId: string): Promise<Trip[]> {
	return await apiCall('get_trips', { vehicleId });
}

export async function getTripsForYear(vehicleId: string, year: number): Promise<Trip[]> {
	return await apiCall('get_trips_for_year', { vehicleId, year });
}

export async function getYearsWithTrips(vehicleId: string): Promise<number[]> {
	return await apiCall('get_years_with_trips', { vehicleId });
}

export async function getTripGridData(vehicleId: string, year: number): Promise<TripGridData> {
	return await apiCall('get_trip_grid_data', { vehicleId, year });
}

export async function calculateMagicFillLiters(
	vehicleId: string,
	year: number,
	currentTripKm: number,
	editingTripId?: string | null
): Promise<number> {
	return await apiCall('calculate_magic_fill_liters', { vehicleId, year, currentTripKm, editingTripId });
}

// The plain `create_trip`, `update_trip` and `delete_trip` commands have no
// wrapper here on purpose (task 81, M3). They write exactly what they are
// given, with no cascade and no confirmation, so a wrapper in this module
// invites a component to save a trip the way the cascade was built to stop.
// The commands themselves stay on the RPC dispatcher: the task 79 correction
// procedure depends on `update_trip` writing a row verbatim.

/**
 * Save a trip and move the odometer of every later row of the same year.
 *
 * With `dryRun: true` nothing is written and the returned plan is what fills
 * the confirmation modal. Call it again with `dryRun: false` to apply. The
 * apply recomputes from the stored book, so the two calls can disagree if the
 * book moved in between -- which is the point.
 */
export async function updateTripCascade(
	id: string,
	startDatetime: string, // Full ISO datetime "YYYY-MM-DDTHH:MM"
	endDatetime: string,   // Full ISO datetime "YYYY-MM-DDTHH:MM"
	originPlaceId: string,
	destinationPlaceId: string,
	distanceKm: number,
	odometer: number,
	purpose: string,
	// Fuel fields (ICE + PHEV)
	fuelLiters: number | null | undefined,
	fuelCostEur: number | null | undefined,
	fullTank: boolean | null | undefined,
	// Energy fields (BEV + PHEV)
	energyKwh: number | null | undefined,
	energyCostEur: number | null | undefined,
	fullCharge: boolean | null | undefined,
	socOverridePercent: number | null | undefined,
	// Other
	otherCostsEur: number | null | undefined,
	otherCostsNote: string | null | undefined,
	dryRun: boolean
): Promise<CascadeResult> {
	return await apiCall('update_trip_cascade', {
		id,
		startDatetime,
		endDatetime,
		originPlaceId,
		destinationPlaceId,
		distanceKm,
		odometer,
		purpose,
		fuelLiters,
		fuelCostEur,
		fullTank,
		energyKwh,
		energyCostEur,
		fullCharge,
		socOverridePercent,
		otherCostsEur,
		otherCostsNote,
		dryRun
	});
}

/**
 * Sync a SAVED map's distance onto its trip (task 87). The backend reads the
 * road km from the saved map, so none crosses the wire.
 *
 * Call it twice: `dryRun: true` fills the confirmation modal and writes
 * nothing, then `dryRun: false` writes. The commit plans again from the
 * stored book rather than replaying the dry run's numbers.
 */
export async function applySavedRouteDistance(
	tripId: string,
	dryRun: boolean
): Promise<DistanceWriteback> {
	return await apiCall('apply_saved_route_distance', { tripId, dryRun });
}

/**
 * Create a trip and move the odometer of every later row of the same year.
 * The backend derives the new row's odometer from the chain, so this takes
 * no `odometer` parameter -- passing one would let the browser overrule the
 * book.
 *
 * With `dryRun: true` nothing is written and the returned plan is what fills
 * the confirmation modal.
 */
export async function createTripCascade(
	vehicleId: string,
	startDatetime: string, // Full ISO datetime "YYYY-MM-DDTHH:MM"
	endDatetime: string,   // Full ISO datetime "YYYY-MM-DDTHH:MM"
	originPlaceId: string,
	destinationPlaceId: string,
	distanceKm: number,
	purpose: string,
	// Fuel fields (ICE + PHEV)
	fuelLiters: number | null | undefined,
	fuelCost: number | null | undefined,
	fullTank: boolean | null | undefined,
	// Energy fields (BEV + PHEV)
	energyKwh: number | null | undefined,
	energyCostEur: number | null | undefined,
	fullCharge: boolean | null | undefined,
	socOverridePercent: number | null | undefined,
	// Other
	otherCosts: number | null | undefined,
	otherCostsNote: string | null | undefined,
	dryRun: boolean
): Promise<CascadeResult> {
	return await apiCall('create_trip_cascade', {
		vehicleId,
		startDatetime,
		endDatetime,
		originPlaceId,
		destinationPlaceId,
		distanceKm,
		purpose,
		fuelLiters,
		fuelCost,
		fullTank,
		energyKwh,
		energyCostEur,
		fullCharge,
		socOverridePercent,
		otherCosts,
		otherCostsNote,
		dryRun
	});
}

/**
 * Remove a trip and close the gap it leaves in the odometer chain.
 * With `dryRun: true` nothing is deleted and the returned plan is what fills
 * the confirmation modal.
 */
export async function deleteTripCascade(id: string, dryRun: boolean): Promise<CascadePlan> {
	return await apiCall('delete_trip_cascade', { id, dryRun });
}

// Route commands
export async function getRoutes(vehicleId: string): Promise<Route[]> {
	return await apiCall('get_routes', { vehicleId });
}

// Purpose suggestions (across all years)
export async function getPurposes(vehicleId: string): Promise<string[]> {
	return await apiCall('get_purposes', { vehicleId });
}

// Settings commands
export async function getSettings(): Promise<Settings | null> {
	return await apiCall('get_settings');
}

export async function saveSettings(
	companyName: string,
	companyIco: string,
	bufferTripPurpose: string
): Promise<Settings> {
	return await apiCall('save_settings', {
		companyName,
		companyIco,
		bufferTripPurpose
	});
}

// Trip statistics
export async function calculateTripStats(vehicleId: string, year: number): Promise<TripStats> {
	return await apiCall('calculate_trip_stats', { vehicleId, year });
}

// Backup commands
export async function createBackup(): Promise<BackupInfo> {
	return await apiCall('create_backup');
}

export async function listBackups(): Promise<BackupInfo[]> {
	return await apiCall('list_backups');
}

export async function getBackupInfo(filename: string): Promise<BackupInfo> {
	return await apiCall('get_backup_info', { filename });
}

export async function restoreBackup(filename: string): Promise<void> {
	return await apiCall('restore_backup', { filename });
}

export async function deleteBackup(filename: string): Promise<void> {
	return await apiCall('delete_backup', { filename });
}

export async function createBackupWithType(
	backupType: BackupType,
	updateVersion: string | null
): Promise<BackupInfo> {
	return await apiCall('create_backup_with_type', { backupType, updateVersion });
}

export async function getCleanupPreview(keepCount: number): Promise<CleanupPreview> {
	return await apiCall('get_cleanup_preview', { keepCount });
}

export async function cleanupPreUpdateBackups(keepCount: number): Promise<CleanupResult> {
	return await apiCall('cleanup_pre_update_backups', { keepCount });
}

export async function getBackupRetention(): Promise<BackupRetention | null> {
	return await apiCall('get_backup_retention');
}

export async function setBackupRetention(retention: BackupRetention): Promise<void> {
	return await apiCall('set_backup_retention', { retention });
}

// Export - returns HTML string (used in server/browser mode)
export async function exportHtml(
	vehicleId: string,
	year: number,
	labels: ExportLabels,
	hiddenColumns: string[],
	sortDirection: string
): Promise<string> {
	return await apiCall('export_html', { vehicleId, year, labels, hiddenColumns, sortDirection });
}

// Export - returns the xlsx file as base64 with its file name
export async function exportXlsx(
	vehicleId: string,
	year: number,
	labels: ExportLabels,
	hiddenColumns: string[],
	sortDirection: string
): Promise<ExportFile> {
	return await apiCall('export_xlsx', { vehicleId, year, labels, hiddenColumns, sortDirection });
}

// Live Preview
export async function previewTripCalculation(
	vehicleId: string,
	year: number,
	distanceKm: number,
	fuelLiters: number | null,
	fullTank: boolean,
	insertAtTripId: string | null,
	editingTripId: string | null
): Promise<PreviewResult> {
	return await apiCall('preview_trip_calculation', {
		vehicleId,
		year,
		distanceKm,
		fuelLiters,
		fullTank,
		insertAtTripId,
		editingTripId
	});
}

// Theme (type is defined in constants.ts)
import type { ThemeMode } from '$lib/constants';
export type { ThemeMode };

export async function getThemePreference(): Promise<ThemeMode> {
	return apiCall<string>('get_theme_preference') as Promise<ThemeMode>;
}

export async function setThemePreference(theme: ThemeMode): Promise<void> {
	return apiCall('set_theme_preference', { theme });
}

// App version (works in desktop and web/server mode)
export async function getAppVersion(): Promise<string> {
	return apiCall<string>('get_app_version');
}

// Date prefill mode settings
export async function getDatePrefillMode(): Promise<DatePrefillMode> {
	return apiCall<DatePrefillMode>('get_date_prefill_mode');
}

export async function setDatePrefillMode(mode: DatePrefillMode): Promise<void> {
	return apiCall('set_date_prefill_mode', { mode });
}

// Time inference settings
export async function getInferTripTimes(): Promise<boolean> {
	return apiCall<boolean>('get_infer_trip_times');
}

export async function setInferTripTimes(enabled: boolean): Promise<void> {
	return apiCall('set_infer_trip_times', { enabled });
}

// Datetime picker button in the trip editor (default ON)
export async function getShowDatetimePicker(): Promise<boolean> {
	return apiCall<boolean>('get_show_datetime_picker');
}

export async function setShowDatetimePicker(enabled: boolean): Promise<void> {
	return apiCall('set_show_datetime_picker', { enabled });
}

// Export always ascending with all columns, ignoring the grid view (default OFF)
export async function getExportNormalized(): Promise<boolean> {
	return apiCall<boolean>('get_export_normalized');
}

export async function setExportNormalized(enabled: boolean): Promise<void> {
	return apiCall('set_export_normalized', { enabled });
}

// Home Assistant settings — shape lives in types.ts (HaSettings) so the page and
// the API wrapper can't drift apart.
export async function getHaSettings(): Promise<HaSettings> {
	return apiCall<HaSettings>('get_ha_settings');
}

export async function saveHaSettings(url: string | null, token: string | null): Promise<void> {
	return apiCall('save_ha_settings', { url, token });
}

/**
 * Reveal a configured secret for display.
 *
 * The backend demands the PIN from KNIHA_JAZD_REVEAL_PIN on every reveal — there
 * is no trusted local path any more. Throws with the backend's message on a
 * wrong/absent PIN or while locked out.
 */
export async function revealSecret(field: SecretField, pin?: string): Promise<string> {
	return apiCall<string>('reveal_secret', { field, pin: pin ?? '' });
}

// Test HA connection from backend (avoids CORS issues)
export async function testHaConnection(): Promise<boolean> {
	return apiCall<boolean>('test_ha_connection');
}

// Fetch ODO value from HA for a specific sensor
export async function fetchHaOdo(sensorId: string): Promise<number | null> {
	return apiCall<number | null>('fetch_ha_odo', { sensorId });
}

export interface AppModeInfo {
	mode: string;
	isReadOnly: boolean;
	readOnlyReason: string | null;
}

export async function getAppMode(): Promise<AppModeInfo> {
	return apiCall<AppModeInfo>('get_app_mode');
}

// Time inference
export async function getInferredTripTimeForRoute(
	vehicleId: string, originPlaceId: string, destinationPlaceId: string, rowDate: string
): Promise<InferredTripTime | null> {
	return await apiCall('get_inferred_trip_time_for_route', {
		vehicleId, originPlaceId, destinationPlaceId, rowDate,
	});
}

export async function getCopiedTripDefaults(
	tripId: string, year: number, reversed = false
): Promise<CopiedTripDefaults> {
	return await apiCall('get_copied_trip_defaults', { tripId, year, reversed });
}

// Hidden columns
export async function getHiddenColumns(): Promise<string[]> {
	return apiCall<string[]>('get_hidden_columns');
}

export async function setHiddenColumns(columns: string[]): Promise<void> {
	return apiCall('set_hidden_columns', { columns });
}

// Paperless-ngx integration
export async function getPaperlessSettings(): Promise<PaperlessSettings> {
	return apiCall<PaperlessSettings>('get_paperless_settings');
}

// null = keep existing value, '' (empty string) = clear the value
export async function savePaperlessSettings(
	url: string | null,
	token: string | null,
	enabled: boolean | null = null,
	fieldNameDatetime: string | null = null,
	fieldNameLiters: string | null = null,
	fieldNameTotal: string | null = null,
): Promise<void> {
	return apiCall('save_paperless_settings', {
		url,
		token,
		enabled,
		fieldNameDatetime,
		fieldNameLiters,
		fieldNameTotal,
	});
}

export async function testPaperlessConnection(): Promise<boolean> {
	return apiCall<boolean>('test_paperless_connection');
}

/**
 * Fetch the list of all custom fields from the configured Paperless server.
 * Used by Settings UI to populate the field-name dropdowns.
 *
 * Throws if Paperless is unreachable or unauthenticated. The Settings UI
 * treats `Result.Err("not configured")` as "hide the section" rather than
 * surfacing an error toast.
 */
export async function listPaperlessCustomFields(): Promise<PaperlessCustomFieldInfo[]> {
	return apiCall<PaperlessCustomFieldInfo[]>('list_paperless_custom_fields');
}

export async function getPaperlessInvoices(vehicleId: string, year: number): Promise<PaperlessInvoiceRow[]> {
	return apiCall<PaperlessInvoiceRow[]>('get_paperless_invoices', { vehicleId, year });
}

export async function countUnlinkedPaperlessFuelInvoices(
	vehicleId: string,
	year: number,
): Promise<number> {
	return apiCall<number>('count_unlinked_paperless_fuel_invoices', { vehicleId, year });
}

export async function getTripsForPaperlessAssignment(
	docId: number,
	vehicleId: string,
	year: number,
): Promise<TripForAssignment[]> {
	return await apiCall('get_trips_for_paperless_assignment', { docId, vehicleId, year });
}

export async function assignPaperlessInvoice(
	docId: number,
	tripId: string,
	vehicleId: string,
	assignmentType: 'Fuel' | 'Other',
	mismatchOverride: boolean = false,
): Promise<void> {
	return await apiCall('assign_paperless_invoice', {
		docId, tripId, vehicleId, assignmentType, mismatchOverride,
	});
}

export async function unassignPaperlessInvoice(docId: number): Promise<void> {
	return await apiCall('unassign_paperless_invoice', { docId });
}

export async function revertPaperlessOverride(docId: number): Promise<void> {
	return await apiCall('revert_paperless_override', { docId });
}

// Route map commands (Task 70)
/** The loop starts and ends at the trip's own place (Task 91). */
/** `stops`: a fixed stop count (1 to 10); null lets the backend pick 1 to 5. */
export async function generateRoute(
	tripId: string,
	targetKm: number,
	avoid: string[] = [],
	provider: RouteProviderKind | null = null,
	stops: number | null = null
): Promise<GeneratedRoute> {
	return await apiCall('generate_route', { tripId, targetKm, avoid, provider, stops: stops ?? undefined });
}

/** Which routing services the page may offer, and the server default (Task 86). */
export async function getRouteProviders(): Promise<RouteProvidersInfo> {
	return await apiCall('get_route_providers', {});
}

/**
 * Open a trip's route map: the backend decides loop vs direct and resolves
 * both endpoints against the place book in ONE round trip. Call this instead
 * of comparing origin to destination here (ADR-008).
 */
export async function startRouteForTrip(tripId: string): Promise<RouteStart> {
	return await apiCall('start_route_for_trip', { tripId });
}

/**
 * Route an ordered waypoint list, offering alternatives where the routing
 * service can produce them. Pass `insert` to have the backend slot a
 * dragged-in point into the list first -- the returned routes' `waypoints`
 * are authoritative and should be adopted as-is.
 *
 * `roundTrip` asks the backend to append a return leg back to the route's own
 * first waypoint (Task 19) -- marshalling only, the append itself happens in
 * Rust (`route_direct_internal`).
 *
 * Returns alternatives in the routing service's own order (fastest first).
 * Never re-sort them -- that ordering is the product decision.
 */
export async function routeDirect(
	waypoints: Waypoint[],
	targetKm: number,
	insert?: InsertPoint,
	roundTrip?: boolean,
	avoid: string[] = [],
	provider: RouteProviderKind | null = null
): Promise<GeneratedRoute[]> {
	return await apiCall('route_direct', {
		waypoints,
		targetKm,
		insert: insert ?? null,
		roundTrip: roundTrip ?? false,
		avoid,
		provider
	});
}

export async function getTripRoute(tripId: string): Promise<RouteMap | null> {
	return await apiCall('get_trip_route', { tripId });
}

/**
 * Route a round trip as TWO requests, one per leg, so each leg gets its own
 * alternatives and the way home can differ from the way out.
 *
 * Send `inbound: []` on the first call after the checkbox is ticked -- the
 * backend derives the return leg from the outbound one. On every later call,
 * send the lists the previous response returned: they are authoritative, and
 * the backend re-joins their ends anyway.
 *
 * Alternatives come back in the routing service's own order (fastest first).
 * Never re-sort them (ADR-038).
 */
export async function routeRoundTrip(
	outbound: Waypoint[],
	inbound: Waypoint[],
	targetKm: number,
	insert?: LegInsertPoint,
	avoid: string[] = [],
	provider: RouteProviderKind | null = null
): Promise<RoundTripRoutes> {
	return await apiCall('route_round_trip', {
		outbound,
		inbound,
		targetKm,
		insert: insert ?? null,
		avoid,
		provider
	});
}

// coordinates, datasetVersion and durationS are intentionally not sent -- the
// backend re-derives coordinates and datasetVersion (polyline decode +
// bundled dataset version) and never persists durationS at all. Adding them
// here would be silently ignored: serde drops unknown fields by default.
//
// roundTrip is a separate parameter, not a field on GeneratedRoute: the
// backend's GeneratedRoute carries no such field (it describes geometry, not
// the request that produced it), so the checkbox state the caller is
// currently showing is the only source of truth for what to persist.
//
// Task 87: a save also writes the route's whole-km distance to the trip, in
// one transaction. `dryRun: true` plans it and writes nothing (not even the
// map); `dryRun: false` commits. No target km is sent: the stored target is
// the committed trip km.
export async function saveTripRoute(
	tripId: string,
	route: GeneratedRoute,
	roundTrip: boolean,
	avoid: string[],
	dryRun: boolean
): Promise<DistanceWriteback> {
	return await apiCall('save_trip_route', {
		tripId,
		waypoints: route.waypoints,
		polyline: route.polyline,
		roadKm: route.roadKm,
		mode: route.mode,
		roundTrip,
		avoid,
		// The service that produced this geometry, as the backend reported it.
		provider: route.provider,
		dryRun
	});
}

/**
 * Persist the chosen pair of legs as one route.
 *
 * No waypoint list, no polyline, no combined distance: the backend joins the
 * legs, concatenates the geometry and sums the distances itself (ADR-008).
 * Every value sent here is one the routing response produced.
 *
 * Task 87: the save also writes the whole-km sum of the legs to the trip, in
 * one transaction. `dryRun: true` plans it and writes nothing.
 */
export async function saveTripRoundTripRoute(
	tripId: string,
	outboundWaypoints: Waypoint[],
	inboundWaypoints: Waypoint[],
	outboundPolyline: string,
	inboundPolyline: string,
	outboundRoadKm: number,
	inboundRoadKm: number,
	avoid: string[],
	provider: RouteProviderKind | null,
	dryRun: boolean
): Promise<DistanceWriteback> {
	return await apiCall('save_trip_round_trip_route', {
		tripId,
		outboundWaypoints,
		inboundWaypoints,
		outboundPolyline,
		inboundPolyline,
		outboundRoadKm,
		inboundRoadKm,
		avoid,
		provider,
		dryRun
	});
}

export async function deleteTripRoute(tripId: string): Promise<void> {
	return await apiCall('delete_trip_route', { tripId });
}

// Place book commands (Task 75)
export async function listPlaces(): Promise<Place[]> {
	return await apiCall('list_places');
}

export async function geocodePlace(query: string): Promise<GeocodeCandidate[]> {
	return await apiCall('geocode_place', { query });
}

export async function createPlace(name: string, lat: number, lon: number, source: PlaceSource): Promise<Place> {
	return await apiCall('create_place', { name, lat, lon, source });
}

export async function renamePlace(id: string, name: string): Promise<Place> {
	return await apiCall('rename_place', { id, name });
}

export async function setPlacePosition(id: string, lat: number, lon: number, source: PlaceSource): Promise<Place> {
	return await apiCall('set_place_position', { id, lat, lon, source });
}

export async function setHomePlace(id: string | null): Promise<void> {
	return apiCall('set_home_place', { id });
}

export async function deletePlace(id: string): Promise<void> {
	return await apiCall('delete_place', { id });
}

export async function findPlace(name: string): Promise<Place | null> {
	return await apiCall('find_place', { name });
}

// Fuelio cross-check (Task 90, read-only)
/**
 * When two drives join one row, and the share of the trip km a loose match
 * needs. A null value uses the backend default.
 */
export interface FuelioMergeRules {
	maxGapMin: number | null;
	maxJumpKm: number | null;
	looseMinKmPct: number | null;
}

export async function getFuelioCrosscheck(
	vehicleId: string,
	year: number,
	merge: FuelioMergeRules,
	joins: string[] = []
): Promise<FuelioReport> {
	return await apiCall('get_fuelio_crosscheck', {
		vehicleId,
		year,
		maxGapMin: merge.maxGapMin ?? undefined,
		maxJumpKm: merge.maxJumpKm ?? undefined,
		looseMinKmPct: merge.looseMinKmPct ?? undefined,
		joins,
	});
}

/** The filters of the Fuelio page, saved on the server. A null value is an empty input. */
export interface FuelioFilters {
	minKm: number | null;
	mergeGapMin: number | null;
	mergeJumpKm: number | null;
	looseMinKmPct: number | null;
}

export async function getFuelioFilters(): Promise<FuelioFilters> {
	return await apiCall('get_fuelio_filters');
}

export async function setFuelioFilters(filters: FuelioFilters): Promise<void> {
	return await apiCall('set_fuelio_filters', { filters });
}

export async function getFuelioTrack(driveIds: string[], tripId: string | null): Promise<FuelioTrack> {
	return await apiCall('get_fuelio_track', { driveIds, tripId });
}

/** Overwrite trip fields with the GPS of its Fuelio drives. A dry run writes nothing. */
export async function applyFuelioToTrip(
	tripId: string,
	driveIds: string[],
	fields: FuelioFields,
	dryRun: boolean
): Promise<FuelioApply> {
	return await apiCall('apply_fuelio_to_trip', { tripId, driveIds, fields, dryRun });
}

/** True when the Fuelio folder exists or Dropbox is configured: the nav shows the page. */
export async function isFuelioAvailable(): Promise<boolean> {
	return await apiCall('is_fuelio_available', {});
}

/** Ignore the drives of a missing row (for example a private drive), or show them again. */
export async function setFuelioDrivesIgnored(
	vehicleId: string,
	driveIds: string[],
	ignored: boolean
): Promise<void> {
	await apiCall('set_fuelio_drives_ignored', { vehicleId, driveIds, ignored });
}

/** Copy the Fuelio drives of one year from Dropbox into the data folder. */
export async function syncFuelioDropbox(year: number): Promise<FuelioSyncReport> {
	return await apiCall('sync_fuelio_dropbox', { year });
}

/** The values and place choices for a new trip from Fuelio drives. */
export async function getFuelioAddPreview(driveIds: string[]): Promise<FuelioAddPreview> {
	return await apiCall('get_fuelio_add_preview', { driveIds });
}

/** Add a logbook trip from Fuelio drives. A dry run writes nothing. */
export async function addFuelioTrip(
	vehicleId: string,
	driveIds: string[],
	origin: FuelioAddEnd,
	destination: FuelioAddEnd,
	purpose: string,
	withRoute: boolean,
	dryRun: boolean
): Promise<FuelioAdd> {
	// Task 93: each end is an existing place id or a new place name. The
	// backend creates a new place at the GPS point, on a real run only.
	return await apiCall('add_fuelio_trip', {
		vehicleId,
		driveIds,
		originPlaceId: origin.placeId,
		destinationPlaceId: destination.placeId,
		newOriginName: origin.newPlaceName,
		newDestinationName: destination.newPlaceName,
		purpose,
		withRoute,
		dryRun
	});
}

// Mobile pages (Task 93)
/** The places near a phone GPS point, nearest first, with the preselect (backend rule). */
export async function getPlacesNear(lat: number, lon: number): Promise<NearbyPlaces> {
	return await apiCall('get_places_near', { lat, lon });
}

/** One end of a route estimate: an existing place, or a GPS point (a new place). */
export type EstimateEnd = { placeId: string } | { lat: number; lon: number };

/**
 * Task 93: the defaults of the phone manual-entry page. The backend picks the
 * origin: the destination of the last trip before endDatetime (ADR-008).
 */
export async function getManualTripDefaults(
	vehicleId: string,
	endDatetime: string
): Promise<ManualTripDefaults> {
	return await apiCall('get_manual_trip_defaults', { vehicleId, endDatetime });
}

/**
 * Route alternatives between two ends (Task 94: all of them, fastest first),
 * each with its own km and start time for a trip that ends at `endDatetime`
 * ("YYYY-MM-DDTHH:MM"). The backend computes them (ADR-008). A failed route
 * is not an error: `routes` is empty and `error` says why. `provider` null =
 * the server default.
 */
export async function getManualTripEstimate(
	origin: EstimateEnd,
	destination: EstimateEnd,
	endDatetime: string,
	provider: RouteProviderKind | null = null
): Promise<ManualTripEstimate> {
	const end = (e: EstimateEnd, prefix: 'origin' | 'destination') =>
		'placeId' in e
			? { [`${prefix}PlaceId`]: e.placeId }
			: { [`${prefix}Lat`]: e.lat, [`${prefix}Lon`]: e.lon };
	return await apiCall('get_manual_trip_estimate', {
		...end(origin, 'origin'),
		...end(destination, 'destination'),
		endDatetime,
		provider
	});
}

/**
 * Task 99: a loop of `targetKm` that starts and ends at `place`, for a manual
 * trip with the same origin and destination. The backend generates it, as on
 * /mapa: each call can give other stops. One route, with the start time for
 * `endDatetime` and the `waypoints` to save. A failed loop is not an error:
 * `routes` is empty and `error` says why.
 */
export async function getManualTripLoop(
	place: EstimateEnd,
	targetKm: number,
	endDatetime: string,
	provider: RouteProviderKind | null = null
): Promise<ManualTripEstimate> {
	return await apiCall('get_manual_trip_loop', {
		...('placeId' in place ? { placeId: place.placeId } : { lat: place.lat, lon: place.lon }),
		targetKm,
		endDatetime,
		provider
	});
}

/**
 * Task 99: the start of a manual trip that ends at `endDatetime` after a
 * drive of `durationMin` ("YYYY-MM-DDTHH:MM"). The backend computes it
 * (ADR-008).
 */
export async function getManualTripStart(endDatetime: string, durationMin: number): Promise<string> {
	return await apiCall('get_manual_trip_start', { endDatetime, durationMin });
}

/**
 * Task 94: store the route alternative the user chose as the route of a trip
 * that was just added by hand. The trip km does not change. Task 99: the
 * backend takes the mode from the trip. A direct route takes its points from
 * the trip places (`waypoints` null); a loop needs the `waypoints` of the
 * generated loop.
 */
export async function saveManualTripRoute(
	tripId: string,
	polyline: string,
	roadKm: number,
	provider: RouteProviderKind | null,
	waypoints: Waypoint[] | null = null
): Promise<void> {
	await apiCall('save_manual_trip_route', { tripId, polyline, roadKm, provider, waypoints });
}
