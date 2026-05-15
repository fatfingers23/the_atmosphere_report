<script lang="ts">
    import type { Did } from "@atcute/lexicons";

    type Props = {
        uri: string;
        repo: Did;
        record: unknown;
    };

    let { uri, repo, record }: Props = $props();

    type LikeShape = {
        subjectRef?: string;
        createdAt?: string;
    };

    const r = $derived(record as LikeShape);
    const subjectRef = $derived(
        typeof r?.subjectRef === "string" ? r.subjectRef : null,
    );
    const createdAt = $derived(
        typeof r?.createdAt === "string" ? r.createdAt : null,
    );
</script>

<div class="card bg-base-100 border border-base-300">
    <div class="card-body p-4">
        <div class="flex items-center gap-2">
            <span class="badge badge-accent">npmx · like</span>
            <span class="font-mono text-xs opacity-60 truncate">{repo}</span>
        </div>
        <p class="mt-2 text-sm">
            Liked a package
            {#if subjectRef}
                <a
                    class="link link-primary break-all"
                    href={subjectRef}
                    target="_blank"
                    rel="noopener noreferrer"
                >
                    {subjectRef}
                </a>
            {/if}
        </p>
        {#if createdAt}
            <div class="text-xs opacity-50 mt-1">{createdAt}</div>
        {/if}
        <div class="text-xs opacity-40 font-mono break-all">{uri}</div>
    </div>
</div>
