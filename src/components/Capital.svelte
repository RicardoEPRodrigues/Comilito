<script lang="ts">
  // A decorated capital, as at the start of a chapter in an illuminated manuscript: the first
  // letter of a name in the display font, on a coloured square. `live` uses the accent colour
  // (what's playing). Otherwise the square is tinted by its letter (decision 0082), so scenes
  // that start alike look alike and a long list is easier to scan. Hidden when "Decorated
  // capitals" is off.
  let { name, size = 46, live = false }: { name: string; size?: number; live?: boolean } = $props();
  const letter = $derived((name.trim()[0] ?? "?").toUpperCase());

  // Eight muted pigments. Each is only mixed into the theme's gold (35%), so the tiles stay in
  // the theme's colours, light or dark, and its text colour still reads on them.
  const HUES = ["#b5563c", "#b8892f", "#7d8a3a", "#5e8a6b", "#3f7f86", "#4f6a96", "#85507f", "#a8506a"];
  /** Letters in alphabetical order take the hues in turn (A, I, Q, Y share one); "É" counts as
   *  "E". Anything else (digits, other scripts) goes by its character code. */
  const hue = $derived.by(() => {
    const base = letter.normalize("NFD")[0];
    const code = base >= "A" && base <= "Z" ? base.charCodeAt(0) - 65 : (base.codePointAt(0) ?? 0);
    return HUES[code % HUES.length];
  });
</script>

<span
  class="capital display"
  class:live
  style:--hue={hue}
  style:width="{size}px"
  style:height="{size}px"
  style:font-size="{size * 0.72}px"
  aria-hidden="true"
>
  {letter}
</span>

<style>
  .capital {
    flex: none;
    display: inline-grid;
    place-items: center;
    background: color-mix(in srgb, var(--hue) 35%, var(--gold));
    color: var(--text);
    border-radius: 2px;
    line-height: 1;
    padding-top: 0.06em;
  }
  .capital.live {
    background: var(--accent);
    color: var(--accent-text);
  }
  :global(:root.no-capitals) .capital {
    display: none;
  }
</style>
