<script lang="ts">
  // Spelling help for a message box: a broken underline under each wrong
  // word, and a small popup with the likely correct word when the writer
  // clicks it. The X closes the popup and leaves the word alone from then on.
  //
  // The words come from the computer's own spell checker (api.spellCheck);
  // this component only draws. A <textarea> cannot style parts of its text,
  // so an invisible twin of the text lies exactly on top of it and carries
  // nothing but the underlines.
  import { tick, untrack } from 'svelte';
  import { api, type Misspelling } from '$lib/api';
  import { ignoreWord, isIgnored, rebase } from '$lib/spellcheck';
  import { X } from '@lucide/svelte';

  let {
    el,
    value,
    place = 'above',
  }: {
    /** The message box. */
    el: HTMLTextAreaElement | undefined;
    /** Its text. */
    value: string;
    /** Where the popup opens when both sides have room. */
    place?: 'above' | 'below';
  } = $props();

  let found = $state<Misspelling[]>([]);
  /** The text `found` belongs to. */
  let checkedText = '';
  /** Bumped when a word is ignored, so the underlines redraw. */
  let ignoredRev = $state(0);
  /** End of the word being typed right now — not underlined until left. */
  let typingEnd = $state<number | null>(null);

  let twinEl: HTMLDivElement | undefined = $state();
  let box = $state({ left: 0, top: 0, width: 0, height: 0 });
  let twinStyle = $state('');

  let popup = $state<{
    word: string;
    start: number;
    len: number;
    x: number;
    y: number;
    below: boolean;
    ideas: string[] | null;
  } | null>(null);

  let timer: ReturnType<typeof setTimeout> | undefined;
  let run = 0;

  // ---- finding the wrong words -----------------------------------------

  $effect(() => {
    const text = value;
    // Keep the underlines we have under the right letters while typing,
    // until the checker has looked at the new text.
    // (`found` is read untracked: this effect must run for a new text only,
    // not again for its own result.)
    if (text !== checkedText) {
      found = rebase(untrack(() => found), checkedText, text);
      checkedText = text;
    }
    popup = null;
    clearTimeout(timer);
    if (!text.trim()) {
      found = [];
      return;
    }
    const mine = ++run;
    timer = setTimeout(async () => {
      let res: Misspelling[] = [];
      try {
        res = (await api.spellCheck(text)) ?? [];
      } catch {
        res = []; // no checker on this computer: no underlines
      }
      if (mine !== run || text !== checkedText) return;
      found = res;
    }, 350);
    return () => clearTimeout(timer);
  });

  const shown = $derived.by(() => {
    void ignoredRev;
    return found.filter(
      (m) => !isIgnored(m.word) && !(typingEnd !== null && m.start + m.len === typingEnd),
    );
  });

  /** The text cut into plain and underlined pieces for the twin. */
  const pieces = $derived.by(() => {
    const out: { text: string; mark: boolean; start: number }[] = [];
    let at = 0;
    for (const m of shown) {
      if (m.start < at || m.start + m.len > value.length) continue;
      if (m.start > at) out.push({ text: value.slice(at, m.start), mark: false, start: at });
      out.push({ text: value.slice(m.start, m.start + m.len), mark: true, start: m.start });
      at = m.start + m.len;
    }
    out.push({ text: value.slice(at) + '​', mark: false, start: at });
    return out;
  });

  // ---- keeping the twin exactly on the message box ---------------------

  function measure() {
    if (!el) return;
    const cs = getComputedStyle(el);
    box = {
      left: el.offsetLeft + el.clientLeft,
      top: el.offsetTop + el.clientTop,
      // clientWidth leaves out a scrollbar, so the twin wraps where the
      // message box wraps.
      width: el.clientWidth,
      height: el.clientHeight,
    };
    twinStyle = [
      `font-family:${cs.fontFamily}`,
      `font-size:${cs.fontSize}`,
      `font-weight:${cs.fontWeight}`,
      `font-style:${cs.fontStyle}`,
      `font-variant-ligatures:${cs.fontVariantLigatures}`,
      `font-feature-settings:${cs.fontFeatureSettings}`,
      `letter-spacing:${cs.letterSpacing}`,
      `word-spacing:${cs.wordSpacing}`,
      `line-height:${cs.lineHeight}`,
      `text-indent:${cs.textIndent}`,
      `text-align:${cs.textAlign}`,
      `tab-size:${cs.tabSize}`,
      `padding:${cs.paddingTop} ${cs.paddingRight} ${cs.paddingBottom} ${cs.paddingLeft}`,
    ].join(';');
    syncScroll();
  }

  function syncScroll() {
    if (el && twinEl) twinEl.scrollTop = el.scrollTop;
  }

  let typingTimer: ReturnType<typeof setTimeout> | undefined;

  function onInput() {
    if (!el) return;
    typingEnd = el.selectionStart === el.selectionEnd ? el.selectionStart : null;
    // A pause means the word is finished, also without a space after it —
    // otherwise the last word of a prompt would never get its underline.
    clearTimeout(typingTimer);
    typingTimer = setTimeout(() => (typingEnd = null), 1200);
  }

  function onCaretMove() {
    clearTimeout(typingTimer);
    typingEnd = null;
  }

  $effect(() => {
    const box = el;
    if (!box) return;
    untrack(measure);
    const ro = new ResizeObserver(measure);
    ro.observe(box);
    const onKey = (e: KeyboardEvent) => {
      if (e.key.startsWith('Arrow') || e.key === 'Home' || e.key === 'End') onCaretMove();
      if (popup && e.key === 'Escape') {
        e.preventDefault();
        e.stopImmediatePropagation();
        popup = null;
      }
    };
    const onBlur = () => (typingEnd = null);
    box.addEventListener('scroll', syncScroll);
    box.addEventListener('input', onInput);
    box.addEventListener('click', onClick);
    // Capture: the message box's own key handler must not see the Escape
    // that only closes this popup (it would clear a command being typed).
    box.addEventListener('keydown', onKey, true);
    box.addEventListener('blur', onBlur);
    window.addEventListener('resize', measure);
    return () => {
      clearTimeout(typingTimer);
      ro.disconnect();
      box.removeEventListener('scroll', syncScroll);
      box.removeEventListener('input', onInput);
      box.removeEventListener('click', onClick);
      box.removeEventListener('keydown', onKey, true);
      box.removeEventListener('blur', onBlur);
      window.removeEventListener('resize', measure);
    };
  });

  // The text grew or shrank: the box may have changed height.
  $effect(() => {
    void value;
    tick().then(() => untrack(measure));
  });

  // ---- the popup -------------------------------------------------------

  async function onClick() {
    if (!el || el.selectionStart !== el.selectionEnd) return;
    typingEnd = null;
    const pos = el.selectionStart;
    const hit = found.find((m) => pos >= m.start && pos <= m.start + m.len && !isIgnored(m.word));
    if (!hit) {
      popup = null;
      return;
    }
    await tick(); // the word may only now have got its underline
    const mark = twinEl?.querySelector<HTMLElement>(`[data-start="${hit.start}"]`);
    const r = (mark ?? el).getBoundingClientRect();
    const roomAbove = r.top;
    const roomBelow = window.innerHeight - r.bottom;
    const below = place === 'below' ? roomBelow >= 56 || roomBelow >= roomAbove : roomAbove < 56 && roomBelow > roomAbove;
    popup = {
      word: hit.word,
      start: hit.start,
      len: hit.len,
      x: Math.max(8, Math.min(r.left - 6, window.innerWidth - 340)),
      y: below ? r.bottom + 6 : r.top - 6,
      below,
      ideas: null,
    };
    const asked = hit.word;
    let ideas: string[] = [];
    try {
      ideas = (await api.spellSuggest(value, hit.start, hit.len)) ?? [];
    } catch {
      ideas = [];
    }
    if (popup && popup.word === asked) popup.ideas = ideas;
  }

  function accept(idea: string) {
    if (!el || !popup) return;
    const { start, len } = popup;
    popup = null;
    el.focus();
    el.setSelectionRange(start, start + len);
    // insertText keeps the box's own undo (Cmd/Ctrl+Z brings the old word
    // back) and reports the change like typing does.
    let done = false;
    try {
      done = document.execCommand('insertText', false, idea);
    } catch {
      done = false;
    }
    if (!done) {
      el.setRangeText(idea, start, start + len, 'end');
      el.dispatchEvent(new Event('input', { bubbles: true }));
    }
    typingEnd = null;
  }

  function ignore() {
    if (!popup) return;
    ignoreWord(popup.word);
    ignoredRev += 1;
    popup = null;
    el?.focus();
  }

  /** The popup is drawn on the page itself: inside the message bar, an
   *  ancestor with a backdrop filter would shift a fixed position. */
  function onPage(node: HTMLElement) {
    document.body.appendChild(node);
    return { destroy: () => node.remove() };
  }

  function onWindowDown(e: MouseEvent) {
    if (!popup) return;
    const t = e.target as Node | null;
    if (t && (t === el || (t as HTMLElement).closest?.('[data-spell-popup]'))) return;
    popup = null;
  }
