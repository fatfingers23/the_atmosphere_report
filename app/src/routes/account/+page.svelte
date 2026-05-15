<script lang="ts">
    import { onMount } from "svelte";
    import { goto } from "$app/navigation";
    import { resolve } from "$app/paths";
    import type { Session } from "@atcute/oauth-browser-client";
    import { auth, setActiveDid } from "$lib/auth.svelte";
    import { resumeSession, signOut } from "$lib/oauth";

    let session = $state<Session | null>(null);
    let lastCheckedAt = $state<string | null>(null);
    let checking = $state(false);
    let error = $state<string | null>(null);

    const expiresLabel = $derived(
        session?.token.expires_at
            ? new Date(session.token.expires_at * 1000).toLocaleString()
            : "—",
    );

    async function check() {
        if (!auth.did) return;
        checking = true;
        error = null;
        try {
            const result = await resumeSession(auth.did);
            session = result.session;
            lastCheckedAt = new Date().toLocaleTimeString();
        } catch (e) {
            error = e instanceof Error ? e.message : String(e);
            session = null;
        } finally {
            checking = false;
        }
    }

    async function onSignOut() {
        if (!auth.did) return;
        const did = auth.did;
        await signOut(did);
        setActiveDid(null);
        await goto(resolve("/"));
    }

    onMount(async () => {
        if (!auth.did) {
            await goto(resolve("/login"));
            return;
        }
        await check();
    });
</script>

<div class="mx-auto max-w-2xl px-4 py-10">
    <div class="card bg-base-100 shadow-xl">
        <div class="card-body">
            <h1 class="card-title text-2xl">Account</h1>

            {#if error}
                <div class="alert alert-error">
                    <span>{error}</span>
                </div>
                <div class="card-actions">
                    <a class="btn btn-primary" href={resolve("/login")}
                        >Back to login</a
                    >
                </div>
            {:else if session}
                <div class="overflow-x-auto">
                    <table class="table">
                        <tbody>
                            <tr>
                                <th>DID</th>
                                <td class="font-mono break-all"
                                    >{session.info.sub}</td
                                >
                            </tr>
                            <tr>
                                <th>PDS</th>
                                <td class="font-mono break-all"
                                    >{session.info.aud}</td
                                >
                            </tr>
                            <tr>
                                <th>Scope</th>
                                <td class="font-mono">{session.token.scope}</td>
                            </tr>
                            <tr>
                                <th>Token expires</th>
                                <td>{expiresLabel}</td>
                            </tr>
                            <tr>
                                <th>Last checked</th>
                                <td>{lastCheckedAt ?? "—"}</td>
                            </tr>
                        </tbody>
                    </table>
                </div>

                <div class="card-actions mt-4 justify-end">
                    <button
                        class="btn btn-outline"
                        onclick={check}
                        disabled={checking}
                    >
                        {#if checking}
                            <span class="loading loading-spinner loading-sm"
                            ></span>
                        {/if}
                        Check session
                    </button>
                    <button class="btn btn-error" onclick={onSignOut}
                        >Sign out</button
                    >
                </div>
            {:else}
                <div class="flex items-center gap-2">
                    <span class="loading loading-spinner loading-sm"></span>
                    <span>Loading session…</span>
                </div>
            {/if}
        </div>
    </div>
</div>
