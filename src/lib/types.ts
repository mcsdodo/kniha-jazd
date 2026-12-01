// TypeScript interfaces matching Rust models

export type VehicleType = 'Ice' | 'Bev' | 'Phev';

// Date prefill mode for new trip entries
export const DatePrefillMode = {
	Previous: 'previous',
	Today: 'today',
} as const;
export type DatePrefillMode = (typeof DatePrefillMode)[keyof typeof DatePrefillMode];

export interface Vehicle {
	id: string;
	name: string;
	licensePlate: string;
	vehicleType: VehicleType;
	// Fuel fields (ICE + PHEV)
	tankSizeLiters: number | null;
	tpConsumption: number | null;
	// Battery fields (BEV + PHEV)
	batteryCapacityKwh: number | null;
	baselineConsumptionKwh: number | null;
	initialBatteryPercent: number | null;
	// Common
	initialOdometer: number;
	isActive: boolean;
	vin?: string | null;
	driverName?: string | null;
	// Home Assistant integration
	haOdoSensor?: string | null; // HA sensor entity ID (e.g., "sensor.car_odometer")
	haFillupSensor?: string | null; // HA sensor entity ID for pushing suggested fillup
	haFuelLevelSensor?: string | null; // HA sensor entity ID for fuel level (%)
	createdAt: string;
	updatedAt: string;
}

export interface Trip {
	id: string;
	vehicleId: string;
	startDatetime: string; // NaiveDateTime serialized as string (ISO format: "YYYY-MM-DDTHH:MM:SS")
	endDatetime: string | null; // NaiveDateTime serialized as string, or null
	origin: string;
	destination: string;
	originPlaceId: string;
	destinationPlaceId: string;
	distanceKm: number;
	odometer: number;
	purpose: string;
	// Fuel fields (ICE + PHEV)
	fuelLiters?: number | null;
	fuelCostEur?: number | null;
	fullTank: boolean; // true = full tank fillup, false = partial
	// Energy fields (BEV + PHEV)
	energyKwh?: number | null;
	energyCostEur?: number | null;
	fullCharge: boolean;
	socOverridePercent?: number | null;
	// Other
	otherCostsEur?: number | null;
	otherCostsNote?: string | null;
	createdAt: string;
	updatedAt: string;
}

/** One row a cascading save moves. Mirrors Rust `OdometerChange`. */
export interface OdometerChange {
	tripId: string;
	tripNumber: number;
	oldOdometer: number;
	newOdometer: number;
}

/**
 * What a cascading save would do (task 81). `delta` is reported in two parts
 * so the modal can say which of them the user asked for:
 * `delta === deltaFromDistance + deltaFromRepair`.
 */
export interface CascadePlan {
	newOdometer: number;
	newDistanceKm: number;
	delta: number;
	/** From the distance the user typed. */
	deltaFromDistance: number;
	/** From repairing the edited row's pre-existing span error. */
	deltaFromRepair: number;
	/** The repair is measured against the previous year's last odometer. */
	repairCrossesYear: boolean;
	/** The year's last odometer moves. */
	yearEndOdometerMoved: boolean;
	/** That, and a later year has trips, so a chain that lined up will not any
	 *  more. Only this one is worth showing: appending to the newest year moves
	 *  the year end every time and breaks nothing. */
	nextYearChainBreaks: boolean;
	/** Rows AFTER the edited one. The edited row is `newOdometer` above. */
	changes: OdometerChange[];
}

export interface CascadeResult {
	trip: Trip | null;
	plan: CascadePlan;
}

/** What a change to one trip's distance does to the consumption period that
 *  contains it. A period closes on a full-tank fill-up, and its rate decides
 *  the 20 % legal margin -- so this is what the user must see BEFORE the
 *  write, not discover in the grid afterwards. */
export interface PeriodMarginImpact {
	/** False when the trip is in the still-open period, whose rate is the TP
	 *  rate: an estimate, not a legal number. */
	periodClosed: boolean;
	/** Zero for a vehicle with no TP rate (a BEV). The cue to omit the margin
	 *  lines entirely rather than print a row of zeroes. */
	tpConsumption: number;
	rateBefore: number;
	rateAfter: number;
	marginBefore: number;
	marginAfter: number;
	overLimitBefore: boolean;
	overLimitAfter: boolean;
}

