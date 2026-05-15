<script lang="ts">
    import { startLogin } from "$lib/oauth";

    let handle = $state("");
    let submitting = $state(false);
    let error = $state<string | null>(null);

    async function onSubmit(event: SubmitEvent) {
        event.preventDefault();
        const trimmed = handle.trim();
        if (!trimmed) return;
        submitting = true;
        error = null;
        try {
            await startLogin(trimmed);
        } catch (e) {
            error = e instanceof Error ? e.message : String(e);
            submitting = false;
        }
    }
</script>

<div class="flex min-h-[70vh] items-center justify-center px-4">
    <div class="card bg-base-100 w-full max-w-md shadow-xl">
        <div class="card-body">
            <h1 class="card-title justify-center text-3xl font-bold">
                The Atmosphere Report
            </h1>

            <form class="mt-4 flex flex-col gap-4" onsubmit={onSubmit}>
                <label class="floating-label">
                    <span>Atmosphere handle</span>
                    <input
                        type="text"
                        bind:value={handle}
                        placeholder="jcsalterego.bsky.social"
                        class="input input-bordered w-full"
                        autocomplete="username"
                        required
                    />
                </label>

                {#if error}
                    <div class="alert alert-error">
                        <span>{error}</span>
                    </div>
                {/if}

                <button
                    type="submit"
                    class="btn btn-primary"
                    disabled={submitting}
                >
                    {#if submitting}
                        <span class="loading loading-spinner loading-sm"></span>
                    {/if}
                    Sign in
                </button>
            </form>
        </div>
    </div>
</div>
