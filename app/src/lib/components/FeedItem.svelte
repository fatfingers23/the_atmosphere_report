<script lang="ts">
    import type { FeedEntry } from "$lib/feed";
    import BlueskyPostCard from "./BlueskyPostCard.svelte";
    import TangledStarCard from "./TangledStarCard.svelte";
    import TealPlayCard from "./TealPlayCard.svelte";
    import TealPlayGroupCard from "./TealPlayGroupCard.svelte";
    import NpmxLikeCard from "./NpmxLikeCard.svelte";
    import UnknownRecordCard from "./UnknownRecordCard.svelte";

    type Props = { entry: FeedEntry };

    let { entry }: Props = $props();
</script>

{#if entry.kind === "bsky"}
    <BlueskyPostCard post={entry.post} />
{:else if entry.kind === "tangled-star"}
    <TangledStarCard uri={entry.uri} repo={entry.repo} record={entry.record} />
{:else if entry.kind === "teal-play"}
    <TealPlayCard uri={entry.uri} repo={entry.repo} record={entry.record} />
{:else if entry.kind === "teal-play-group"}
    <TealPlayGroupCard repo={entry.repo} entries={entry.entries} />
{:else if entry.kind === "npmx-like"}
    <NpmxLikeCard uri={entry.uri} repo={entry.repo} record={entry.record} />
{:else}
    <UnknownRecordCard
        uri={entry.uri}
        repo={entry.repo}
        nsid={entry.nsid}
        record={entry.record}
    />
{/if}