/** The answer of a route-distance write (`apply_saved_route_distance` and the
 *  two map saves). `trip` is null on a dry run and on a commit that changed nothing. */
export interface DistanceWriteback {
	tripId: string;
	distanceBefore: number;
	distanceAfter: number;
	/** False when the write changes nothing: the page saves without the modal. */
	changesTrip: boolean;
	plan: CascadePlan;
	margin: PeriodMarginImpact;
	trip: Trip | null;
}

export type AttachmentStatus = 'empty' | 'matches' | 'matches_date' | 'differs';
export type MismatchReason = 'date' | 'time' | 'liters' | 'price' | 'liters_and_price' | 'date_and_liters' | 'date_and_price' | 'time_and_liters' | 'time_and_price' | 'time_and_liters_and_price' | 'all' | 'fuel_invoice_exists';

export interface TripForAssignment {
	trip: Trip;
	canAttach: boolean;
	attachmentStatus: AttachmentStatus;
	mismatchReason: MismatchReason | null;
}

export interface Route {
	id: string;
	vehicleId: string;
	origin: string;
	destination: string;
	originPlaceId: string;
	destinationPlaceId: string;
	distanceKm: number;
	usageCount: number;
	lastUsed: string;
}

export interface Settings {
	id: string;
	companyName: string;
	companyIco: string;
	bufferTripPurpose: string;
	updatedAt: string;
}

export interface TripStats {
	fuelRemainingLiters: number;
	avgConsumptionRate: number; // Average: total_fuel / total_km * 100
	lastConsumptionRate: number; // From last fill-up period (for margin)
	marginPercent: number | null; // worst fill-up period, % above TP; null if no fill-up yet
	/** The year as % of TP, from the closed periods (avgConsumptionRate / TP); null without a closed period. */
	overallDeviationPercent: number | null;
	isOverLimit: boolean;
	totalKm: number;
	totalFuelLiters: number;
	totalFuelCostEur: number;
	bufferKm: number; // Additional km needed to reach 18% margin (0.0 if under target)
}

export type BackupType = 'manual' | 'pre-update' | 'pre-migration';

export interface BackupInfo {
	filename: string;
	createdAt: string;
	sizeBytes: number;
	vehicleCount: number;
	tripCount: number;
	backupType: BackupType;
	updateVersion: string | null;
}

export interface CleanupPreview {
	toDelete: BackupInfo[];
	totalBytes: number;
}

export interface CleanupResult {
	deleted: string[];
	freedBytes: number;
}

export interface BackupRetention {
	enabled: boolean;
	keepCount: number;
}

/** Suggested fillup for a trip in an open period */
export interface SuggestedFillup {
	liters: number;
	consumptionRate: number;
}

/** Inferred start/end datetime for a new trip row, derived from the most recent
 *  trip with the same (vehicleId, origin, destination). */
export interface InferredTripTime {
	startDatetime: string; // ISO "YYYY-MM-DDTHH:MM:SS"
	endDatetime: string;   // ISO "YYYY-MM-DDTHH:MM:SS"
}

/** Seed values for a row copied from an existing trip. Route fields only —
 *  fuel, energy, costs and notes are deliberately absent (see Task 71). */
export interface CopiedTripDefaults {
	startDatetime: string;      // ISO "YYYY-MM-DDTHH:MM:SS"
	endDatetime: string | null; // ISO, or null if the source had no end
	origin: string;
	destination: string;
	originPlaceId: string;
	destinationPlaceId: string;
	distanceKm: number;
	purpose: string;
}

