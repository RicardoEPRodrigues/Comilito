<script lang="ts">
  // About Comilito: author links and acknowledgements. Keep in sync with CREDITS.md.
  import { fitText } from "../lib/fit";
  import { onMount } from "svelte";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import { api } from "../lib/api";
  import { FileText, RotateCcw } from "@lucide/svelte";
  import icon from "../../src-tauri/icons/128x128@2x.png";
  import { openLogs, restartInterface, run } from "../lib/store.svelte";
  import Modal from "./Modal.svelte";

  let { onclose }: { onclose: () => void } = $props();

  let version = $state("");
  onMount(async () => {
    version = (await run(api.appVersion())) ?? "";
  });

  const CC_BY_3 = "https://creativecommons.org/licenses/by/3.0/";
  const CC0_1 = "https://creativecommons.org/publicdomain/zero/1.0/";

  /** Links open in the system browser; a plain <a href> would try to navigate the app itself. */
  function open(e: MouseEvent, url: string) {
    e.preventDefault();
    run(openUrl(url));
  }
</script>

<!-- A snippet is a reusable piece of markup inside this component, like a small local function. -->
{#snippet link(url: string, text: string)}
  <a href={url} onclick={(e) => open(e, url)}>{text}</a>
{/snippet}

<Modal title="About Comilito" {onclose}>
  <section class="intro">
    <img src={icon} alt="" width="96" height="96" />
    <h1 class="display" use:fitText>Comilito</h1>
    <p class="muted">Version {version}</p>
    <p class="logs">
      <button onclick={() => openLogs("events")}><FileText size={13} />See logs</button>
      <button onclick={() => openLogs("errors")}><FileText size={13} />See error log</button>
      <button title="Reloads the windows; the project stays open and the sound keeps playing" onclick={restartInterface}><RotateCcw size={13} />Restart the interface</button>
    </p>
    <p>A soundboard and mixer for game masters of tabletop role-playing games, such as Dungeons &amp; Dragons.</p>
    <p>
      Made by Ricardo Rodrigues ·
      {@render link("https://colorcrow.me/", "colorcrow.me")} ·
      {@render link("https://github.com/RicardoEPRodrigues", "GitHub")}
    </p>
  </section>

  <section>
    <h2>Made with AI</h2>
    <p class="ai">
      Comilito was created with the help of AI: most of its code and documentation were written
      by {@render link("https://www.anthropic.com/claude", "Claude")} (Anthropic), through Claude Code,
      with Ricardo Rodrigues directing the design, making the decisions and testing the app.
    </p>
  </section>

  <section>
    <h2>Acknowledgements</h2>

    <h3>Sample media</h3>
    <ul>
      <li>
        Music: <em>The Old Tower Inn</em>, <em>Minstrel Dance</em>, <em>Exploration</em>, <em>Battle</em>
        and <em>Victory Theme</em> by
        {@render link("https://opengameart.org/content/cc0-audio-uploader-randommind", "RandomMind")},
        from OpenGameArt. {@render link(CC0_1, "CC0 1.0")}.
      </li>
      <li>
        {@render link("https://opengameart.org/content/fireplace-sound-loop", "Fireplace Sound Loop")} by PagDev,
        from OpenGameArt. {@render link(CC0_1, "CC0 1.0")}.
      </li>
      <li>
        Door, coins, creak and blade sounds from {@render link("https://kenney.nl/assets/rpg-audio", "RPG Audio")}
        by Kenney. {@render link(CC0_1, "CC0 1.0")}.
      </li>
      <li>
        {@render link("https://soundbible.com/2217-Heavy-Rain-Wind.html", "Heavy Rain Wind")} by Daniel Simion,
        from SoundBible. {@render link(CC_BY_3, "CC BY 3.0")}.
      </li>
      <li>
        {@render link("https://soundbible.com/2206-Tolling-Bell.html", "Tolling Bell")} by Daniel Simion,
        from SoundBible. {@render link(CC_BY_3, "CC BY 3.0")}.
      </li>
      <li>
        {@render link("https://commons.wikimedia.org/wiki/File:White_candle_video.webm", "White candle video")} by
        Jahobr, from Wikimedia Commons. {@render link(CC0_1, "CC0 1.0")}.
      </li>
      <li>
        Paintings: <em>Hunters in the Snow</em> by Pieter Bruegel the Elder, <em>Abbey in the Oakwood</em> by
        Caspar David Friedrich, and Gustave Doré's engraving of the gate of Hell for Dante's <em>Inferno</em>,
        from {@render link("https://commons.wikimedia.org/", "Wikimedia Commons")}. Public domain.
      </li>
    </ul>
    <p class="muted note">
      Files were renamed, the audio re-encoded to a lower bitrate and the pictures scaled down, to
      keep the app small. Nothing else was changed.
    </p>

    <h3>Images</h3>
    <ul>
      <li>
        The app icon, a skeletal pale horse in the style of medieval manuscript illumination, is original
        artwork generated with AI in {@render link("https://pen.dev", "Pencil")}.
      </li>
      <li>Interface symbols are Unicode emoji, drawn by your system's fonts.</li>
    </ul>

    <h3>Inspiration</h3>
    <ul>
      <li>
        {@render link("https://github.com/ilyaly/ascapes-mixer", "Ascapes Mixer")} by ilyaly (MIT).
      </li>
      <li>{@render link("https://github.com/carolinabras/dnd-soundboard", "dnd-soundboard")} by carolinabras.</li>
      <li>Comilito is an independent implementation, not a fork of either.</li>
    </ul>

    <h3>Built with</h3>
    <ul>
      <li>
        {@render link("https://tauri.app", "Tauri")},
        {@render link("https://github.com/tesselode/kira", "kira")} (audio),
        {@render link("https://github.com/pdeljanov/Symphonia", "Symphonia")} (decoding),
        {@render link("https://svelte.dev", "Svelte")},
        {@render link("https://lucide.dev", "Lucide")} icons (ISC), the UnifrakturMaguntia, Grenze Gotisch,
        Pirata One, MedievalSharp and Inter fonts (SIL Open Font Licence, via
        {@render link("https://fontsource.org", "Fontsource")}), and other open-source libraries listed in
        <code>Cargo.toml</code> and <code>package.json</code>, each under its own licence.
      </li>
    </ul>
  </section>
</Modal>

<style>
  .intro {
    text-align: center;
  }
  .intro img {
    border-radius: 18px;
  }
  h1 {
    font-size: 2.6rem;
  }
  .intro p {
    margin: 0.3rem 0;
  }
  .intro .logs {
    display: flex;
    justify-content: center;
    flex-wrap: wrap;
    gap: 0.5rem;
  }
  h3 {
    font-size: 0.95rem;
    margin-top: 0.8rem;
  }
  ul {
    margin: 0.3rem 0;
    padding-left: 1.2rem;
    display: flex;
    flex-direction: column;
    gap: 0.3rem;
    user-select: text;
  }
  a {
    color: var(--accent);
  }
  .ai {
    margin: 0.3rem 0 0;
    user-select: text;
  }
  .note {
    margin: 0.2rem 0 0;
    font-size: 0.85rem;
  }
</style>
