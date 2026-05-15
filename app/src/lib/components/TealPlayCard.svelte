<script lang="ts">
    import type { Did } from "@atcute/lexicons";
    import { parseTealPlay } from "$lib/teal";

    type Props = {
        uri: string;
        repo: Did;
        record: unknown;
    };

    let { uri, repo, record }: Props = $props();

    const play = $derived(parseTealPlay(record));
</script>

<div class="card bg-base-100 border border-base-300">
    <div class="card-body p-4">
        <div class="flex items-center gap-2">
            <span class="badge badge-secondary">teal · play</span>
            <span class="font-mono text-xs opacity-60 truncate">{repo}</span>
        </div>
        <p class="mt-2 text-sm">
            {#if play.trackName}<strong>{play.trackName}</strong>{:else}Played a track{/if}
            {#if play.artist}<span class="opacity-80"> by {play.artist}</span>{/if}
        </p>
        {#if play.releaseName}
            <div class="text-xs italic opacity-70">{play.releaseName}</div>
        {/if}
        {#if play.originUrl}
            <a
                class="link link-primary text-xs break-all"
                href={play.originUrl}
                target="_blank"
                rel="noopener noreferrer">{play.originUrl}</a
            >
        {/if}
        {#if play.playedTime}
            <div class="text-xs opacity-50">{play.playedTime}</div>
        {/if}
        <div class="text-xs opacity-40 font-mono break-all">{uri}</div>
    </div>
</div>