export interface TripGridData {
	trips: Trip[];
	// Fuel data (ICE + PHEV)
	rates: Record<string, number>; // tripId -> l/100km
	estimatedRates: string[]; // tripIds using TP rate (estimated)
	fuelConsumed: Record<string, number>; // tripId -> liters consumed (km × rate / 100)
	fuelRemaining: Record<string, number>; // tripId -> fuel remaining
	consumptionWarnings: string[]; // tripIds over 120% TP
	// Energy data (BEV + PHEV)
	energyRates: Record<string, number>; // tripId -> kWh/100km
	estimatedEnergyRates: string[]; // tripIds using baseline rate
	batteryRemainingKwh: Record<string, number>; // tripId -> kWh
	batteryRemainingPercent: Record<string, number>; // tripId -> %
	socOverrideTrips: string[]; // tripIds with manual SoC override
	// Warnings (per assignment type since Task 66)
	missingFuelInvoices: string[]; // tripIds with fuel cost but no Fuel invoice attached
	missingOtherInvoices: string[]; // tripIds with other costs but no Other invoice attached
	otherSumMismatches: string[]; // tripIds where otherCostsEur != sum of attached Other invoices
	otherInvoiceSums: Record<string, number>; // tripId -> attached Other invoice sum (EUR), only for mismatched trips
	fuelDatetimeWarnings: string[]; // tripIds with Fuel invoice datetime outside trip range
	otherDatetimeWarnings: string[]; // tripIds with Other invoice datetime outside trip range
	/** Per trip in fuelDatetimeWarnings: the Fuel receipt times outside the trip. */
	fuelReceiptDatetimes: Record<string, string[]>;
	/** Per trip in otherDatetimeWarnings: the Other receipt times outside the trip. */
	otherReceiptDatetimes: Record<string, string[]>;
	duplicateDatetimeWarnings: string[]; // tripIds sharing an exact start datetime with another trip (Task 79)
	odometerSpanWarnings: string[]; // tripIds whose odometer span differs from the recorded distance (Task 79)
	odometerSpans: Record<string, number>; // tripId -> measured odometer span (km), only for flagged trips
	fuelMismatchOverrides: string[]; // tripIds where user confirmed a Fuel mismatch
	otherMismatchOverrides: string[]; // tripIds where user confirmed an Other mismatch
	// Year boundary data
	yearStartOdometer: number; // Starting ODO for this year (carryover from previous year)
	yearStartFuel: number; // Starting fuel (liters) for this year (carryover from previous year)
	// Suggested fillup (for trips in open period)
	suggestedFillup: Record<string, SuggestedFillup>; // tripId -> suggestion (for magic button)
	legendSuggestedFillup: SuggestedFillup | null; // For legend display (backend-calculated)
	// Legal compliance fields (2026)
	tripNumbers: Record<string, number>; // tripId -> sequential number (1-based)
	odometerStart: Record<string, number>; // tripId -> odometer at trip start
	monthEndRows: MonthEndRow[]; // synthetic rows for all closed months
	routeMapTripIds: string[]; // trips that already have a saved route map (Task 70)
}

/** Synthetic row for month-end state display (legal requirement) */
export interface MonthEndRow {
	date: string; // ISO date string (e.g., "2026-01-31")
	odometer: number;
	fuelRemaining: number;
	month: number; // 1-12
	sortKey: number; // For chronological sorting (lastTripInMonth + 0.5)
}

// Assignment type for invoice-to-trip relationship (Task 51)
// User explicitly selects FUEL or OTHER when assigning an invoice to a trip
export type AssignmentType = 'Fuel' | 'Other';
// Live preview result for trip editing
export interface PreviewResult {
	fuelRemaining: number;
	consumptionRate: number;
	marginPercent: number;
	isOverLimit: boolean;
	isEstimatedRate: boolean;
	/** Odometer this row starts from, from the canonical trip order */
	odometerStart: number;
	/** Odometer this row ends at (odometerStart + km), computed in Rust */
	odometer: number;
}

// Export labels passed to Rust for HTML export
// NOTE: Keep snake_case - this is passed TO Rust for HTML template rendering
export interface ExportLabels {
	// Language code for HTML lang attribute
	lang: string;
	// Page title
	page_title: string;
	// Header labels
	header_company: string;
	header_ico: string;
	header_vehicle: string;
	header_license_plate: string;
	header_tank_size: string;
	header_tp_consumption: string;
	header_year: string;
	// Header labels for BEV
	header_battery_capacity: string;
	header_baseline_consumption: string;
	// VIN and Driver
	header_vin: string;
	header_driver: string;
	// Column headers
	col_trip_number: string;
	col_start_datetime: string;
	col_end_datetime: string;
	col_time: string;
	col_driver: string;
	col_odo_start: string;
	col_origin: string;
	col_destination: string;
	col_purpose: string;
	col_km: string;
	col_odo: string;
	col_fuel_liters: string;
	col_fuel_cost: string;
	col_fuel_consumed: string;
	col_other_costs: string;
	col_note: string;
	col_remaining: string;
	col_consumption: string;
	// Column headers for BEV
	col_energy_kwh: string;
	col_energy_cost: string;
	col_battery_remaining: string;
	col_energy_rate: string;
	// Footer labels
	footer_total_km: string;
	footer_total_fuel: string;
	footer_other_costs: string;
	footer_avg_consumption: string;
	footer_deviation: string;
	footer_tp_norm: string;
	// Footer labels for BEV
	footer_total_energy: string;
	footer_avg_energy_rate: string;
	footer_baseline_norm: string;
	// Print hint
	print_hint: string;
	attachment_heading: string;
	record_reference: string;
	// xlsx sheet names
	sheet_logbook: string;
	sheet_attachments: string;
}