</script>

<svelte:window onmousedown={onWindowDown} />

<div
  bind:this={twinEl}
  aria-hidden="true"
  class="spell-twin"
  style="left:{box.left}px; top:{box.top}px; width:{box.width}px; height:{box.height}px; {twinStyle}"
>{#each pieces as p (p.start + ':' + p.mark)}{#if p.mark}<span class="spell-mark" data-start={p.start}>{p.text}</span>{:else}{p.text}{/if}{/each}</div>

{#if popup}
  <div
    use:onPage
    data-spell-popup
    role="dialog"
    aria-label="Spelling"
    class="spell-popup kin-glass"
    style="left:{popup.x}px; {popup.below ? `top:${popup.y}px` : `bottom:${window.innerHeight - popup.y}px`}"
  >
    {#if popup.ideas === null}
      <span class="spell-note">…</span>
    {:else if popup.ideas.length === 0}
      <span class="spell-note">No suggestion</span>
    {:else}
      {#each popup.ideas as idea, i (idea)}
        <button
          type="button"
          class="spell-idea"
          class:spell-first={i === 0}
          title="Use this spelling"
          onclick={() => accept(idea)}
        >{idea}</button>
      {/each}
    {/if}
    <button type="button" class="spell-close" title="Leave the word as it is" aria-label="Leave the word as it is" onclick={ignore}>
      <X size={13} />
    </button>
  </div>
{/if}

<style>
  .spell-twin {
    position: absolute;
    box-sizing: border-box;
    margin: 0;
    border: 0;
    overflow: hidden;
    pointer-events: none;
    white-space: pre-wrap;
    overflow-wrap: break-word;
    color: transparent;
    /* Above the box's own text so the line shows; lets every click through. */
    z-index: 1;
  }
  .spell-mark {
    text-decoration-line: underline;
    text-decoration-style: dashed;
    text-decoration-color: #fb7185;
    text-decoration-thickness: 1.5px;
    text-underline-offset: 3px;
  }
  .spell-popup {
    position: fixed;
    z-index: 60;
    display: flex;
    align-items: center;
    gap: 4px;
    max-width: 332px;
    padding: 4px 4px 4px 6px;
    border-radius: 10px;
    font-size: 13px;
    line-height: 1.2;
    box-shadow: 0 8px 24px rgba(0, 0, 0, 0.45);
  }
  .spell-idea {
    padding: 4px 8px;
    border-radius: 7px;
    color: rgba(255, 255, 255, 0.8);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    max-width: 180px;
    flex-shrink: 0;
  }
  .spell-idea:hover {
    background: rgba(255, 255, 255, 0.1);
    color: #fff;
  }
  .spell-first {
    color: #5eead4;
    font-weight: 600;
  }
  .spell-note {
    padding: 4px 6px;
    color: rgba(255, 255, 255, 0.5);
  }
  .spell-close {
    display: grid;
    place-items: center;
    width: 22px;
    height: 22px;
    margin-left: 2px;
    border-radius: 6px;
    color: rgba(255, 255, 255, 0.5);
    flex-shrink: 0;
  }
  .spell-close:hover {
    background: rgba(255, 255, 255, 0.1);
    color: #fff;
  }
</style>
