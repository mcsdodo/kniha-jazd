/**
 * Tier 2: the route of a trip added by hand on the phone (Task 94)
 *
 * /m/nova shows the route between the two places on a map, offers the
 * routing services the server has, and saves the chosen route with the trip.
 * The mock router (KNIHA_JAZD_MOCK_ROUTER) answers OSRM with 90 km and Sygic
 * with 100 km, one route each. The alternatives and the km math are in the
 * backend tests (mobile_tests.rs); this spec checks the page flow only.
 *
 * Task 99: the same place as Odkiaľ and Kam is a loop of the typed km. The
 * mock router gives the loop 90 km and 60 min (OSRM); its matrix is the
 * straight line, so the Bratislava district set works offline.
 */

import { waitForAppReady } from '../../utils/app';
import { ensureLanguage } from '../../utils/language';
import { rpc, seedTrip, seedVehicle, setActiveVehicle } from '../../utils/db';

interface Trip {
  id: string;
  distanceKm: number;
}
interface RouteMap {
  provider: string | null;
  roadKm: number;
  targetKm: number;
  mode: 'loop' | 'direct';
  waypoints: { lat: number; lon: number }[];
  coordinates: [number, number][];
}

/** A local time as a datetime-local value, "YYYY-MM-DDTHH:MM". */
function localValue(d: Date): string {
  const p = (n: number) => String(n).padStart(2, '0');
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}T${p(d.getHours())}:${p(d.getMinutes())}`;
}

/** A datetime-local value moved by `minutes`. */
function shiftLocal(value: string, minutes: number): string {
  return localValue(new Date(new Date(value).getTime() + minutes * 60 * 1000));
}

/** Set an input in one step: typing "45" would fire "4" first. */
async function setInput(testId: string, value: string): Promise<void> {
  await browser.execute(
    (sel: string, v: string) => {
      const input = document.querySelector(sel) as HTMLInputElement;
      input.value = v;
      input.dispatchEvent(new Event('input', { bubbles: true }));
    },
    `[data-testid="${testId}"]`,
    value
  );
}

/** Pick a place in one of the two pickers of /m/nova. */
async function pick(testId: string, placeId: string): Promise<void> {
  const select = await $(`[data-testid="${testId}-select"]`);
  await select.waitForDisplayed({ timeout: 10000 });
  await select.selectByAttribute('value', placeId);
}

describe('Tier 2: phone manual trip route', () => {
  beforeEach(async () => {
    // The phone pages have no h1, which waitForAppReady waits for.
    await browser.url('/');
    await waitForAppReady();
    await ensureLanguage('en');
  });

  it('shows the route, switches the routing service and saves the route with the trip', async () => {
    const vehicle = await seedVehicle({
      name: 'Phone Route Test',
      licensePlate: 'MOB-094',
      initialOdometer: 50000,
      vehicleType: 'Ice',
      tankSizeLiters: 50,
      tpConsumption: 6.0,
    });
    const vehicleId = vehicle.id as string;
    const home = await rpc<{ id: string }>('create_place', {
      name: 'Route Test Home',
      lat: 48.1486,
      lon: 17.1077,
      source: 'manual',
    });
    const office = await rpc<{ id: string }>('create_place', {
      name: 'Route Test Office',
      lat: 48.3774,
      lon: 17.5872,
      source: 'manual',
    });

    await setActiveVehicle(vehicleId);
    // "Kam" reads the GPS when the page opens: stand at the office, so the
    // picker selects it (a place within 300 m).
    await browser.emulate('geolocation', { latitude: 48.3774, longitude: 17.5872, accuracy: 10 });
    await browser.url('/m/nova');
    await $('[data-testid="m-nova"]').waitForDisplayed({ timeout: 15000 });

    const destination = await $('[data-testid="m-nova-destination-select"]');
    await browser.waitUntil(async () => (await destination.getValue()) === office.id, {
      timeout: 15000,
      timeoutMsg: 'the GPS did not select the office as Kam',
    });
    await pick('m-nova-origin', home.id);

    // The map and the km of the default service (mock OSRM: 90 km).
    await $('[data-testid="m-nova-map"]').waitForDisplayed({ timeout: 10000 });
    const km = await $('[data-testid="m-nova-km"]');
    await browser.waitUntil(async () => (await km.getValue()) === '90', {
      timeout: 10000,
      timeoutMsg: 'km did not fill from the OSRM route',
    });
    // One route only: no alternative chips.
    expect(await $('[data-testid="m-nova-alternatives"]').isExisting()).toBe(false);

    // The mock offers two services: switch to Sygic (100 km).
    const sygic = await $('[data-testid="m-nova-provider-sygic"]');
    await sygic.waitForDisplayed({ timeout: 10000 });
    await sygic.click();
    await browser.waitUntil(async () => (await km.getValue()) === '100', {
      timeout: 10000,
      timeoutMsg: 'km did not change to the Sygic route',
    });
    expect(await sygic.getAttribute('aria-pressed')).toBe('true');

    await $('[data-testid="m-nova-save"]').click();
    await browser.waitUntil(async () => (await browser.getUrl()).endsWith('/m'), {
      timeout: 15000,
      timeoutMsg: 'the page did not return to /m after the save',
    });
    expect(await $('.toast-error').isExisting()).toBe(false);

    // The trip has the route the page chose.
    const year = new Date().getFullYear();
    const trips = await rpc<Trip[]>('get_trips_for_year', { vehicleId, year });
    expect(trips.length).toBe(1);
    expect(trips[0].distanceKm).toBe(100);
    const route = await rpc<RouteMap | null>('get_trip_route', { tripId: trips[0].id });
    expect(route).not.toBeNull();
    expect(route!.provider).toBe('sygic');
    expect(route!.roadKm).toBe(100);
  });

  it('generates a loop of the typed km for the same origin and destination (Task 99)', async () => {
    const vehicle = await seedVehicle({
      name: 'Phone Loop Test',
      licensePlate: 'MOB-099',
      initialOdometer: 50000,
      vehicleType: 'Ice',
      tankSizeLiters: 50,
      tpConsumption: 6.0,
    });
    const vehicleId = vehicle.id as string;
    // Near the Bratislava centre: inside the district set of the loop
    // generator. Not at the place of the test above: the GPS picks the
    // nearest place.
    const home = await rpc<{ id: string }>('create_place', {
      name: 'Loop Test Home',
      lat: 48.155,
      lon: 17.12,
      source: 'manual',
    });
    // The last trip ended at the place, so "Odkiaľ" starts with it (the
    // default origin). A new end time reloads that default: the loop must
    // stay all the same.
    const earlier = await seedTrip({
      vehicleId,
      startDatetime: localValue(new Date(Date.now() - 24 * 3600 * 1000)),
      origin: 'Loop Test Start',
      destination: 'Loop Test Home',
      distanceKm: 10,
      odometer: 50010,
      purpose: 'earlier',
    });

    await setActiveVehicle(vehicleId);
    await browser.emulate('geolocation', { latitude: 48.155, longitude: 17.12, accuracy: 10 });
    await browser.url('/m/nova');
    await $('[data-testid="m-nova"]').waitForDisplayed({ timeout: 15000 });

    // "Kam" reads the GPS on mount, and Chrome can answer with the cached
    // point of the test above (maximumAge 30 s): no place there, so "Kam"
    // switches to a new place. Wait for either answer, then pick the place.
    const destination = await $('[data-testid="m-nova-destination-select"]');
    const pickExisting = await $('[data-testid="m-nova-destination-pick-existing"]');
    await browser.waitUntil(
      async () =>
        (await pickExisting.isExisting()) ||
        ((await destination.isExisting()) && (await destination.getValue()) === home.id),
      { timeout: 15000, timeoutMsg: 'the GPS of Kam did not answer' }
    );
    if (await pickExisting.isExisting()) await pickExisting.click();
    await pick('m-nova-destination', home.id);
    const origin = await $('[data-testid="m-nova-origin-select"]');
    await browser.waitUntil(async () => (await origin.getValue()) === home.id, {
      timeout: 10000,
      timeoutMsg: 'Odkiaľ did not start with the destination of the last trip',
    });

    // Not routed from the place to the same place: the page asks for the km.
    const summary = await $('[data-testid="m-nova-route"]');
    await browser.waitUntil(async () => (await summary.getText()).includes('type the km'), {
      timeout: 10000,
      timeoutMsg: 'the page did not ask for the km of the loop',
    });
    expect(await $('[data-testid="m-nova-map"]').isExisting()).toBe(false);

    await setInput('m-nova-km', '45');
    await $('[data-testid="m-nova-map"]').waitForDisplayed({ timeout: 10000 });
    await browser.waitUntil(async () => (await summary.getText()).includes('Loop: 90.0 km, 60 min'), {
      timeout: 10000,
      timeoutMsg: 'the loop summary did not show',
    });
    // The typed km stays; the start comes from the loop drive time.
    expect(await $('[data-testid="m-nova-km"]').getValue()).toBe('45');
    const start = await $('[data-testid="m-nova-start"]').getValue();
    const end = await $('[data-testid="m-nova-end"]').getValue();
    expect(new Date(end).getTime() - new Date(start).getTime()).toBe(60 * 60 * 1000);
    await $('[data-testid="m-nova-loop-regenerate"]').waitForDisplayed({ timeout: 5000 });

    // A new end time moves the start and keeps the loop: a new loop would
    // mount a new map, without this mark.
    await browser.execute(() => {
      (document.querySelector('[data-testid="m-nova-map"]') as HTMLElement).dataset.kept = 'yes';
    });
    const newEnd = shiftLocal(end, -30);
    await setInput('m-nova-end', newEnd);
    await browser.waitUntil(
      async () => (await $('[data-testid="m-nova-start"]').getValue()) === shiftLocal(newEnd, -60),
      { timeout: 10000, timeoutMsg: 'the start did not follow the new end time' }
    );
    // Longer than the 600 ms pause before a new loop.
    await browser.pause(1500);
    expect(await $('[data-testid="m-nova-map"]').getAttribute('data-kept')).toBe('yes');
    expect(await origin.getValue()).toBe(home.id);

    await $('[data-testid="m-nova-save"]').click();
    await browser.waitUntil(async () => (await browser.getUrl()).endsWith('/m'), {
      timeout: 15000,
      timeoutMsg: 'the page did not return to /m after the save',
    });
    expect(await $('.toast-error').isExisting()).toBe(false);

    const year = new Date().getFullYear();
    const trips = (await rpc<Trip[]>('get_trips_for_year', { vehicleId, year })).filter(
      (t) => t.id !== earlier.id
    );
    expect(trips.length).toBe(1);
    expect(trips[0].distanceKm).toBe(45);
    const route = await rpc<RouteMap | null>('get_trip_route', { tripId: trips[0].id });
    expect(route).not.toBeNull();
    expect(route!.mode).toBe('loop');
    expect(route!.roadKm).toBe(90);
    expect(route!.targetKm).toBe(45);
    expect(route!.waypoints.length).toBeGreaterThanOrEqual(3);
  });
});