/** A file the backend builds for download (export_xlsx). */
export interface ExportFile {
	fileName: string;
	base64: string;
}

/**
 * Extract time (HH:MM) from an ISO datetime string.
 * @param datetime - ISO format string (e.g., "2025-01-15T08:30:00")
 * @returns Time string in "HH:MM" format (e.g., "08:30")
 */
export function extractTime(datetime: string): string {
	// datetime format: "YYYY-MM-DDTHH:MM:SS"
	// Extract the HH:MM portion
	const match = datetime.match(/T(\d{2}:\d{2})/);
	return match ? match[1] : '00:00';
}

/** Secrets that revealSecret() can return. Mirrors the Rust SecretField enum. */
export type SecretField = 'haApiToken' | 'paperlessApiToken';

// Home Assistant integration types
export interface HaSettings {
	url: string | null;
	hasToken: boolean;
	/** HA_URL pins the URL — Settings renders it read-only. */
	urlFromEnv: boolean;
	/** HA_API_TOKEN pins the token — Settings renders it read-only. */
	tokenFromEnv: boolean;
}

export interface HaOdoCache {
	value: number; // ODO value in km
	fetchedAt: number; // timestamp ms
	fuelLevelPercent?: number; // fuel level 0-100%
	fuelFetchedAt?: number; // timestamp ms
}

// Paperless-ngx integration types
export interface PaperlessSettings {
	url: string | null;
	hasToken: boolean;
	enabled: boolean;
	// Resolved custom field names (defaults applied server-side; always populated)
	fieldNameDatetime: string;
	fieldNameLiters: string;
	fieldNameTotal: string;
	/** PAPERLESS_URL / _API_TOKEN / _ENABLED pin these — Settings renders them read-only. */
	urlFromEnv: boolean;
	tokenFromEnv: boolean;
	enabledFromEnv: boolean;
}

/**
 * Lightweight view of a Paperless custom field, used to populate the
 * Settings → Paperless → Custom fields dropdowns.
 *
 * Paperless data_type values (subset relevant to us):
 *   "string"    — used for receipt_datetime (stored as text since Paperless
 *                 lacks native datetime support)
 *   "float"     — used for liters and money fields
 *   "monetary"  — alternative for prices
 *   "date"      — Paperless native date type (forward-compat for datetime)
 *   "integer"   — whole-number variant
 *   plus: "boolean" | "url" | "documentlink" | "select" (not relevant here)
 */
export interface PaperlessCustomFieldInfo {
	id: number;
	name: string;
	dataType: string;
}

export interface PaperlessInvoiceRow {
	paperlessDocumentId: number;
	title: string;
	paperlessUrl: string;
	totalPriceEur: number | null;
	liters: number | null;
	receiptDatetime: string | null;   // ISO-8601 NaiveDateTime, e.g. "2026-04-27T13:24:14"
	createdDate: string;              // "2026-04-27"
	assignmentType: AssignmentType;
	tripId: string | null;
	/** True when the user confirmed a data mismatch when assigning and has not
	 *  cleared it. Only meaningful when tripId is set. */
	mismatchOverride: boolean;
}

// Route map types (Task 70)

/**
 * A single point on a generated route.
 *
 * `nodeIdx` is provenance, not identity: present when the generator picked the
 * point from the bundled settlement dataset, absent when a human placed it.
 * Never default it — 0 is a valid index (the home base).
 */
export interface Waypoint {
	lat: number;
	lon: number;
	name?: string;
	nodeIdx?: number;
}

