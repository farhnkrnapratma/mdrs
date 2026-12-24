<!--
SPDX-FileCopyrightText: 2026 Farhan Kurnia Pratama

SPDX-License-Identifier: MIT OR Apache-2.0
-->

<script lang="ts">
  let { label = "Mdrs" }: { size?: string; label?: string } = $props();
</script>

<span class="inline-flex h-full items-center leading-none whitespace-nowrap font-semibold"
  >{label}</span
>
