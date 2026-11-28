/**
 * Tier 2: the PC / phone switch (Task 98)
 *
 * Each PC page has an icon switch at the right end of the header, at every
 * screen width. The phone start page has the same switch in its bar. The
 * active icon marks the current view; the other icon opens the other view.
 */

import { waitForAppReady } from '../../utils/app';
import { ensureLanguage } from '../../utils/language';
import { seedVehicle, setActiveVehicle } from '../../utils/db';

describe('Tier 2: PC / phone switch', () => {
  beforeEach(async () => {
    await waitForAppReady();
    await ensureLanguage('en');
    const vehicle = await seedVehicle({
      name: 'Switch Test',
      licensePlate: 'SW-001',
      initialOdometer: 10000,
      vehicleType: 'Ice',
      tankSizeLiters: 50,
      tpConsumption: 6.0,
    });
    await setActiveVehicle(vehicle.id as string);
  });

  it('switches from the PC header to the phone pages and back', async () => {
    await browser.url('/');

    // The switch shows on a wide window too (the old link showed only below 640 px).
    const pcSwitch = await $('[data-testid="view-switch"]');
    await pcSwitch.waitForDisplayed({ timeout: 15000 });
    await expect($('[data-testid="view-switch-pc"]')).toHaveAttribute('aria-current', 'page');
    await expect($('[data-testid="view-switch-pc"]')).toHaveAttribute('aria-label', 'PC version');
    await expect($('[data-testid="view-switch-mobile"]')).toHaveAttribute('aria-label', 'Phone version');

    await $('[data-testid="view-switch-mobile"]').click();
    await $('[data-testid="mobile-home"]').waitForDisplayed({ timeout: 15000 });

    // The phone start page: the same switch in the bar, the phone icon active.
    const bar = await $('[data-testid="mobile-bar"]');
    const phoneSwitch = await bar.$('[data-testid="view-switch"]');
    await expect(phoneSwitch).toBeDisplayed();
    await expect(bar.$('[data-testid="view-switch-mobile"]')).toHaveAttribute('aria-current', 'page');
    // The old text link at the bottom is gone.
    await expect($('[data-testid="mobile-home-pc"]')).not.toBeExisting();

    await bar.$('[data-testid="view-switch-pc"]').click();
    await $('[data-testid="nav-logbook"]').waitForDisplayed({ timeout: 15000 });
    expect(new URL(await browser.getUrl()).pathname).toBe('/');
  });
});
