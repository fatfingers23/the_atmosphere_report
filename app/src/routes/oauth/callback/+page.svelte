<script lang="ts">
    import { onMount } from "svelte";
    import { goto } from "$app/navigation";
    import { resolve } from "$app/paths";
    import { finalizeLogin } from "$lib/oauth";
    import { setActiveDid } from "$lib/auth.svelte";

    let error = $state<string | null>(null);

    onMount(async () => {
        try {
            const { session } = await finalizeLogin();
            setActiveDid(session.info.sub);
            await goto(resolve("/feed"));
        } catch (e) {
            error = e instanceof Error ? e.message : String(e);
        }
    });
</script>

<div class="flex min-h-[70vh] items-center justify-center px-4">
    {#if error}
        <div class="card bg-base-100 w-full max-w-md shadow-xl">
            <div class="card-body">
                <div class="alert alert-error">
                    <span>{error}</span>
                </div>
                <a class="btn btn-primary mt-4" href={resolve("/login")}
                    >Back to login</a
                >
            </div>
        </div>
    {:else}
        <div class="flex flex-col items-center gap-4">
            <span class="loading loading-spinner loading-lg"></span>
            <p>Finishing sign-in…</p>
        </div>
    {/if}
</div>