/** Mirrors the Rust `RouteMode` enum. Its serde wire form is lowercase. */
export type RouteMode = 'loop' | 'direct';

/** Mirrors the Rust `RouteProviderKind` enum (Task 86): the routing service. */
export type RouteProviderKind = 'osrm' | 'sygic';

/** What `get_route_providers` answers: what the page may offer, and the
 *  server default it starts on. Sygic is in `available` only with a key. */
export interface RouteProvidersInfo {
	available: RouteProviderKind[];
	default: RouteProviderKind;
}

/** Freshly generated route, not yet persisted to a trip. */
export interface GeneratedRoute {
	/** `<iso3>:tolls` values offered as "avoid paid roads" checkboxes. Empty
	 *  with OSRM. Already includes the values the request avoided (backend). */
	avoidOptions: string[];
	waypoints: Waypoint[];
	polyline: string;
	/** Decoded [lat, lon] pairs, fed straight to Leaflet (no frontend decoder needed). */
	coordinates: [number, number][];
	targetKm: number;
	roadKm: number;
	/** Estimated driving time in seconds. Shown while choosing; not persisted. */
	durationS: number;
	/** Signed % by which roadKm misses targetKm — computed by the backend. */
	deviationPercent: number;
	/** Whether that deviation exceeds the backend's tolerance. */
	offTarget: boolean;
	/** null for a direct route -- no dataset node was involved. */
	datasetVersion: string | null;
	mode: RouteMode;
	/** The service that routed this. Authoritative: adopt it, save it. */
	provider: RouteProviderKind;
}

/** A point dragged off `polyline`, for the backend to slot into the waypoint list. */
export interface InsertPoint {
	lat: number;
	lon: number;
	polyline: string;
}

/** Which leg of a round trip an edit belongs to. */
export type Leg = 'outbound' | 'inbound';

/** A point dragged off ONE leg's polyline. The leg is reported, not derived:
 *  the ghost handle is attached to a specific leg's line, so the browser knows
 *  it for certain, and deriving it from geometry is what put a via on the
 *  wrong leg before. */
export interface LegInsertPoint {
	lat: number;
	lon: number;
	polyline: string;
	leg: Leg;
}

/** One alternative for one leg. It carries no deviation: a leg is half a
 *  journey, and the target distance describes the whole one. */
export interface LegRoute {
	polyline: string;
	coordinates: [number, number][];
	roadKm: number;
	durationS: number;
}

/** What one pair of legs adds up to -- computed in Rust for every pair, so
 *  picking an alternative is an index change here and never a sum (ADR-008). */
export interface CombinedLeg {
	roadKm: number;
	durationS: number;
	deviationPercent: number;
	offTarget: boolean;
}

/** Both legs of a round trip, as the backend last normalised them. */
export interface RoundTripRoutes {
	/** The OPEN list for each leg. Authoritative -- adopt them, do not keep
	 *  your own: the backend derives the return leg and re-joins the ends. */
	outboundWaypoints: Waypoint[];
	inboundWaypoints: Waypoint[];
	outbound: LegRoute[];
	inbound: LegRoute[];
	/** combined[outboundIndex][inboundIndex]. */
	combined: CombinedLeg[][];
	targetKm: number;
	/** `<iso3>:tolls` values offered as "avoid paid roads" checkboxes. Empty
	 *  with OSRM. Already includes the values the request avoided (backend). */
	avoidOptions: string[];
	/** The service that routed both legs. */
	provider: RouteProviderKind;
}

/** One leg of a saved round trip: the geometry it is drawn from, and the
 *  polyline a waypoint dropped on it is placed against. */
export interface SavedLeg {
	polyline: string;
	coordinates: [number, number][];
}

/** Both legs of a saved round trip, split out of the one stored line by the
 *  backend (ADR-008 -- the browser ships no polyline codec). */
export interface SavedLegs {
	outbound: SavedLeg;
	inbound: SavedLeg;
}

/**
 * Route map persisted against a trip. Unrelated to `Route` above, which is the
 * origin/destination autocomplete entity.
 */
