<script lang="ts">
    import type { Did } from "@atcute/lexicons";

    type Props = {
        uri: string;
        repo: Did;
        nsid: string;
        record: unknown;
    };

    let { uri, repo, nsid, record }: Props = $props();

    const preview = $derived.by(() => {
        const json = JSON.stringify(record, null, 2);
        return json.length > 400 ? json.slice(0, 400) + "…" : json;
    });
</script>

<div class="card bg-base-100 border border-base-300">
    <div class="card-body p-4">
        <div class="flex items-center gap-2">
            <span class="badge badge-ghost">{nsid}</span>
            <span class="font-mono text-xs opacity-60 truncate">{repo}</span>
        </div>
        <pre
            class="mt-2 break-all whitespace-pre-wrap text-xs font-mono opacity-80">{preview}</pre>
        <div class="text-xs opacity-50 font-mono break-all">{uri}</div>
    </div>
</div>
