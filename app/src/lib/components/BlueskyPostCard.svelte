<script lang="ts">
    import type { BskyPostView } from "$lib/feed";

    type Props = {
        post: BskyPostView;
    };

    let { post }: Props = $props();

    const author = $derived(post.author);
    const text = $derived.by(() => {
        const r = post.record as { text?: unknown };
        return typeof r?.text === "string" ? r.text : "";
    });
    const displayName = $derived(author.displayName ?? author.handle);
</script>

<div class="card bg-base-100 border border-base-300">
    <div class="card-body p-4">
        <div class="flex items-center gap-3">
            {#if author.avatar}
                <img
                    src={author.avatar}
                    alt={`${displayName} avatar`}
                    class="h-10 w-10 rounded-full"
                />
            {:else}
                <div class="h-10 w-10 rounded-full bg-base-300"></div>
            {/if}
            <div class="flex flex-col min-w-0">
                <span class="font-semibold truncate">{displayName}</span>
                <span class="text-xs opacity-60 truncate">@{author.handle}</span
                >
            </div>
            <span class="badge badge-info badge-sm ml-auto">bsky</span>
        </div>
        {#if text}
            <p class="mt-2 whitespace-pre-wrap text-sm">{text}</p>
        {/if}
    </div>
</div>