export interface RouteMap {
	tripId: string;
	/** The `<iso3>:tolls` values this route was computed with. */
	avoid: string[];
	waypoints: Waypoint[];
	polyline: string;
	/** Decoded [lat, lon] pairs. The backend decodes on the way out so the
	 *  load path needs no JavaScript polyline decoder (ADR-008). */
	coordinates: [number, number][];
	targetKm: number;
	roadKm: number;
	/** Signed % by which roadKm misses targetKm — computed by the backend. */
	deviationPercent: number;
	/** Whether that deviation exceeds the backend's tolerance. */
	offTarget: boolean;
	/** Whether the trip km equals the rounded road km. Computed by the backend. */
	distanceInSync: boolean;
	datasetVersion: string | null;
	mode: RouteMode;
	/** Direct mode only: whether this saved route closes back to its own
	 *  start. Read back on load so the round-trip checkbox reflects what was
	 *  actually saved, instead of always starting unticked. */
	roundTrip: boolean;
	/** Round trips only: where the outbound leg ends in `waypoints`. null for
	 *  a one-way route, a loop, and a round trip saved before this column
	 *  existed -- those always closed by appending one clone of the first
	 *  waypoint, so they split at `length - 2`. */
	turnaroundIndex: number | null;
	/** Round trips only: the stored geometry split at the turnaround, so a
	 *  re-opened map draws the way out and the way home in their own colours
	 *  and gives both legs handles -- with no call to the routing service.
	 *  null for a one-way route and a loop. */
	legs: SavedLegs | null;
	/** The service that computed this route. null = unknown (a route saved
	 *  before Task 86 that the migration could not attribute). */
	provider: RouteProviderKind | null;
	createdAt: string;
}

// Place book types (Task 75)

/** How a place got its coordinate. Mirrors the Rust `PlaceSource` enum. */
export type PlaceSource = 'geocoder' | 'manual';

/**
 * One place in the book (Task 88). `lat`/`lon` are null only for a place the
 * migration made from a trip string without a coordinate.
 * `uses` counts trip endpoints: A -> B adds 1 to each place.
 */
export interface Place {
	id: string;
	name: string;
	normalisedName: string;
	lat: number | null;
	lon: number | null;
	source: PlaceSource | null;
	uses: number;
	isHome: boolean;
}

/** One geocoder match offered while placing. Mirrors the Rust `Candidate` —
 *  renamed here because TypeScript's namespace is flat and a bare `Candidate`
 *  says nothing about what it is a candidate for. */
export interface GeocodeCandidate {
	lat: number;
	lon: number;
	label: string;
}

/**
 * What the map view needs to open a trip: the mode, and each endpoint's
 * place-book entry if the book has one.
 *
 * `origin` and `destination` are null when the book has no coordinate for
 * that endpoint yet -- the view opens the place dialog rather than failing.
 * The backend decides `mode`; the frontend never compares origin to
 * destination itself, or its notion of "the same place" would drift from
 * the place book's own fold (`normalise`).
 */
export interface RouteStart {
	mode: RouteMode;
	origin: Place | null;
	destination: Place | null;
}

// Fuelio cross-check (Task 90). All values come from the backend (ADR-008).
export type FuelioRowStatus = 'matched' | 'missing';
export type FuelioFlag = 'timeDiffers' | 'kmDiffers' | 'differentRoute' | 'partialGps' | 'looseMatch';

export interface FuelioRow {
	status: FuelioRowStatus;
	tripId: string | null;
	tripStart: string | null;
	tripEnd: string | null;
	origin: string | null;
	destination: string | null;
	tripKm: number | null;
	driveIds: string[];
	gpsStart: string | null;
	gpsEnd: string | null;
	gpsKm: number | null;
	fastMinutes: number | null;
	maxKmh: number | null;
	isHighway: boolean;
	startDiffMin: number | null;
	kmDiffPct: number | null;
	offRoutePct: number | null;
	flags: FuelioFlag[];
	/** A missing row whose drives the user ignored (hidden unless the filter asks). */
	ignored: boolean;
	/** The backend allows a join of this row with the next one. */
	canJoinNext: boolean;
	/** The user joined this row from several rows. */
	joined: boolean;
}

export interface FuelioReport {
	folder: string;
	folderExists: boolean;
	driveCount: number;
	/** The Dropbox secrets are set: the page offers the sync. */
	dropboxConfigured: boolean;
	rows: FuelioRow[];
}

export interface FuelioSyncReport {
	year: number;
	inDropbox: number;
	downloaded: number;
	alreadyLocal: number;
	failed: string[];
}

