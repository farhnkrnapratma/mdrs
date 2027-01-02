<!--
SPDX-FileCopyrightText: 2026 Farhan Kurnia Pratama

SPDX-License-Identifier: MIT OR Apache-2.0
-->

<script lang="ts">
    import IconButton from '@docvelte/docvelte/ui/components/IconButton.svelte';
    import PlaygroundShell from '@docvelte/docvelte/ui/layout/PlaygroundShell.svelte';
    import { Copy, Link } from '@lucide/svelte';
    import { replaceState } from '$app/navigation';
    import MdrsHtml from '@docvelte/docvelte/dom/MdrsHtml.svelte';
    import CodeEditor from '@docvelte/editor/CodeEditor.svelte';
    import { onMount } from 'svelte';
    import Brand from '#lib/Brand.svelte';
    import { encodeSource, sharedSource } from '#lib/playground.ts';
    import { pageTitle, siteName, siteUrl } from '#lib/site.ts';
    import example from '../../../content/playground.mdrs?raw';

    type Engine = { renderMarkdown: (source: string) => string };

    let engine = $state<Engine>();
    let loadError = $state('');
    let code = $state(example.trimEnd());
    let html = $state('');
    let failure = $state('');
    let notice = $state('');

    onMount(() => {
        try {
            code = sharedSource(location.hash) ?? code;
        } catch {
            notice = 'The shared link could not be read.';
        }
        import('@mdrs/mdrs/lazy')
            .then(async lib => {
                await lib.load();
                engine = lib as unknown as Engine;
            })
            .catch((error: unknown) => {
                loadError = error instanceof Error ? error.message : String(error);
            });
    });

    $effect(() => {
        const lib = engine;
        if (!lib) return;
        const source = code;
        const timer = setTimeout(() => {
            try {
                html = lib.renderMarkdown(source);
                failure = '';
            } catch (error) {
                failure = error instanceof Error ? error.message : String(error);
            }
            replaceState(`#code=${encodeSource(source)}`, {});
        }, 120);
        return () => clearTimeout(timer);
    });

    function flash(text: string) {
        notice = text;
        setTimeout(() => (notice = ''), 1500);
    }

    async function copy(text: string, done: string) {
        try {
            await navigator.clipboard.writeText(text);
            flash(done);
        } catch {
            flash('Copying is not allowed here.');
        }
    }
</script>

<svelte:head>
    <title>{pageTitle('Playground')}</title>
    <meta
        name="description"
        content="Write MDRS in the browser and see the sanitized HTML it renders, with Mdrs." />
    <link
        rel="canonical"
        href="{siteUrl}/playground" />
</svelte:head>

<PlaygroundShell
    homeLabel="{siteName} home"
    title="{siteName} playground"
    sourceLabel="MDRS"
    outputLabel="Preview"
    storageKey="mdrs-playground-split">
    {#snippet brand()}<Brand size="1.6em" />{/snippet}
    {#snippet actions()}
        <IconButton
            ariaLabel="Copy link"
            tooltip="Copy link"
            tooltipPlacement="bottom"
            size="sm"
            onclick={() => copy(location.href, 'Link copied')}>
            <Link class="size-4" />
        </IconButton>
    {/snippet}
    {#snippet outputActions()}
        <IconButton
            ariaLabel="Copy HTML"
            tooltip="Copy HTML"
            tooltipPlacement="bottom"
            tooltipAlign="right"
            variant="ghost"
            size="xs"
            disabled={!html}
            onclick={() => copy(html, 'HTML copied')}>
            <Copy class="size-3.5" />
        </IconButton>
    {/snippet}
    {#snippet source()}
        <CodeEditor
            bind:value={code}
            language="mdrs"
            label="MDRS source"
            placeholder="Write MDRS here" />
    {/snippet}
    {#snippet output()}
        {#if engine}
            <div class="min-h-0 flex-1 overflow-auto">
                <MdrsHtml
                    html={html}
                    class="mdrs p-4" />
            </div>
        {:else}
            <p class="p-4 text-fg-muted">{loadError || 'Loading the renderer…'}</p>
        {/if}
    {/snippet}
    {#snippet status()}
        <p class={failure ? 'truncate text-fg-danger' : 'truncate'}>
            {failure || notice || (engine ? 'Rendered' : loadError || 'Loading the renderer…')}
        </p>
    {/snippet}
</PlaygroundShell>
