<script lang="ts">
    import "./layout.css";
    import favicon from "$lib/assets/favicon.svg";
    import "$lib/oauth";
    import { onMount } from "svelte";
    import { resolve } from "$app/paths";
    import { auth, loadFromStorage, setActiveDid } from "$lib/auth.svelte";
    import { resumeSession } from "$lib/oauth";

    let { children } = $props();

    onMount(async () => {
        loadFromStorage();
        if (auth.did) {
            try {
                await resumeSession(auth.did);
            } catch {
                setActiveDid(null);
            }
        }
    });
</script>

<svelte:head><link rel="icon" href={favicon} /></svelte:head>

<div class="navbar bg-base-100 shadow-sm">
    <div class="flex-1">
        <a class="btn btn-ghost text-xl" href={resolve("/")}
            >The Atmosphere Report</a
        >
    </div>
    <div class="flex-none gap-2">
        {#if auth.did}
            <a class="btn btn-ghost" href={resolve("/feed")}>Feed</a>
            <a
                class="btn btn-ghost font-mono text-xs"
                href={resolve("/account")}>{auth.did}</a
            >
            <!-- <a class="btn btn-ghost font-mono text-xs" href={resolve('/account')}>Me</a> -->
        {:else}
            <a class="btn btn-primary" href={resolve("/login")}>Sign in</a>
        {/if}
    </div>
</div>

{@render children()}
