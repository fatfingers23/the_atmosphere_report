<script lang="ts">
    import type { Did } from "@atcute/lexicons";

    type Props = {
        uri: string;
        repo: Did;
        record: unknown;
    };

    let { uri, repo, record }: Props = $props();

    type PlayShape = {
        trackName?: string;
        artists?: Array<{ artistName?: string }>;
        releaseName?: string;
        originUrl?: string;
        playedTime?: string;
    };

    const r = $derived(record as PlayShape);
    const trackName = $derived(
        typeof r?.trackName === "string" ? r.trackName : null,
    );
    const artist = $derived(
        Array.isArray(r?.artists) &&
            typeof r.artists[0]?.artistName === "string"
            ? r.artists[0].artistName
            : null,
    );
    const releaseName = $derived(
        typeof r?.releaseName === "string" ? r.releaseName : null,
    );
    const originUrl = $derived(
        typeof r?.originUrl === "string" ? r.originUrl : null,
    );
    const playedTime = $derived(
        typeof r?.playedTime === "string" ? r.playedTime : null,
    );
</script>

<div class="card bg-base-100 border border-base-300">
    <div class="card-body p-4">
        <div class="flex items-center gap-2">
            <span class="badge badge-secondary">teal · play</span>
            <span class="font-mono text-xs opacity-60 truncate">{repo}</span>
        </div>
        <p class="mt-2 text-sm">
            {#if trackName}<strong>{trackName}</strong>{:else}Played a track{/if}
            {#if artist}<span class="opacity-80"> by {artist}</span>{/if}
        </p>
        {#if releaseName}
            <div class="text-xs italic opacity-70">{releaseName}</div>
        {/if}
        {#if originUrl}
            <a
                class="link link-primary text-xs break-all"
                href={originUrl}
                target="_blank"
                rel="noopener noreferrer">{originUrl}</a
            >
        {/if}
        {#if playedTime}
            <div class="text-xs opacity-50">{playedTime}</div>
        {/if}
        <div class="text-xs opacity-40 font-mono break-all">{uri}</div>
    </div>
</div>
