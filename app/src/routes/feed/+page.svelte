<script lang="ts">
    import { onMount } from "svelte";
    import { goto } from "$app/navigation";
    import { resolve } from "$app/paths";
    import { auth } from "$lib/auth.svelte";
    import {
        loadBlueskyFeed,
        loadNewspaperSkeleton,
        interleave,
        type FeedEntry,
    } from "$lib/feed";
    import FeedItem from "$lib/components/FeedItem.svelte";

    let loading = $state(false);
    let bskyError = $state<string | null>(null);
    let customError = $state<string | null>(null);
    let entries = $state<FeedEntry[]>([]);

    async function load() {
        if (!auth.did) return;
        loading = true;
        bskyError = null;
        customError = null;
        const did = auth.did;
        const [bskyRes, customRes] = await Promise.allSettled([
            loadBlueskyFeed(did),
            loadNewspaperSkeleton(did),
        ]);
        const bsky = bskyRes.status === "fulfilled" ? bskyRes.value : [];
        const custom = customRes.status === "fulfilled" ? customRes.value : [];
        if (bskyRes.status === "rejected") {
            bskyError =
                bskyRes.reason instanceof Error
                    ? bskyRes.reason.message
                    : String(bskyRes.reason);
        }
        if (customRes.status === "rejected") {
            customError =
                customRes.reason instanceof Error
                    ? customRes.reason.message
                    : String(customRes.reason);
        }
        entries = interleave(bsky, custom);
        loading = false;
    }

    onMount(async () => {
        if (!auth.did) {
            await goto(resolve("/login"));
            return;
        }
        await load();
    });
</script>

<div class="mx-auto max-w-3xl px-4 py-10">
    <div class="card bg-base-100 shadow-xl">
        <div class="card-body">
            <div class="flex items-center justify-between">
                <h1 class="card-title text-2xl">Feed</h1>
                <!-- <button class="btn btn-outline btn-sm" onclick={load} disabled={loading}>
					{#if loading}
						<span class="loading loading-spinner loading-sm"></span>
					{/if}
					Reload
				</button> -->
            </div>

            {#if bskyError}
                <div class="alert alert-warning mt-4">
                    <span>Bluesky feed: {bskyError}</span>
                </div>
            {/if}
            {#if customError}
                <div class="alert alert-warning mt-2">
                    <span>Newspaper feed: {customError}</span>
                </div>
            {/if}

            {#if loading && entries.length === 0}
                <div class="mt-4 flex items-center gap-2">
                    <span class="loading loading-spinner loading-sm"></span>
                    <span>Loading feed…</span>
                </div>
            {:else if entries.length === 0}
                <p class="mt-4 text-sm opacity-70">No posts in feed.</p>
            {:else}
                <ul class="mt-4 space-y-3">
                    {#each entries as entry (entry.key)}
                        <li>
                            <FeedItem {entry} />
                        </li>
                    {/each}
                </ul>
            {/if}
        </div>
    </div>
</div>
