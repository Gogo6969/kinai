<script lang="ts">
  /**
   * A large look at a picture waiting in the composer (2026-12-20). The
   * composer chip's thumbnail is far too small to tell whether the RIGHT
   * screenshot was pasted, and once it is sent it is too late.
   *
   * Fit-to-space first. Clicking the picture zooms in like a magnifying
   * glass — to its real pixels, or 2× when it already fits — keeping the
   * clicked spot in view; clicking again goes back to fit. Esc closes,
   * ←/→ step through several pictures, Remove drops a wrong one.
   *
   * `inline` draws it inside the quick-ask overlay's own small window
   * (which grows to fit) instead of covering the main window. Esc is
   * caught before the overlay's own window-level Esc, so it closes the
   * preview, not the overlay.
   */
  import { onMount, tick } from 'svelte';
  import { X, ZoomIn, ZoomOut, Trash2, ChevronLeft, ChevronRight } from '@lucide/svelte';
  import type { Attachment } from '$lib/api';

  interface Props {
    images: Attachment[];
    index: number;
    inline?: boolean;
    onclose: () => void;
    onindex: (i: number) => void;
    onremove?: (att: Attachment) => void;
  }
  let { images, index, inline = false, onclose, onindex, onremove }: Props = $props();

  const att = $derived(images[Math.max(0, Math.min(index, images.length - 1))]);
  let natural = $state<{ w: number; h: number } | null>(null);
  let zoomed = $state(false);
  let zoomScale = $state(1);
  let scroller = $state<HTMLDivElement | null>(null);
  let root = $state<HTMLDivElement | null>(null);

  // Another picture starts at "fit" and is measured afresh. Keyed on the
  // picture itself, not on the array (a new array every time the parent
  // re-derives it must not reset the zoom).
  $effect(() => {
    void att?.data_url;
    zoomed = false;
    natural = null;
  });

  function step(by: number) {
    if (images.length < 2) return;
    onindex((index + by + images.length) % images.length);
  }

  function onKey(e: KeyboardEvent) {
    if (e.key === 'Escape') {
      e.preventDefault();
      e.stopPropagation();
      onclose();
      return;
    }
    if (e.key !== 'ArrowLeft' && e.key !== 'ArrowRight') return;
    // In the overlay the message box stays usable next to the preview:
    // arrows typed there move the caret, they do not flip pictures.
    const t = e.target as HTMLElement | null;
    if (t?.closest('textarea, input, [contenteditable="true"]')) return;
    if (images.length < 2) return;
    e.preventDefault();
    e.stopPropagation();
    step(e.key === 'ArrowLeft' ? -1 : 1);
  }

  onMount(() => {
    const before = document.activeElement as HTMLElement | null;
    // Capture phase: runs before the overlay's window-level Esc handler,
    // which would otherwise hide the whole overlay.
    window.addEventListener('keydown', onKey, true);
    root?.focus();
    return () => {
      window.removeEventListener('keydown', onKey, true);
      // Give focus back only if it would otherwise be lost with the
      // preview — the parent may already have put it in the message box.
      const now = document.activeElement;
      const lost = !now || now === document.body || !!root?.contains(now);
      if (lost && before?.isConnected) before.focus();
    };
  });

  /** Zoom in on the spot at (fx, fy), each 0..1 across the picture. */
  async function zoomAt(fx: number, fy: number) {
    if (!natural || !scroller) return;
    const fit = Math.min(1, scroller.clientWidth / natural.w, scroller.clientHeight / natural.h);
    zoomScale = fit < 1 ? 1 : 2;
    zoomed = true;
    await tick();
    scroller.scrollLeft = fx * natural.w * zoomScale - scroller.clientWidth / 2;
    scroller.scrollTop = fy * natural.h * zoomScale - scroller.clientHeight / 2;
  }

  function onAreaClick(e: MouseEvent) {
    if (e.target instanceof HTMLImageElement) {
      if (zoomed) {
        zoomed = false;
        return;
      }
      // Where the picture was clicked, so that spot stays in view.
      const r = e.target.getBoundingClientRect();
      void zoomAt(
        r.width ? (e.clientX - r.left) / r.width : 0.5,
        r.height ? (e.clientY - r.top) / r.height : 0.5
      );
    } else if (!inline && !zoomed && e.target === e.currentTarget) {
      // Empty space around a fitted picture closes, like any lightbox.
      onclose();
    }
  }

  function sizeText(a: Attachment): string {
    const u = a.data_url ?? '';
    const comma = u.indexOf(',');
    if (comma < 0 || !u.slice(0, comma).includes(';base64')) return '';
    const pad = u.endsWith('==') ? 2 : u.endsWith('=') ? 1 : 0;
    const bytes = Math.max(0, Math.floor(((u.length - comma - 1) * 3) / 4) - pad);
    if (bytes >= 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
    return `${Math.max(1, Math.round(bytes / 1024))} KB`;
  }

  // The full-window view sits on a dark backdrop in BOTH themes, so its
  // text uses colours the light theme does not remap.
  const textMain = $derived(inline ? 'text-white/80' : 'text-white');
  const textDim = $derived(inline ? 'text-white/50' : 'text-slate-300');
  const btn = $derived(
    inline
      ? 'inline-flex items-center gap-1 h-7 px-2 rounded-md text-xs text-white/70 hover:text-white hover:bg-white/10 transition-colors'
      : 'inline-flex items-center gap-1.5 h-8 px-2.5 rounded-md text-xs text-slate-200 hover:text-white hover:bg-white/10 transition-colors'
  );
</script>

{#if att?.data_url}
  <div
    bind:this={root}
    tabindex="-1"
    role="presentation"
    class={inline
      ? 'mx-5 mb-3 h-[440px] rounded-xl border border-white/10 bg-black/30 flex flex-col overflow-hidden outline-none'
      : 'fixed inset-0 z-[100] bg-black/85 backdrop-blur-sm flex flex-col animate-fade-in outline-none'}
    onclick={(e) => {
      if (!inline && e.target === e.currentTarget) onclose();
    }}
    onkeydown={(e) => {
      if (e.key === 'Escape') {
        e.preventDefault();
        onclose();
      }
    }}
  >
    <div
      role="dialog"
      aria-modal={inline ? undefined : 'true'}
      aria-label="Picture preview"
      class="flex flex-col h-full min-h-0"
    >
      <div class="flex items-center gap-3 {inline ? 'px-3 py-1.5' : 'px-4 py-2'} text-xs">
        <span class="truncate font-medium {textMain}" title={att.name ?? ''}>
          {att.name ?? 'Picture'}
        </span>
        <span class="whitespace-nowrap {textDim}">
          {[natural ? `${natural.w} × ${natural.h} px` : '', sizeText(att), zoomed ? `${zoomScale * 100}%` : '']
            .filter(Boolean)
            .join(' · ')}
        </span>
        {#if images.length > 1}
          <span class="whitespace-nowrap {textDim}">{index + 1} of {images.length}</span>
        {/if}
        <div class="ml-auto flex items-center gap-1">
          <button
            type="button"
            class={btn}
            onclick={() => {
              if (zoomed) zoomed = false;
              else void zoomAt(0.5, 0.5);
            }}
            title={zoomed ? 'Show the whole picture' : 'Zoom in (or click the picture where you want to look)'}
          >
            {#if zoomed}<ZoomOut size={14} /> Fit{:else}<ZoomIn size={14} /> Zoom in{/if}
          </button>
          {#if onremove}
            <button
              type="button"
              class={btn}
              onclick={() => onremove(att)}
              title="Wrong picture? Remove it from the message"
            >
              <Trash2 size={14} /> Remove
            </button>
          {/if}
          <button type="button" class={btn} onclick={onclose} aria-label="Close the preview" title="Close (Esc)">
            <X size={14} />
          </button>
        </div>
      </div>

      <div class="relative flex-1 min-h-0">
        <div
          bind:this={scroller}
          role="presentation"
          class="absolute inset-0 {zoomed ? 'overflow-auto flex' : 'overflow-hidden'}"
          onclick={onAreaClick}
          onkeydown={() => {}}
        >
          {#key att.data_url}
            <img
              src={att.data_url}
              alt={att.name ?? 'Picture'}
              draggable="false"
              onload={(e) => {
                const i = e.currentTarget as HTMLImageElement;
                natural = { w: i.naturalWidth, h: i.naturalHeight };
              }}
              class={zoomed
                ? 'm-auto max-w-none select-none cursor-zoom-out'
                : 'absolute inset-0 m-auto max-w-full max-h-full select-none cursor-zoom-in'}
              style={zoomed && natural
                ? `width:${natural.w * zoomScale}px;height:${natural.h * zoomScale}px`
                : undefined}
            />
          {/key}
        </div>
        {#if images.length > 1}
          <button
            type="button"
            class="absolute left-2 top-1/2 -translate-y-1/2 w-9 h-9 grid place-items-center rounded-full bg-black/60 text-white hover:bg-black/80"
            onclick={() => step(-1)}
            aria-label="Previous picture"
          >
            <ChevronLeft size={18} />
          </button>
          <button
            type="button"
            class="absolute right-2 top-1/2 -translate-y-1/2 w-9 h-9 grid place-items-center rounded-full bg-black/60 text-white hover:bg-black/80"
            onclick={() => step(1)}
            aria-label="Next picture"
          >
            <ChevronRight size={18} />
          </button>
        {/if}
      </div>
    </div>
  </div>
{/if}
