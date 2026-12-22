---
"global-hotkey": patch
---

On X11, resolve a hotkey's keysym to the key that produces it on the base level of the first group before falling back to other groups and levels, matching `XKeysymToKeycode`. Previously, with multiple layouts configured, a key that only produced the keysym through AltGr in another layout (e.g. `grave` on AltGr+7 in Serbian Latin) could be grabbed instead.