export interface FuelioPlaceOption {
	id: string;
	name: string;
	distanceM: number;
}

/** What a new trip from Fuelio drives would get. */
export interface FuelioAddPreview {
	start: string;
	end: string;
	/** Whole km: what the trip gets. */
	distanceKm: number;
	gpsKm: number;
	/** Every placed place, nearest to the GPS start first. */
	origin: FuelioPlaceOption[];
	/** Every placed place, nearest to the GPS end first. */
	destination: FuelioPlaceOption[];
	/** Task 93: the nearest place within PLACE_PRESELECT_RADIUS_M of the GPS start, or null. */
	originPreselectId: string | null;
	/** Task 93: the nearest place within PLACE_PRESELECT_RADIUS_M of the GPS end, or null. */
	destinationPreselectId: string | null;
}

/**
 * Task 93: one end of a new trip from Fuelio drives. Give exactly one of the
 * two: an existing place, or the name of a new place that the backend creates
 * at the GPS start (origin) or GPS end (destination) of the drives.
 */
export interface FuelioAddEnd {
	placeId: string | null;
	newPlaceName: string | null;
}

/** Task 93: the places near a phone GPS point, nearest first. */
export interface NearbyPlaces {
	places: FuelioPlaceOption[];
	/** The nearest place within PLACE_PRESELECT_RADIUS_M, or null. */
	preselectId: string | null;
}

/**
 * Task 93: what the route calculation gives for a manual trip that ends at
 * `endDatetime`. The fields are null when the route fails (for example a place
 * without coordinates); `error` then says why and the page lets the user type
 * the start time.
 */
export interface ManualTripEstimate {
	/** Route km from the routing service, for a hint. */
	routeKm: number | null;
	/** The route km rounded as a trip distance, to prefill the km field. */
	distanceKm: number | null;
	/** Route drive time in whole minutes. */
	durationMin: number | null;
	/** endDatetime minus the drive time, "YYYY-MM-DDTHH:MM". */
	startDatetime: string | null;
	error: string | null;
	/** Task 94: the service that routed; null when no route was asked for. */
	provider: RouteProviderKind | null;
	/** Task 99: 'loop' when the origin and the destination are the same
	 *  place. The estimate then has no route: the page asks for the km and
	 *  then for a loop (getManualTripLoop). */
	mode: RouteMode;
	/** Task 94: every alternative, fastest first. The fields above copy routes[0]. */
	routes: ManualRoute[];
}

/** Task 94: one route alternative of a manual phone trip. */
export interface ManualRoute {
	/** Route km, 1 decimal, for the chip. */
	routeKm: number;
	/** The route km rounded as a trip distance. */
	distanceKm: number;
	durationMin: number;
	/** endDatetime minus this route's drive time, "YYYY-MM-DDTHH:MM". */
	startDatetime: string;
	/** Exact route km; sent back to save the route. */
	roadKm: number;
	/** Encoded polyline5; sent back to save the route. */
	polyline: string;
	/** Decoded [lat, lon] pairs for L.polyline. */
	coordinates: [number, number][];
	/** Task 99: the points of a loop, sent back to save it. Empty for a
	 *  direct route. */
	waypoints: Waypoint[];
}

/** Task 93: the defaults of the phone manual-entry page. */
export interface ManualTripDefaults {
	/** The destination of the last trip before the end time, or null. */
	originPlaceId: string | null;
}

export interface FuelioAdd {
	trip: Trip | null;
	plan: CascadePlan;
	routeWritten: boolean;
	/** The trip was added, but its route was not saved: why. */
	routeError: string | null;
}

/** The trip fields that the Fuelio overwrite writes. */
export interface FuelioFields {
	start: boolean;
	end: boolean;
	distance: boolean;
	route: boolean;
}

export interface FuelioApply {
	tripId: string;
	startBefore: string;
	startAfter: string;
	endBefore: string | null;
	endAfter: string | null;
	distanceBefore: number;
	distanceAfter: number;
	/** The odometer and margin plan, when the distance is selected. */
	writeback: DistanceWriteback | null;
	routeWritten: boolean;
	applied: boolean;
}

export interface FuelioTrack {
	gps: [number, number][][];
	route: [number, number][] | null;
}
