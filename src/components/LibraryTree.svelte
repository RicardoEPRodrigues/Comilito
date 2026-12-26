<script lang="ts">
  // Left column of the Library workspace (decision 0018): search with a filter menu (decision
  // 0081), "All sounds", then each category with its folders (real subfolders of audio/<category>/). Drop sounds on a folder to move them
  // there, or drag a folder onto another (or onto its category) to move it inside. The
  // downloads queue sits at the bottom. With video on, two tabs at the top (decision 0039):
  // Sounds (the three audio categories) and Videos (ambience videos and video effects), each
  // with its own filters. A filter combines with the selected shelf or folder, and the counts
  // show what's left in each.
  import { fitText } from "../lib/fit";
  import { SHELF_ICONS } from "../lib/icons";
  import {
    AudioLines,
    ChevronDown,
    ChevronRight,
    ChevronsDownUp,
    ChevronsUpDown,
    CircleCheck,
    CircleDashed,
    DoorOpen,
    FilePlus,
    Film,
    Image as ImageIcon,
    Folder,
    FolderOpen,
    FolderInput,
    FolderPlus,
    History,
    Library,
    Link,
    List,
    Pencil,
    Plus,
    RotateCcw,
    Search,
    Star,
    Trash2,
    TriangleAlert,
    X,
  } from "@lucide/svelte";
  import type { Component } from "svelte";
  import { api } from "../lib/api";
  import { addSoundFiles, dropOnFolder, folderAcceptsDrop, foldersOf, moveFolder, moveTargets, newFolder } from "../lib/actions";
  import { addVideoFiles, folderOfVideo, isVideoShelf, kindOf, kindOfShelf, VIDEO_SHELVES, videoEnabled, videoPassesFilter } from "../lib/video";
  import { fold } from "../lib/motion";
  import { askText, folderOf, notify, remember, run, ui, type LibraryTab, type SmartList } from "../lib/store.svelte";
  import { scenesUsingEnvironment } from "../lib/environments";
  import { CATEGORIES, type Shelf } from "../lib/types";
  import { openMenu, type MenuItem } from "./ContextMenu.svelte";
  import Downloads from "./Downloads.svelte";
  import FilterButton from "./FilterButton.svelte";
  import { findSounds, type Filter } from "../lib/library";

  const snapshot = $derived(ui.snapshot!);
  const project = $derived(snapshot.project!);
  const lib = ui.library;

  const ICONS = SHELF_ICONS;
  /** The Videos tab is open (only while video is on). */
  const videosTab = $derived(videoEnabled() && ui.libraryTab === "videos");
  /** The shelves of the open tab. */
  const SHELVES = $derived<{ id: Shelf; label: string }[]>(videosTab ? VIDEO_SHELVES : CATEGORIES);
  const shelfLabel = (shelf: Shelf) => [...CATEGORIES, ...VIDEO_SHELVES].find((s) => s.id === shelf)?.label ?? shelf;
  const FILTERS = $derived<{ id: SmartList; label: string; icon: Component }[]>([
    { id: "all", label: "Everything", icon: videosTab ? Film : Library },
    // Images shown as videos (decision 0074).
    ...(videosTab ? [{ id: "images" as const, label: "Only images", icon: ImageIcon }] : []),
    { id: "favourites", label: "Favourites", icon: Star },
    { id: "recent", label: "Recent", icon: History },
    { id: "unused", label: "Unused", icon: CircleDashed },
    ...(videosTab ? [{ id: "mayNotPlay" as const, label: "May not play", icon: TriangleAlert }] : []),
    { id: "missing", label: "Missing files", icon: TriangleAlert },
  ]);
  /** Problems worth a warning: missing files, or videos that may not play. */
  const warns = (id: SmartList) => (id === "missing" || id === "mayNotPlay") && smartCount(id) > 0;
  const filterMenu = $derived.by((): MenuItem[] => [
    ...FILTERS.map(
      (f): MenuItem => ({
        label: f.label,
        icon: f.icon,
        danger: warns(f.id),
        checked: lib.smart === f.id,
        hint: String(smartCount(f.id)),
        action: () => setFilter(f.id),
      }),
    ),
    "separator",
    // Combines with the filters above: what's left in the selected shelf or folder and the
    // folders inside it, in one list.
    { label: "Ignore folders", icon: List, checked: lib.flat, action: () => (lib.flat = !lib.flat) },
    ...(lib.smart !== "all" || lib.search || lib.flat
      ? (["separator", { label: "Show everything", icon: X, action: () => ((lib.search = ""), (lib.flat = false), setFilter("all")) }] as MenuItem[])
      : []),
  ]);
  const problems = $derived(FILTERS.filter((f) => warns(f.id)));

  function setFilter(id: SmartList) {
    lib.smart = id;
    lib.cropping = false;
  }

  /** Switching tabs starts from the tab's "All". Leaving an environment being edited asks
   *  about its unsaved changes first. */
  async function setTab(tab: LibraryTab) {
    if (ui.libraryTab === tab) return;
    if (ui.libraryTab === "environments") {
      if (ui.guard && !(await ui.guard())) return;
      // Listening through an environment stops with the tab.
      if (ui.environments.playing) {
        ui.environments.playing = null;
        run(api.stopPreview());
      }
    }
    ui.libraryTab = tab;
    remember("libraryTab", tab);
    lib.smart = "all";
    lib.category = null;
    lib.folder = null;
    lib.selected = [];
    lib.cropping = false;
  }

  // ---- The Environments tab (decision 0089) ----
  const envTab = $derived(ui.libraryTab === "environments");
  const envs = ui.environments;
  const environments = $derived(project.environments ?? []);
  const envUsed = $derived(environments.filter((e) => scenesUsingEnvironment(project, e.id).length > 0).length);
  const ENV_FILTERS = $derived([
    { id: "all" as const, label: "All environments", icon: DoorOpen, count: environments.length },
    { id: "used" as const, label: "In scenes", icon: CircleCheck, count: envUsed },
    { id: "unused" as const, label: "Unused", icon: CircleDashed, count: environments.length - envUsed },
  ]);
  const builtinCount = $derived(snapshot.builtinEnvironments.length);
  const builtinsMissing = $derived(snapshot.builtinEnvironments.filter((id) => !environments.some((e) => e.id === id)).length);

  async function newEnvironment() {
    if (ui.guard && !(await ui.guard())) return;
    const id = await run(api.createEnvironment(null));
    if (id) {
      envs.show = "all";
      envs.search = "";
      envs.selected = id;
    }
  }
  async function restoreEnvironments() {
    const count = await run(api.restoreEnvironments());
    if (count !== undefined) notify(count ? `Restored ${count} environment${count === 1 ? "" : "s"}.` : "Every built-in environment is already here.");
  }

  /** The three tabs: the open one shows its name and count, the others only their icon (the
   *  column is too narrow for three names). Videos only while video is on. */
  const TABS = $derived(
    [
      { id: "sounds" as const, label: "Sounds", icon: AudioLines, count: project.sounds.length },
      ...(videoEnabled() ? [{ id: "videos" as const, label: "Videos", icon: Film, count: project.videos?.length ?? 0 }] : []),
      { id: "environments" as const, label: "Environments", icon: DoorOpen, count: environments.length },
    ],
  );
  /** The open tab, as shown (Videos falls back to Sounds while video is off). */
  const shownTab = $derived<LibraryTab>(envTab ? "environments" : videosTab ? "videos" : "sounds");

  const used = $derived.by(() => {
    const ids = new Set<string>();
    for (const s of project.scenes) {
      s.music?.tracks.forEach((t) => ids.add(t));
      s.ambience.forEach((l) => ids.add(l.sound));
      s.effects.forEach((e) => ids.add(e));
    }
    return ids;
  });
  const cutoff = Date.now() - 30 * 24 * 3600 * 1000;
  function smartCount(id: SmartList): number {
    if (videosTab) return videoSmartCount(id);
    const s = project.sounds;
    switch (id) {
      case "all":
        return s.length;
      case "favourites":
        return s.filter((x) => x.favourite).length;
      case "recent":
        return s.filter((x) => x.lastUsed && Date.parse(x.lastUsed) >= cutoff).length;
      case "unused":
        return s.filter((x) => !used.has(x.id)).length;
      case "missing":
        return project.sounds.filter((x) => snapshot.missing.includes(x.id)).length;
      default:
        return 0;
    }
  }

  function videoSmartCount(id: SmartList): number {
    return (project.videos ?? []).filter((v) => videoPassesFilter(v, id, missingSet)).length;
  }

  /** What passes the filter, so the counts show what's left in each shelf and folder. */
  const missingSet = $derived(new Set(snapshot.missing));
  const passingSounds = $derived(lib.smart === "all" ? project.sounds : findSounds(project, snapshot.missing, { filter: lib.smart as Filter }));
  const passingVideos = $derived((project.videos ?? []).filter((v) => videoPassesFilter(v, lib.smart, missingSet)));

  function countIn(category: Shelf, folder: string | null) {
    const inFolder = (f: string) => folder === null || f === folder || f.startsWith(`${folder}/`);
    if (isVideoShelf(category)) {
      const kind = kindOfShelf(category);
      return passingVideos.filter((v) => kindOf(v) === kind && inFolder(folderOfVideo(v))).length;
    }
    return passingSounds.filter((s) => s.category === category && inFolder(folderOf(s))).length;
  }

  /** "All sounds" (or "All videos"): every shelf, still filtered. */
  function selectEverything() {
    lib.category = null;
    lib.folder = null;
    lib.cropping = false;
  }

  function selectFolder(category: Shelf, folder: string | null) {
    lib.category = category;
    lib.folder = folder;
    lib.cropping = false;
  }

  function isOpen(category: Shelf) {
    return !ui.collapsed.includes(`tree:${category}`);
  }
  function toggle(category: Shelf) {
    toggleKey(`tree:${category}`);
  }
  function toggleKey(key: string) {
    ui.collapsed = ui.collapsed.includes(key) ? ui.collapsed.filter((k) => k !== key) : [...ui.collapsed, key];
    remember("collapsed", ui.collapsed);
  }

  // Folders with subfolders fold too. Folders are a flat, sorted list ("A", "A/B", "A/B/C"),
  // so a folder's subfolders are the ones whose path starts with its own plus "/".
  /** How far a foldable folder starts further left, so its chevron sits in front of the folder
   *  icon and the icons of all folders at one depth still line up: the chevron plus the gap. */
  const CHEV_REM = 0.85 + 0.5;
  const folderKey = (category: Shelf, folder: string) => `tree:${category}:${folder}`;
  function hasSubfolders(category: Shelf, folder: string) {
    return foldersOf(category).some((f) => f.startsWith(`${folder}/`));
  }
  function isFolderOpen(category: Shelf, folder: string) {
    return !ui.collapsed.includes(folderKey(category, folder));
  }
  /** True when a folder above this one is folded, so this one isn't shown. */
  function insideFolded(category: Shelf, folder: string) {
    const parts = folder.split("/");
    for (let i = 1; i < parts.length; i++) {
      if (!isFolderOpen(category, parts.slice(0, i).join("/"))) return true;
    }
    return false;
  }

  /** Opens (or folds) every shelf of the open tab and every folder in them. */
  function foldAll(fold: boolean) {
    const shelves = SHELVES.map((c) => c.id);
    const keys = shelves.flatMap((c) => [`tree:${c}`, ...foldersOf(c).map((f) => folderKey(c, f))]);
    // Exact keys, not prefixes: "tree:ambience" is a prefix of "tree:ambienceVideo".
    const others = ui.collapsed.filter((k) => !keys.includes(k));
    ui.collapsed = fold ? [...others, ...keys] : others;
    remember("collapsed", ui.collapsed);
  }

  async function renameFolder(category: Shelf, folder: string) {
    const parts = folder.split("/");
    const name = await askText("Rename folder", "Name", parts[parts.length - 1]);
    if (!name) return;
    const to = [...parts.slice(0, -1), name].join("/");
    await run(api.renameFolder(category, folder, to));
    if (lib.category === category && lib.folder === folder) lib.folder = to;
  }

  async function deleteFolder(category: Shelf, folder: string) {
    await run(api.deleteFolder(category, folder));
    if (lib.category === category && lib.folder === folder) lib.folder = null;
  }

  function addFromUrl(category: Shelf, folder: string) {
    ui.editing = { kind: "addUrl", target: { category, folder } };
  }

  /** "Add files…" picks audio or video files, depending on the shelf. */
  function addFilesTo(category: Shelf, folder: string | null) {
    if (isVideoShelf(category)) return addVideoFiles(kindOfShelf(category), folder);
    if (category === "music" || category === "ambience" || category === "effects") return addSoundFiles(category, folder);
  }

  function folderMenu(category: Shelf, folder: string): MenuItem[] {
    const label = shelfLabel(category);
    const targets = moveTargets(category, folder);
    return [
      { label: "Add files here…", icon: FilePlus, action: () => addFilesTo(category, folder) },
      { label: "Add from URL here…", icon: Link, action: () => addFromUrl(category, folder) },
      { label: "New folder inside…", icon: FolderPlus, action: () => newFolder(category, folder) },
      { label: "Rename…", icon: Pencil, action: () => renameFolder(category, folder) },
      {
        label: "Move to",
        icon: FolderInput,
        disabled: targets.length === 0,
        submenu: targets.map((t) => ({
          label: t === "" ? `${label} (top level)` : t,
          action: () => moveFolder(category, folder, t),
        })),
      },
      { label: "Show in file manager", icon: FolderOpen, action: () => run(api.openAudioFolder(category, folder)) },
      "separator",
      { label: "Delete (if empty)", icon: Trash2, danger: true, action: () => deleteFolder(category, folder) },
    ];
  }

  function categoryMenu(category: Shelf): MenuItem[] {
    return [
      { label: "Add files…", icon: FilePlus, action: () => addFilesTo(category, null) },
      { label: "Add from URL…", icon: Link, action: () => addFromUrl(category, "") },
      { label: "New folder…", icon: FolderPlus, action: () => newFolder(category) },
      { label: "Show in file manager", icon: FolderOpen, action: () => run(api.openAudioFolder(category, null)) },
    ];
  }

  // Dropping sounds on a folder (or category) moves them there; so does dropping a folder,
  // within its own category (a folder's sounds can't change category by being dragged).
  let dropTarget = $state<string | null>(null);
  function dragOver(e: DragEvent, category: Shelf, folder: string) {
    if (!folderAcceptsDrop(category, folder)) return;
    e.preventDefault();
    if (e.dataTransfer) e.dataTransfer.dropEffect = "move";
    dropTarget = `${category}:${folder}`;
  }
  function folderDragStart(e: DragEvent, category: Shelf, folder: string) {
    ui.drag = { kind: "folder", category, folder };
    e.dataTransfer?.setData("text/plain", folder);
    // As for sounds: WebKit refuses a drop unless "move" is allowed.
    if (e.dataTransfer) e.dataTransfer.effectAllowed = "copyMove";
  }
  async function drop(e: DragEvent, category: Shelf, folder: string) {
    if (!folderAcceptsDrop(category, folder)) return;
    e.preventDefault();
    dropTarget = null;
    await dropOnFolder(category, folder);
  }

  /** Where "Add files" and "New folder" go when no shelf is selected: Ambience, or Ambience
   *  videos on the Videos tab. */
  const defaultShelf = $derived<Shelf>(videosTab ? "ambienceVideo" : "ambience");

  function addFiles() {
    addFilesTo(lib.category ?? defaultShelf, lib.category ? lib.folder : null);
  }
