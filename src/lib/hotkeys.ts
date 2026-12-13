// Who a key belongs to. Scenes and effects share one set of keys (decision 0077), and the
// configurable shortcuts in Preferences come before both, so each editor warns when the key
// it's given is already taken.
//
// When a key is used twice anyway, App.svelte's onKeydown decides: the Preferences shortcut,
// then a scene, then an effect on the pad.
import { project, ui } from "./store.svelte";
import { kindOf } from "./video";

/** Names of what else uses `key` (letters match either case), leaving out `exceptId`. */
export function hotkeyUsers(key: string | undefined, exceptId: string): string[] {
  const p = project();
  if (!key || !p) return [];
  const same = (k: string | undefined) => !!k && k.toLowerCase() === key.toLowerCase();
  const users: string[] = [];
  const shortcuts = ui.prefs?.shortcuts;
  if (same(shortcuts?.removeTopScene)) users.push("Remove the top scene (Preferences)");
  if (same(shortcuts?.restartInterface)) users.push("Restart the interface (Preferences)");
  if (same(shortcuts?.toggleGrimoireWidth)) users.push("Widen or narrow the Grimoire (Preferences)");
  for (const s of p.scenes) if (s.id !== exceptId && same(s.hotkey)) users.push(`scene “${s.name}”`);
  for (const s of p.sounds) if (s.id !== exceptId && s.category === "effects" && same(s.hotkey)) users.push(`effect “${s.name}”`);
  for (const v of p.videos ?? []) if (v.id !== exceptId && kindOf(v) === "effect" && same(v.hotkey)) users.push(`video effect “${v.name}”`);
  return users;
}
