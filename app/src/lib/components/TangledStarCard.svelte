<script lang="ts">
    import type { Did } from "@atcute/lexicons";

    type Props = {
        uri: string;
        repo: Did;
        record: unknown;
    };

    let { uri, repo, record }: Props = $props();

    type StarShape = {
        subject?: { did?: string };
        createdAt?: string;
    };

    const r = $derived(record as StarShape);
    const subjectDid = $derived(
        typeof r?.subject?.did === "string" ? r.subject.did : null,
    );
    const createdAt = $derived(
        typeof r?.createdAt === "string" ? r.createdAt : null,
    );
</script>

<div class="card bg-base-100 border border-base-300">
    <div class="card-body p-4">
        <div class="flex items-center gap-2">
            <span class="badge badge-primary">tangled · star</span>
            <span class="font-mono text-xs opacity-60 truncate">{repo}</span>
        </div>
        <p class="mt-2 text-sm">
            Starred a repo
            {#if subjectDid}
                <span class="font-mono text-xs opacity-70 break-all"
                    >— {subjectDid}</span
                >
            {/if}
        </p>
        {#if createdAt}
            <div class="text-xs opacity-50 mt-1">{createdAt}</div>
        {/if}
        <div class="text-xs opacity-40 font-mono break-all">{uri}</div>
    </div>
</div>