</script>

<aside data-tour="library-tree">
  <div class="head">
    <h2 class="display" use:fitText>Library</h2>
    <span class="count">{TABS.find((t) => t.id === shownTab)?.count ?? 0}</span>
  </div>
  <div class="tabs" role="tablist">
    {#each TABS as tab (tab.id)}
      {@const on = shownTab === tab.id}
      <button role="tab" data-tour="{tab.id}-tab" class:on aria-selected={on} title={on ? undefined : `${tab.label} (${tab.count})`} onclick={() => setTab(tab.id)}>
        <tab.icon size={13} />
        {#if on}{tab.label}<span class="n">{tab.count}</span>{/if}
      </button>
    {/each}
  </div>
  {#if envTab}
    <div class="actions">
      <button onclick={newEnvironment}><Plus size={13} />New environment</button>
    </div>
    <div class="find">
      <label class="search">
        <Search size={14} />
        <input data-library-search bind:value={envs.search} placeholder="Search environments" />
      </label>
    </div>
    <div class="scroll">
      <div class="group">
        {#each ENV_FILTERS as f (f.id)}
          <button class="node strong" class:selected={envs.show === f.id} onclick={() => (envs.show = f.id)}>
            <f.icon size={14} /><span class="label">{f.label}</span><span class="n">{f.count}</span>
          </button>
        {/each}
      </div>
      <div class="divider"><hr /></div>
      <p class="note">
        Every project starts with the same {builtinCount}. Edit them freely: Restore brings back any you
        deleted, as they first were.
      </p>
      <button class="restore" disabled={builtinsMissing === 0} title={builtinsMissing ? `${builtinsMissing} missing` : "None is missing"} onclick={restoreEnvironments}>
        <RotateCcw size={13} />Restore built-ins
      </button>
    </div>
  {:else}
  <div class="actions">
    <button onclick={addFiles} title={videosTab ? "Copy video files into the project" : "Copy audio files into the project"}><FilePlus size={13} />Add files</button>
    <button onclick={() => (ui.editing = { kind: "addUrl" })}><Link size={13} />From URL</button>
    <button class="icon framed" title="Open the audio folder in the file manager" onclick={() => run(api.openAudioFolder(lib.category, lib.category ? lib.folder : null))}>
      <FolderOpen size={15} />
    </button>
  </div>
  <div class="find">
    <label class="search">
      <Search size={14} />
      <input data-library-search bind:value={lib.search} placeholder="Search name or #tag" />
    </label>
    <FilterButton active={lib.smart !== "all" || lib.flat} items={filterMenu} />
  </div>

  <div class="scroll">
    <div class="group">
      <button class="node strong" class:selected={lib.category === null} onclick={selectEverything}>
        {#if videosTab}<Film size={14} />{:else}<Library size={14} />{/if}
        <span class="label">{videosTab ? "All videos" : "All sounds"}</span>
        <span class="n">{videosTab ? passingVideos.length : passingSounds.length}</span>
      </button>
      <!-- Missing files (or videos that may not play) stay visible without opening the menu. -->
      {#each problems as f (f.id)}
        <button class="node warn" class:selected={lib.smart === f.id} title="Show only these" onclick={() => setFilter(lib.smart === f.id ? "all" : f.id)}>
          <f.icon size={14} /><span class="label">{f.label}</span><span class="n">{smartCount(f.id)}</span>
        </button>
      {/each}
    </div>
    <div class="divider">
      <hr />
      <button class="icon" title="Expand all" onclick={() => foldAll(false)}><ChevronsUpDown size={14} /></button>
      <button class="icon" title="Collapse all" onclick={() => foldAll(true)}><ChevronsDownUp size={14} /></button>
    </div>
    <div class="group">
      {#each SHELVES as c (c.id)}
        {@const Icon = ICONS[c.id]}
        {@const open = isOpen(c.id)}
        <button
          class="node strong"
          class:selected={lib.category === c.id && lib.folder === null}
          class:drop={dropTarget === `${c.id}:` || ui.fileDropTarget === `${c.id}:`}
          data-drop-category={c.id}
          data-drop-folder=""
          onclick={() => selectFolder(c.id, null)}
          oncontextmenu={(e) => openMenu(e, categoryMenu(c.id), c.label)}
          ondragover={(e) => dragOver(e, c.id, "")}
          ondragleave={() => (dropTarget = null)}
          ondrop={(e) => drop(e, c.id, "")}
        >
          <span class="chev" role="presentation" onclick={(e) => (e.stopPropagation(), toggle(c.id))}>
            {#if open}<ChevronDown size={13} />{:else}<ChevronRight size={13} />{/if}
          </span>
          <Icon size={14} /><span class="label">{c.label}</span><span class="n">{countIn(c.id, null)}</span>
        </button>
        {#if open}
          <div class="folders" transition:fold>
            {#each foldersOf(c.id).filter((f) => !insideFolded(c.id, f)) as folder (folder)}
              {@const parts = folder.split("/")}
              {@const selected = lib.category === c.id && lib.folder === folder}
              {@const foldable = hasSubfolders(c.id, folder)}
              {@const folderOpen = isFolderOpen(c.id, folder)}
              <button
                class="node"
                class:selected
                class:drop={dropTarget === `${c.id}:${folder}` || ui.fileDropTarget === `${c.id}:${folder}`}
                data-drop-category={c.id}
                data-drop-folder={folder}
                style:padding-left="{1.7 + (parts.length - 1) * 0.9 - (foldable ? CHEV_REM : 0)}rem"
                onclick={() => selectFolder(c.id, folder)}
                oncontextmenu={(e) => openMenu(e, folderMenu(c.id, folder), parts[parts.length - 1])}
                draggable="true"
                ondragstart={(e) => folderDragStart(e, c.id, folder)}
                ondragend={() => ((ui.drag = null), (dropTarget = null))}
                ondragover={(e) => dragOver(e, c.id, folder)}
                ondragleave={() => (dropTarget = null)}
                ondrop={(e) => drop(e, c.id, folder)}
              >
                {#if foldable}
                  <span class="chev" role="presentation" title={folderOpen ? "Fold" : "Unfold"} onclick={(e) => (e.stopPropagation(), toggleKey(folderKey(c.id, folder)))}>
                    {#if folderOpen}<ChevronDown size={13} />{:else}<ChevronRight size={13} />{/if}
                  </span>
                {/if}
                {#if selected}<FolderOpen size={14} />{:else}<Folder size={14} />{/if}
                <span class="label">{parts[parts.length - 1]}</span><span class="n">{countIn(c.id, folder)}</span>
              </button>
            {/each}
          </div>
        {/if}
      {/each}
      <button class="node new" onclick={() => newFolder(lib.category ?? defaultShelf, lib.category ? lib.folder : null)}>
        <FolderPlus size={13} /><span class="label">New folder{lib.category ? "" : ` (in ${shelfLabel(defaultShelf)})`}</span>
      </button>
    </div>
  </div>
  {/if}

  <Downloads />
</aside>

<style>
  aside {
    width: 17.5rem;
    flex: none;
    background: var(--side-bg);
    color: var(--side-text);
    display: flex;
    flex-direction: column;
    gap: 0.7rem;
    padding: 1.1rem 0.9rem 0.9rem;
    min-height: 0;
  }
  .head {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    padding: 0 0.2rem;
  }
  h2 {
    font-size: 1.9rem;
  }
  .count {
    font-size: 0.75rem;
    color: var(--side-muted);
  }
  .tabs {
    display: flex;
    border: 1px solid var(--side-muted);
    border-radius: var(--radius);
    overflow: hidden;
  }
  /* The open tab takes the room; the others shrink to their icon. */
  .tabs button {
    flex: none;
    width: 2.4rem;
    justify-content: center;
    gap: 0.35rem;
    border: none;
    border-radius: 0;
    padding: 0.4rem 0.3rem;
    font-size: 0.62rem;
    color: var(--side-text);
  }
  .tabs button.on {
    flex: 1;
    width: auto;
    background: var(--accent);
    color: var(--accent-text);
  }
  /* The count takes its tab's colour (the general `.n` below is the side panel's muted text,
     which disappears on the accent of the open tab). */
  .tabs .n {
    font-size: 0.65rem;
    color: inherit;
    opacity: 0.75;
  }
  .actions {
    display: flex;
    gap: 0.4rem;
  }
  .actions button {
    flex: 1;
    justify-content: center;
    border-color: var(--side-text);
    padding: 0.4rem 0.3rem;
    font-size: 0.62rem;
  }
  .note {
    font-size: 0.75rem;
    line-height: 1.45;
    color: var(--side-muted);
    margin: 0 0.3rem 0.6rem;
  }
  .restore {
    margin: 0 0.3rem;
    border-color: var(--side-muted);
    color: var(--side-text);
    font-size: 0.62rem;
    padding: 0.35rem 0.6rem;
  }
  .actions .framed {
    flex: none;
    border: 1px solid var(--side-text);
    padding: 0.35rem;
  }
  .find {
    display: flex;
    gap: 0.4rem;
  }
  .search {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 0.45rem;
    border: 1px solid var(--side-muted);
    border-radius: var(--radius);
    padding: 0 0.55rem;
    color: var(--side-muted);
  }
  .search input {
    flex: 1;
    border: none;
    background: transparent;
    padding: 0.4rem 0;
    color: var(--side-text);
    outline: none;
  }
  .scroll {
    flex: 1;
    overflow: auto;
    min-height: 0;
    /* WebKitGTK draws overlay scrollbars on top of the content, which hid the counts at the
       right edge; keep that strip clear (as in the Library drawer). */
    padding-right: 0.7rem;
  }
  .group,
  .folders {
    display: flex;
    flex-direction: column;
    gap: 1px;
  }
  .divider {
    display: flex;
    align-items: center;
    gap: 0.1rem;
    margin: 0.3rem 0;
  }
  hr {
    flex: 1;
    border: none;
    border-top: 1px solid color-mix(in srgb, var(--side-muted) 45%, transparent);
    margin: 0 0.4rem 0 0.2rem;
  }
  .divider .icon {
    color: var(--side-muted);
    padding: 0.15rem;
  }
  .node {
    border: none;
    justify-content: flex-start;
    gap: 0.5rem;
    padding: 0.38rem 0.5rem;
    text-transform: none;
    letter-spacing: 0;
    font-weight: 400;
    font-size: 0.85rem;
    color: var(--side-text);
    width: 100%;
  }
  .node.strong {
    font-weight: 600;
    padding-left: 0.2rem;
  }
  .node.selected {
    background: var(--accent);
    color: var(--accent-text);
  }
  .node.selected .n {
    color: var(--accent-text);
  }
  .node.drop {
    outline: 2px dashed var(--accent);
    outline-offset: -2px;
  }
  .node.warn:not(.selected) {
    color: var(--warn);
  }
  .node.new {
    color: var(--side-muted);
    font-size: 0.8rem;
    padding-left: 0.5rem;
  }
  .chev {
    display: inline-flex;
    flex: none;
    width: 0.85rem;
    opacity: 0.7;
  }
  .label {
    flex: 1;
    text-align: left;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .n {
    font-size: 0.72rem;
    color: var(--side-muted);
  }
</style>
