<script lang="ts">
    import type { Did } from "@atcute/lexicons";
    import { parseTealPlay, type TealPlay } from "$lib/teal";

    type Entry = { uri: string; record: unknown };
    type Props = {
        repo: Did;
        entries: Entry[];
    };

    let { repo, entries }: Props = $props();
    let expanded = $state(false);

    const parsed = $derived(
        entries.map((e) => ({ uri: e.uri, play: parseTealPlay(e.record) })),
    );
    const head = $derived(parsed[0]);
    const rest = $derived(parsed.slice(1));

    function trackLine(p: TealPlay): string {
        const name = p.trackName ?? "Untitled track";
        return p.artist ? `${name} — ${p.artist}` : name;
    }
</script>

<div class="card bg-base-100 border border-base-300">
    <div class="card-body p-4">
        <div class="flex items-center gap-2">
            <span class="badge badge-secondary">teal · {entries.length} plays</span>
            <span class="font-mono text-xs opacity-60 truncate">{repo}</span>
        </div>

        {#if head}
            <p class="mt-2 text-sm">
                {#if head.play.trackName}
                    <strong>{head.play.trackName}</strong>
                {:else}
                    Played a track
                {/if}
                {#if head.play.artist}
                    <span class="opacity-80"> by {head.play.artist}</span>
                {/if}
            </p>
            {#if head.play.releaseName}
                <div class="text-xs italic opacity-70">
                    {head.play.releaseName}
                </div>
            {/if}
            {#if head.play.playedTime}
                <div class="text-xs opacity-50">{head.play.playedTime}</div>
            {/if}
        {/if}

        {#if rest.length > 0}
            <button
                type="button"
                class="link link-primary text-xs mt-2 self-start"
                onclick={() => (expanded = !expanded)}
            >
                {expanded ? "Hide" : `Show ${rest.length} more`}
            </button>

            {#if expanded}
                <ul class="mt-2 space-y-1 text-xs opacity-80">
                    {#each rest as item (item.uri)}
                        <li class="flex items-baseline gap-2">
                            <span class="truncate">{trackLine(item.play)}</span>
                            {#if item.play.playedTime}
                                <span class="opacity-50 shrink-0">
                                    {item.play.playedTime}
                                </span>
                            {/if}
                        </li>
                    {/each}
                </ul>
            {/if}
        {/if}
    </div>
</div>
