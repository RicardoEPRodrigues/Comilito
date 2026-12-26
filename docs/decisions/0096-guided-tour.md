# 0096. A guided tour on a sample project, offered at the first start

- Status: Accepted
- Date: 2026-12-26

## Context

Someone starting Comilito for the first time met an empty list of projects. The ideas that make
it work (scenes stacked in a Tapestry, the Grimoire, presets) aren't obvious from the screen, and
the sample project shows them only to someone who knows what to try.

## Options considered

- Pictures and text in a window: simple, but reading about a mix isn't hearing one, and
  screenshots go out of date.
- A tour that blocks everything except the next click: nobody gets lost, but it's tiresome, and
  any unexpected state gets it stuck.
- A tour over the working app: a highlight and a card, with things to try that tick when done.
- A tour library (driver.js, Shepherd): they do the highlight and the card, which are small here;
  the work is in the steps and in knowing when a task was done.

## Decision

- **A tour over the working app**, with no dependency: `lib/tour.ts` holds the steps,
  `Tour.svelte` draws the highlight and the card. The highlight lets everything through. Most
  steps have a task, which ticks when the app's state shows it was done; Next always works.
  Where the task leads to another part of the app (the Library, its Videos tab), doing it moves
  the tour on by itself.
- **On a project of its own.** `create_tour_project` makes one from the sample, called "Guided
  tour" (then "Guided tour (2)"...), so trying things never touches the user's projects, and
  taking the tour again starts fresh.
- **Offered once**, by a welcome at the first start (`welcomed` in the preferences). People who
  have already opened a project, having updated, aren't asked. **Take the tour**, under
  More on the home screen, starts it any time.
- It covers the Tapestry, scenes, the Grimoire, presets, effects, the mixer, the Library (drawer
  and workspace), and videos with their window. The mini player gets one sentence at the end.
  Video steps are left out when video is off.
- The offer to add the AppImage to the app menu (0065) waits until the welcome is answered and
  the tour is over.

## Consequences

- The steps name the sample's scenes, sounds and hotkeys: changing `sample.rs` means checking
  `tour.ts`. If something was renamed or removed, its task doesn't tick; the tour goes on.
- What the tour points at is marked with `data-tour` attributes, which have to move along when
  the layout changes. A missing one leaves the card in the middle, without a highlight.
- Each tour leaves a project of about 10 MB, until it's deleted.
- Restarting the interface (F5) ends the tour; its project stays open.
