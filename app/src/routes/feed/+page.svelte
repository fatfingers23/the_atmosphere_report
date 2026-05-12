<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import type { ActorIdentifier } from '@atcute/lexicons';
	import { auth } from '$lib/auth.svelte';
	import { getAppViewRpc } from '$lib/oauth';

	type FeedPost = { post: string; feedContext?: string; reason?: unknown };

	let loading = $state(false);
	let error = $state<string | null>(null);
	let posts = $state<FeedPost[]>([]);
	let cursor = $state<string | undefined>(undefined);
	let reqId = $state<string | undefined>(undefined);

	async function load() {
		if (!auth.did) return;
		loading = true;
		error = null;
		try {
			const { rpc } = await getAppViewRpc(auth.did);
			const response = await rpc.get('dad.pds.feed.getNewsPaperSkeleton', {
				params: { feed: auth.did as unknown as ActorIdentifier }
			});
			if (response.ok) {
				posts = response.data.feed;
				cursor = response.data.cursor;
				reqId = response.data.reqId;
			} else {
				error = `${response.data.error}${response.data.message ? `: ${response.data.message}` : ''}`;
			}
		} catch (e) {
			error = e instanceof Error ? e.message : String(e);
		} finally {
			loading = false;
		}
	}

	onMount(async () => {
		if (!auth.did) {
			await goto(resolve('/login'));
			return;
		}
		await load();
	});
</script>

<div class="mx-auto max-w-3xl px-4 py-10">
	<div class="card bg-base-100 shadow-xl">
		<div class="card-body">
			<div class="flex items-center justify-between">
				<h1 class="card-title text-2xl"></h1>
				<button class="btn btn-outline btn-sm" onclick={load} disabled={loading}>
					{#if loading}
						<span class="loading loading-spinner loading-sm"></span>
					{/if}
					Reload
				</button>
			</div>

			{#if error}
				<div class="alert alert-error mt-4">
					<span>{error}</span>
				</div>
			{:else if loading && posts.length === 0}
				<div class="mt-4 flex items-center gap-2">
					<span class="loading loading-spinner loading-sm"></span>
					<span>Loading feed…</span>
				</div>
			{:else if posts.length === 0}
				<p class="mt-4 text-sm opacity-70">No posts in feed.</p>
			{:else}
				<ul class="mt-4 space-y-2">
					{#each posts as item, i (i)}
						<li class="break-all rounded border border-base-300 p-3 font-mono text-xs">
							{item.post}
						</li>
					{/each}
				</ul>

				<div class="mt-4 text-xs opacity-70">
					{#if cursor}
						<div><strong>cursor:</strong> <span class="font-mono">{cursor}</span></div>
					{/if}
					{#if reqId}
						<div><strong>reqId:</strong> <span class="font-mono">{reqId}</span></div>
					{/if}
				</div>
			{/if}
		</div>
	</div>
</div>
