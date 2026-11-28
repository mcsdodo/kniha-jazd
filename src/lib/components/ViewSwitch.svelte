<script lang="ts">
	// Task 98: the PC / phone switch. Two icon links; the icon of the current
	// view is active. The PC header shows it with `tone="header"`, the phone
	// start page in its bar with `tone="surface"`.
	import LL from '$lib/i18n/i18n-svelte';

	let { current, tone = 'surface' }: { current: 'pc' | 'mobile'; tone?: 'header' | 'surface' } =
		$props();
</script>

<div class="view-switch {tone}" data-testid="view-switch">
	<a
		href="/"
		class:on={current === 'pc'}
		aria-current={current === 'pc' ? 'page' : undefined}
		aria-label={$LL.mobile.home.pcLink()}
		title={$LL.mobile.home.pcLink()}
		data-testid="view-switch-pc"
	>
		<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="2" y="4" width="20" height="13" rx="2" /><path d="M8 21h8M12 17v4" /></svg>
	</a>
	<a
		href="/m"
		class:on={current === 'mobile'}
		aria-current={current === 'mobile' ? 'page' : undefined}
		aria-label={$LL.mobile.home.phoneLink()}
		title={$LL.mobile.home.phoneLink()}
		data-testid="view-switch-mobile"
	>
		<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="6" y="2" width="12" height="20" rx="2" /><path d="M11 18h2" /></svg>
	</a>
</div>

<style>
	.view-switch {
		display: inline-flex;
		flex: none;
		border-radius: 6px;
		overflow: hidden;
	}

	a {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		min-width: 40px;
		min-height: 36px;
		padding: 0 0.5rem;
		text-decoration: none;
	}

	/* On the dark PC header */
	.header {
		border: 1px solid rgba(255, 255, 255, 0.45);
	}
	.header a {
		color: var(--text-on-header-muted);
	}
	.header a:hover {
		color: var(--text-on-header);
		background: rgba(255, 255, 255, 0.1);
	}
	.header a.on {
		color: var(--text-on-header);
		background: rgba(255, 255, 255, 0.22);
	}

	/* In the light phone bar */
	.surface {
		border: 1px solid var(--border-default);
	}
	.surface a {
		min-height: 44px;
		color: var(--accent-primary);
	}
	.surface a.on {
		color: #fff;
		background: var(--accent-primary);
	}
</style>
