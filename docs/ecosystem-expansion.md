# Ecosystem expansion scope

## Synthesis data
Scope: synthesizers, oscillators, sound generators. Records use `AudioEntity` with audio/control domain, signal behavior, routing, parameters, examples. Sources: official Strudel synthesis reference.

## Audio effects
Scope: effects and filters. Records use `AudioEntity` with audio_domain "effect"/"filter", parameters, routing.

## Samples and sample banks
Scope: samples, sample banks. Records use `AudioEntity` or `BasicEntity` with sample metadata; sample banks group samples.

## Tonal and xenharmonic data
Scope: notes, scales, chords, intervals, voicings, tuning systems. Records use `MusicTheoryEntity`.

## MIDI, OSC, Web Audio, soundfonts, Csound, serial, embedding
Scope: protocol/output backend records using `BasicEntity` or new domain types; define schemas before adding.

## External packages
Scope: additional npm packages beyond the current catalogue; reuse `PackageEntity`.

## Advanced concepts, recipes and workflows
Scope: concept, recipe, example, tutorial, workflow records using `BasicEntity`/`RecipeEntity`/`ExampleEntity`.

## Coverage measurement
`atlas dataset stats` currently reports the entity count only. Per-domain and per-verification-status coverage reports remain future work.