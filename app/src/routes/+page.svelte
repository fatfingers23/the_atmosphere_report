<script lang="ts">
    import { resolve } from "$app/paths";
    import { auth } from "$lib/auth.svelte";
</script>

<div class="hero min-h-[70vh] bg-base-200">
    <div class="hero-content text-center">
        <div class="max-w-md">
            <h1 class="text-5xl font-bold">The Atmosphere Report</h1>
            <p class="py-6">A view into the atmosphere.</p>
            {#if auth.did}
                <a class="btn btn-primary" href={resolve("/account")}
                    >Go to your account</a
                >
            {:else}
                <a class="btn btn-primary" href={resolve("/login")}>Sign in</a>
            {/if}
        </div>
    </div>
</div>
