# Strudel Atlas Reference

## Cycle

- ID: `concept.cycle`
- Type: `concept`

A cycle is the repeating time window into which pattern events are distributed.

## echo

- ID: `concept.learn.accumulation.echo`
- Type: `concept`

Superimpose and offset multiple times, gradually decreasing the velocity

## echoWith

- ID: `concept.learn.accumulation.echowith`
- Type: `concept`

Superimpose and offset multiple times, applying the given function each time.

## layer

- ID: `concept.learn.accumulation.layer`
- Type: `concept`

Layers the result of the given function(s). Like superimpose, but without the original pattern:

## off

- ID: `concept.learn.accumulation.off`
- Type: `concept`

Superimposes the function result on top of the original pattern, delayed by the given time.

## stut

- ID: `concept.learn.accumulation.stut`
- Type: `concept`

Deprecated. Like echo, but the last 2 parameters are flipped.

## superimpose

- ID: `concept.learn.accumulation.superimpose`
- Type: `concept`

Superimposes the result of the given function(s) on top of the original pattern:

## Write your own chained function

- ID: `concept.learn.code.write-your-own-chained-function`
- Type: `concept`

You can write your own chained function using register. Here’s the above chain but registered as a reusable, chained function.

Try adding .rev() after effectChain() to hear further effects added.

## chunk

- ID: `concept.learn.conditional-modifiers.chunk`
- Type: `concept`

Divides a pattern into a given number of parts, then cycles through those parts in turn, applying the given function to each part in turn (one part per cycle).

## chunkBack

- ID: `concept.learn.conditional-modifiers.chunkback`
- Type: `concept`

Like chunk, but cycles through the parts in reverse order. Known as chunk' in tidalcycles

## fastChunk

- ID: `concept.learn.conditional-modifiers.fastchunk`
- Type: `concept`

Like chunk, but the cycles of the source pattern aren't repeated
for each set of chunks.

## firstOf

- ID: `concept.learn.conditional-modifiers.firstof`
- Type: `concept`

Applies the given function every n cycles, starting from the first cycle.

## inhabit

- ID: `concept.learn.conditional-modifiers.inhabit`
- Type: `concept`

Picks patterns (or plain values) either from a list (by index) or a lookup table (by name).
Similar to pick, but cycles are squeezed into the target ('inhabited') pattern.

## inhabitmod

- ID: `concept.learn.conditional-modifiers.inhabitmod`
- Type: `concept`

The same as inhabit, but if you pick a number greater than the size of the list,
it wraps around, rather than sticking at the maximum value.
For example, if you pick the fifth pattern of a list of three, you'll get the
second one.

## lastOf

- ID: `concept.learn.conditional-modifiers.lastof`
- Type: `concept`

Applies the given function every n cycles, starting from the last cycle.

## pick

- ID: `concept.learn.conditional-modifiers.pick`
- Type: `concept`

Picks patterns (or plain values) either from a list (by index) or a lookup table (by name).
Similar to inhabit, but maintains the structure of the original patterns.
The lookup can also be a pattern of objects, such as a pattern of controls, in which case each of its events is used as the lookup table.

## pickF

- ID: `concept.learn.conditional-modifiers.pickf`
- Type: `concept`

pickF lets you use a pattern of numbers to pick which function to apply to another pattern.

## pickmod

- ID: `concept.learn.conditional-modifiers.pickmod`
- Type: `concept`

The same as pick, but if you pick a number greater than the size of the list,
it wraps around, rather than sticking at the maximum value.
For example, if you pick the fifth pattern of a list of three, you'll get the
second one.

## pickmodF

- ID: `concept.learn.conditional-modifiers.pickmodf`
- Type: `concept`

The same as pickF, but if you pick a number greater than the size of the functions list,
it wraps around, rather than sticking at the maximum value.

## pickmodReset

- ID: `concept.learn.conditional-modifiers.pickmodreset`
- Type: `concept`

The same as pickReset, but if you pick a number greater than the size of the list,
it wraps around, rather than sticking at the maximum value.

## pickmodRestart

- ID: `concept.learn.conditional-modifiers.pickmodrestart`
- Type: `concept`

The same as pickRestart, but if you pick a number greater than the size of the list,
it wraps around, rather than sticking at the maximum value.

## pickReset

- ID: `concept.learn.conditional-modifiers.pickreset`
- Type: `concept`

Similar to pick, but the choosen pattern is reset when its index is triggered.

## pickRestart

- ID: `concept.learn.conditional-modifiers.pickrestart`
- Type: `concept`

Similar to pick, but the choosen pattern is restarted when its index is triggered.

## reset

- ID: `concept.learn.conditional-modifiers.reset`
- Type: `concept`

Resets the pattern to the start of the cycle for each onset of the reset pattern.

## restart

- ID: `concept.learn.conditional-modifiers.restart`
- Type: `concept`

Restarts the pattern for each onset of the restart pattern.
While reset will only reset the current cycle, restart will start from cycle 0.

## squeeze

- ID: `concept.learn.conditional-modifiers.squeeze`
- Type: `concept`

Pick from the list of values (or patterns of values) via the index using the given
pattern of integers. The selected pattern will be compressed to fit the duration of the selecting event

## struct

- ID: `concept.learn.conditional-modifiers.struct`
- Type: `concept`

Applies the given structure to the pattern:

## when

- ID: `concept.learn.conditional-modifiers.when`
- Type: `concept`

Applies the given function whenever the given pattern is in a true state.

## adsr

- ID: `concept.learn.effects.adsr`
- Type: `concept`

ADSR envelope: Combination of Attack, Decay, Sustain, and Release.

## attack

- ID: `concept.learn.effects.attack`
- Type: `concept`

Amplitude envelope attack time: Specifies how long it takes for the sound to reach its peak value, relative to the onset.

## bpf

- ID: `concept.learn.effects.bpf`
- Type: `concept`

Sets the center frequency of the band-pass filter. When using mininotation, you
can also optionally supply the 'bpq' parameter separated by ':'.

## bpq

- ID: `concept.learn.effects.bpq`
- Type: `concept`

Sets the band-pass q-factor (resonance).

## coarse

- ID: `concept.learn.effects.coarse`
- Type: `concept`

Fake-resampling for lowering the sample rate. Caution: This effect seems to only work in chromium based browsers

## compressor

- ID: `concept.learn.effects.compressor`
- Type: `concept`

Dynamics Compressor. The params are compressor("threshold:ratio:knee:attack:release")
More info here

## Continuous changes

- ID: `concept.learn.effects.continuous-changes`
- Type: `concept`

As all of the above is triggered by a sound occurring, it is often the case that parameters may not be
modified continuously in time. For example,

Will not produce a continually LFO’d low-pass filter due to the tri only being sampled every time the note hits
(in this case the default of once per cycle). You can fake it by introducing more sound-generating events, e.g.:

Some parameters do induce continuous variations in time, though:

The ADSR curve (governed by attack, sustain, decay, release)

The pitch envelope curve (governed by penv and its associated ADSR)

The FM curve (fmenv)

The fil…

## decay

- ID: `concept.learn.effects.decay`
- Type: `concept`

Amplitude envelope decay time: the time it takes after the attack time to reach the sustain level.
Note that the decay is only audible if the sustain value is lower than 1.

## delay

- ID: `concept.learn.effects.delay-1`
- Type: `concept`

Sets the level of the delay signal.

When using mininotation, you can also optionally add the 'delaytime' and 'delayfeedback' parameter,
separated by ':'.

## delayfeedback

- ID: `concept.learn.effects.delayfeedback`
- Type: `concept`

Sets the level of the signal that is fed back into the delay.
Caution: Values >= 1 will result in a signal that gets louder and louder! Don't do it

## delaytime

- ID: `concept.learn.effects.delaytime`
- Type: `concept`

Sets the time of the delay effect in seconds.

## distort

- ID: `concept.learn.effects.distort`
- Type: `concept`

Wave shaping distortion. CAUTION: it can get loud.
Second option in optional array syntax (ex: ".9:.5") applies a postgain to the output. Third option sets the waveshaping type.
Most useful values are usually between 0 and 10 (depending on source gain). If you are feeling adventurous, you can turn it up to 11 and beyond ;)

## duckattack

- ID: `concept.learn.effects.duckattack`
- Type: `concept`

The time required for the ducked signal(s) to return to their normal volume.

Can vary across orbits with the ':' mininotation, e.g. duckonset("0:0.003").
Note: this requires first applying the effect to multiple orbits with e.g. duckorbit("2:3").

## duckdepth

- ID: `concept.learn.effects.duckdepth`
- Type: `concept`

The amount of ducking applied to target orbit

Can vary across orbits with the ':' mininotation, e.g. duckdepth("0.3:0.1").
Note: this requires first applying the effect to multiple orbits with e.g. duckorbit("2:3").

## duckorbit

- ID: `concept.learn.effects.duckorbit`
- Type: `concept`

Modulate the amplitude of an orbit to create a "sidechain" like effect.

Can be applied to multiple orbits with the ':' mininotation, e.g. duckorbit("2:3")

## ftype

- ID: `concept.learn.effects.ftype`
- Type: `concept`

Sets the filter type. The ladder filter is more aggressive. More types might be added in the future.

## gain

- ID: `concept.learn.effects.gain`
- Type: `concept`

Controls the gain by an exponential amount.

## hpf

- ID: `concept.learn.effects.hpf`
- Type: `concept`

Applies the cutoff frequency of the high-pass filter.

When using mininotation, you can also optionally add the 'hpq' parameter, separated by ':'.

## iresponse

- ID: `concept.learn.effects.iresponse`
- Type: `concept`

Sets the sample to use as an impulse response for the reverb.

## jux

- ID: `concept.learn.effects.jux`
- Type: `concept`

The jux function creates strange stereo effects, by applying a function to a pattern, but only in the right-hand channel.

## juxBy

- ID: `concept.learn.effects.juxby`
- Type: `concept`

Jux with adjustable stereo width. 0 = mono, 1 = full stereo.

## Local vs Global Effects

- ID: `concept.learn.effects.local-vs-global-effects`
- Type: `concept`

While the above listed “local” effects will always create a separate effects chain for each event,
global effects use the same chain for all events of the same orbit:

## lpattack

- ID: `concept.learn.effects.lpattack`
- Type: `concept`

Sets the attack duration for the lowpass filter envelope.

## lpdecay

- ID: `concept.learn.effects.lpdecay`
- Type: `concept`

Sets the decay duration for the lowpass filter envelope.

## lpenv

- ID: `concept.learn.effects.lpenv`
- Type: `concept`

Sets the lowpass filter envelope modulation depth.

## lpf

- ID: `concept.learn.effects.lpf`
- Type: `concept`

Applies the cutoff frequency of the low-pass filter.

When using mininotation, you can also optionally add the 'lpq' parameter, separated by ':'.

## lprelease

- ID: `concept.learn.effects.lprelease`
- Type: `concept`

Sets the release time for the lowpass filter envelope.

## lpsustain

- ID: `concept.learn.effects.lpsustain`
- Type: `concept`

Sets the sustain amplitude for the lowpass filter envelope.

## orbit

- ID: `concept.learn.effects.orbit`
- Type: `concept`

An orbit is a global parameter context for patterns. Patterns with the same orbit will share the same global effects.

## Orbits

- ID: `concept.learn.effects.orbits`
- Type: `concept`

Orbits are the way in which outputs are handled in Strudel. They also prescribe which delay and reverb to associate with the dry signal.
By default, all orbits are mixed down to channels 1 and 2 in stereo, however with the “Multi Channel Orbits” setting
(under Settings at the right) you can use them as individual 2 channel stereo outs (orbit i will be mapped to
to channels 2i and 2i + 1). You can then use routers like Blackhole 16 to retrieve and record all of the channels in a DAW for later processing.

The default orbit is 1 and it is set with orbit. You may send a sound to multiple orbits v…

## panchor

- ID: `concept.learn.effects.panchor`
- Type: `concept`

Sets the range anchor of the envelope:

anchor 0: range = [note, note + penv]

anchor 1: range = [note - penv, note]
If you don't set an anchor, the value will default to the psustain value.

## pcurve

- ID: `concept.learn.effects.pcurve`
- Type: `concept`

Curve of envelope. Defaults to linear. exponential is good for kicks

## penv

- ID: `concept.learn.effects.penv`
- Type: `concept`

Amount of pitch envelope. Negative values will flip the envelope.
If you don't set other pitch envelope controls, pattack:.2 will be the default.

## phaser

- ID: `concept.learn.effects.phaser-1`
- Type: `concept`

Phaser audio effect that approximates popular guitar pedals.

## phasercenter

- ID: `concept.learn.effects.phasercenter`
- Type: `concept`

The center frequency of the phaser in HZ. Defaults to 1000

## phaserdepth

- ID: `concept.learn.effects.phaserdepth`
- Type: `concept`

The amount the signal is affected by the phaser effect. Defaults to 0.75

## phasersweep

- ID: `concept.learn.effects.phasersweep`
- Type: `concept`

The frequency sweep range of the lfo for the phaser effect. Defaults to 2000

## postgain

- ID: `concept.learn.effects.postgain`
- Type: `concept`

Gain applied after all effects have been processed.

## release

- ID: `concept.learn.effects.release`
- Type: `concept`

Amplitude envelope release time: The time it takes after the offset to go from sustain level to zero.

## room

- ID: `concept.learn.effects.room`
- Type: `concept`

Sets the level of reverb.

When using mininotation, you can also optionally add the 'size' parameter, separated by ':'.

## roomdim

- ID: `concept.learn.effects.roomdim`
- Type: `concept`

Reverb lowpass frequency at -60dB (in hertz).
When this property is changed, the reverb will be recaculated, so only change this sparsely..

## roomfade

- ID: `concept.learn.effects.roomfade`
- Type: `concept`

Reverb fade time (in seconds).
When this property is changed, the reverb will be recaculated, so only change this sparsely..

## roomlp

- ID: `concept.learn.effects.roomlp`
- Type: `concept`

Reverb lowpass starting frequency (in hertz).
When this property is changed, the reverb will be recaculated, so only change this sparsely..

## roomsize

- ID: `concept.learn.effects.roomsize`
- Type: `concept`

Sets the room size of the reverb, see room.
When this property is changed, the reverb will be recaculated, so only change this sparsely..

## sustain

- ID: `concept.learn.effects.sustain`
- Type: `concept`

Amplitude envelope sustain level: The level which is reached after attack / decay, being sustained until the offset.

## tremolo

- ID: `concept.learn.effects.tremolo`
- Type: `concept`

Modulate the amplitude of a sound with a continuous waveform

## tremolophase

- ID: `concept.learn.effects.tremolophase`
- Type: `concept`

Alter the phase of the modulation waveform

## tremoloskew

- ID: `concept.learn.effects.tremoloskew`
- Type: `concept`

Alter the shape of the modulation waveform

## tremolosync

- ID: `concept.learn.effects.tremolosync`
- Type: `concept`

Modulate the amplitude of a sound with a continuous waveform

## velocity

- ID: `concept.learn.effects.velocity`
- Type: `concept`

Sets the velocity from 0 to 1. Is multiplied together with gain.

## vowel

- ID: `concept.learn.effects.vowel`
- Type: `concept`

Formant filter to make things sound like vowels.

## xfade

- ID: `concept.learn.effects.xfade`
- Type: `concept`

Cross-fades between left and right from 0 to 1:

0 = (full left, no right)

.5 = (both equal)

1 = (no left, full right)

## arrange

- ID: `concept.learn.factories.arrange`
- Type: `concept`

Allows to arrange multiple patterns together over multiple cycles.
Takes a variable number of arrays with two elements specifying the number of cycles and the pattern to use.

## binaryN

- ID: `concept.learn.factories.binaryn`
- Type: `concept`

Creates a binary pattern from a number, padded to n bits long.

## polymeter

- ID: `concept.learn.factories.polymeter`
- Type: `concept`

Experimental

Aligns the steps of the patterns, creating polymeters. The patterns are repeated until they all fit the cycle. For example, in the below the first pattern is repeated twice, and the second is repeated three times, to fit the lowest common multiple of six steps.

## run

- ID: `concept.learn.factories.run`
- Type: `concept`

A discrete pattern of numbers from 0 to n-1

## seq

- ID: `concept.learn.factories.seq`
- Type: `concept`

Like cat, but the items are crammed into one cycle.

## stack

- ID: `concept.learn.factories.stack`
- Type: `concept`

The given items are played at the same time at the same length.

## stepcat

- ID: `concept.learn.factories.stepcat`
- Type: `concept`

'Concatenates' patterns like fastcat, but proportional to a number of steps per cycle.
The steps can either be inferred from the pattern, or provided as a [length, pattern] pair.
Has the alias timecat.

## Can I create a new project based on Strudel?

- ID: `concept.learn.faq.can-i-create-a-new-project-based-on-strudel`
- Type: `concept`

Strudel is free/open source software, and we are always happy to see people making use of it within the following terms:

Please don’t use ‘strudel’ in the name of your project (e.g. strudel2000, foo-strudel), so people don’t assume it’s official strudel project. (If you’d like it to be an official strudel project, please check in with the community, e.g. on the discord chat.)

Please respect our AGPL license, which e.g. requires you to share/link to the source code of strudel, any modifications you’ve made to it, and the source code for the rest of your project if it integrates with strudel.…

## Can I use Strudel with AI/LLM tools?

- ID: `concept.learn.faq.can-i-use-strudel-with-aillm-tools`
- Type: `concept`

You are free to do what you like with Strudel, within the terms of the free/open source AGPLv3 license.
However as a community we are interested in exploring human creativity. AI is way over-hyped right now,
including by people with very shady motives. Many in the community are very wary of people training models
on their tunes that they’ve poured their love into. So please keep discussion and questions around AI and
LLMs to channels dedicated to the topic and be fully respectful of other people’s work.

Furthermore, tools like ChatGPT generally give wrong answers. Please don’t ask the communi…

## Can I use strudel with my IDE?

- ID: `concept.learn.faq.can-i-use-strudel-with-my-ide`
- Type: `concept`

Yes you can. There are experimental modes, made by community members, for several IDEs such as:

VS Code: Strudel VS: an experimental mode for Microsoft VSCode. A revived version of TidalStrudel, which is defunct.

nvim: strudel.nvim

## How can I arrange in Strudel using arrange or pick?

- ID: `concept.learn.faq.how-can-i-arrange-in-strudel-using-arrange-or-pick`
- Type: `concept`

Take Pachelbel’s Canon in D as an example which has 4 voices (one cello and 3 violins) which have repeating patterns, as seen in the link above.

The following snipped defines the patterns as constants which can then be used for the different voices. arrange takes multiple arguments, which are each a number of cycles and a pattern which is played for the number of cycles, wrapped in [] If the pattern is shorter than the number, it is repeated.

Alternatively, you can also put the different patterns for the violins into one single array (const violins = [violin_p1, violin_p2, violin_p3, violin_…

## How can I arrange in Strudel using mask?

- ID: `concept.learn.faq.how-can-i-arrange-in-strudel-using-mask`
- Type: `concept`

With mini-notation, using the <> and ! operators, you can try something like

It mutes a pattern for 24 cycles and plays it for 40. You would gain 64 cycles total, a multiple of 2/4/8 commonly used in western music.

If each cycle is a bar, as a starting point, you could write a mask like that for any pattern:

It mutes it throughout.

For arranging, you could add the same mask to each part and replace some zeroes with ones in your different masks to make parts play.

If you use .mask() on different patterns mess up your counting, then patterns do not align anymore.
On the other hand, doing th…

## How can I interface Strudel with my favorite music software? What can I do with it?

- ID: `concept.learn.faq.how-can-i-interface-strudel-with-my-favorite-music-software-what-can-i-do-with-it`
- Type: `concept`

Strudel can send MIDI and OSC, which are protocols for communicating musical information.

Other music software (or hardware!) can then listen to these messages and process them according to its capabilities.

A simple example would be to send livecoded audio to a DAW like Ardour on different tracks and then use it to mix them.

You could also send the MIDI of a sequenced pattern to Musescore and then have it transcribe your livecoded work as a musical score.

You could also send MIDI to your hardware synths, if you like their sound.

## How can I use my own samples?

- ID: `concept.learn.faq.how-can-i-use-my-own-samples`
- Type: `concept`

There are multiple ways to load your sample collection. Some methods are good for quick experimentation, some others are good to share your audio collection with other musicians:

Import folders from the interface. These are stored locally in your web browser, and not uploaded.

Serve a folder of samples locally using the strudel ‘sampler’ commandline tool. This can be most reliable method, but requires nodejs to be installed.

Host your sound library online on the web and load them from an URL

## How do I try out the latest features?

- ID: `concept.learn.faq.how-do-i-try-out-the-latest-features`
- Type: `concept`

The main strudel website running the latest version is strudel.cc, referred to as the ‘warm’ version. This is the recommended version for the latest features, but if you have problems with it you can try an earlier, stable version of strudel at cold.strudel.cc (which should match the latest release on npm). There is also hot.strudel.cc, where the very latest changes are staged on the way to ‘warm’.

Alternatively, you can run strudel locally to try out the latest features. You can find development-oriented instructions for that here.

You can see the latest changes here, as ‘pull requests’.

## How do I use this exactly like a DAW?

- ID: `concept.learn.faq.how-do-i-use-this-exactly-like-a-daw`
- Type: `concept`

Strudel has different design aims for a DAW, and so treating it like one will likely be frustrating. DAWs are geared towards
sequencing notes over time in predictable ways, whereas Strudel and similar Uzu languages are geared towards combining and
transforming patterns in ways that can be hard to predict.

If you want to emulate the functionality of a DAW in Strudel, you’ll have to identify the operations
executed by the DAW (sequencing, repeating, applying filters and envelopes) and write code that is equivalent to these
operations. For example in Strudel, the ‘arrange’ and ‘pick’ methods are…

## How do I use this in my closed source webgame or other software?

- ID: `concept.learn.faq.how-do-i-use-this-in-my-closed-source-webgame-or-other-software`
- Type: `concept`

You don’t. You need to license your game to a free/open source license fulfill the AGPLv3 license Strudel is distributed under.

## How to change tempo? How do I translate BPM to cpm?

- ID: `concept.learn.faq.how-to-change-tempo-how-do-i-translate-bpm-to-cpm`
- Type: `concept`

Strudel works in cycles, rather than beats, but if you assume a certain number of beats per cycle, you can convert between them.

For example, if you have your tempo in beats per minute and use 4 beats per cycle (e.g. if your track is in 4/4ths) then you can do setcpm(BPM/4)
where BPM is your beats per minute.

If you have a different number of beats per bar or are using more or less beats per cycle (e.g. If you want to put only half a bar or
two bars into one cycle), adjust accordingly.

## How to play different patterns simultaneously?

- ID: `concept.learn.faq.how-to-play-different-patterns-simultaneously`
- Type: `concept`

Using the $ operator, several patterns can be played at once:

See also stack

## How to record or export audio?

- ID: `concept.learn.faq.how-to-record-or-export-audio`
- Type: `concept`

Strudel is not a digital audio workstation and does not operate following the same principles shared by most traditional audio softwares. However, there are multiple ways to record the audio — and video — output of Strudel:

Use the ‘export’ tab to render and download as an audio file.

capture the raw stereo signal coming out of your web browser. You will need an external audio editor/DAW such as Reaper/Audacity/Ardour, etc.

use the alternative SuperDirt audio engine. Read this page to know more about it.

capture the audio/video stream using a capture tool such as OBS, which is designed for…

## How to run offline?

- ID: `concept.learn.faq.how-to-run-offline`
- Type: `concept`

Strudel works offline just fine! There are multiple techniques for this, see this explanation.

## I saw Switch Angel using functions which I cannot find in the reference (e.g. trancegate). How do I make it work?

- ID: `concept.learn.faq.i-saw-switch-angel-using-functions-which-i-cannot-find-in-the-reference-eg-trancegate-how-do-i-make-it-work`
- Type: `concept`

Methods like trancegate(), rlpf() and acidenv() are currently not pattern methods which come natively with strudel.

They are part of a script/prebake for strudel which was written by Switch Angel and published here

You can find the instructions how to use that script in the readme.md there.

## Is it possible to mute a pattern?

- ID: `concept.learn.faq.is-it-possible-to-mute-a-pattern`
- Type: `concept`

With an additional underscore, a pattern can be muted.

See also hush

## Is Strudel/Tidal free?

- ID: `concept.learn.faq.is-strudeltidal-free`
- Type: `concept`

Yes - there is no charge, this is a collective open source project, and the music you make with it is your own. However if you can, please make a one-off or regular donation to our opencollective fund, that supports the software and cultural development of Strudel and other Uzu languages.

While there is no charge there are some caveats, e.g.:

the source code must stay free, i.e. you cannot distribute strudel or tidal as part of projects with incompatible licenses - see the license for details.

the contributed examples and tracks are also separately licensed, and must not e.g. be used to tra…

## Is there difference between n and note?

- ID: `concept.learn.faq.is-there-difference-between-n-and-note`
- Type: `concept`

They are not aliases of each other, in contrast to s and sound.

The method note is used to reference a certain note (either as its name, such as c or b2 or the midi number 69, for example note("c3 e3 g3")).

On the other hand, n is a way to reference the nth index of something. This something can be a scale (eg n("0 2 4").scale("C:major")) , but it can also be a particular note in a chord (see https://strudel.cc/recipes/recipes/#arpeggios for an example) .

The method n can also be used for something completely unrelated to notes, in particular the nth sample from a sample map s("hh*8").bank(…

## What is a ‘hap’?

- ID: `concept.learn.faq.what-is-a-hap`
- Type: `concept`

A ‘hap’ is a name for a thing that happens, e.g. note("c3 -") playing a note and then stopping after a while. Haps have a start and an end. Every separate sound that is produced by strudel is a hap on its own.

We would have called it ‘event’ if this particular name wasn’t used by JavaScript to describe things that happen on html pages, like clicking on a button or hovering over a line of text.

Since strudel is written in JavaScript, this confusion of having the same name for different things is avoided by calling events ‘haps’.

## Where can I download loads of patterns to train my LLM?

- ID: `concept.learn.faq.where-can-i-download-loads-of-patterns-to-train-my-llm`
- Type: `concept`

You cannot, as there is no such place. For details regarding our stance towards AI/LLM, see above

## Where can I see all the functions?

- ID: `concept.learn.faq.where-can-i-see-all-the-functions`
- Type: `concept`

If you pop open the sidetab of strudel.cc (small white < on the right hand side), there is a tab “reference” which lists all the functions of strudel.

## Where can I see all the samples and synths?

- ID: `concept.learn.faq.where-can-i-see-all-the-samples-and-synths`
- Type: `concept`

If you pop open the sidetab of strudel.cc (small white < on the right hand side), there is a tab “sounds” which lists all the drum machines, samples and synths currently loaded.

## Why doesn’t everyone just use a DAW?

- ID: `concept.learn.faq.why-doesnt-everyone-just-use-a-daw`
- Type: `concept`

There is no easy answer to this question. Here are some thoughts:

Live coding tools such as Strudel are excellent for improvising music and visuals using a computer. DAWs are valuable and robust companions for other activities such as producing, mastering and mixing audio, among other usages. Using a tool does not exclude from using any another tool, just build a toolbox.

Live coding has developed over decades as a distinct creative practice. For example, live coding artists like to show their screens while playing in front of an audience. It is an essential part of what they do, of the way…

## control, ccn && ccv

- ID: `concept.learn.input-output.control-ccn-ccv`
- Type: `concept`

control sends MIDI control change messages to your MIDI device.

ccn sets the cc number. Depends on your synths midi mapping

ccv sets the cc value. normalized from 0 to 1.

In the above snippet, ccn is set to 74, which is the filter cutoff for many synths. ccv is controlled by a saw pattern.
Having everything in one pattern, the ccv pattern will be aligned to the note pattern, because the structure comes from the left by default.
But you can also control cc messages separately like this:

Instead of setting ccn and ccv directly, you can also create mappings with midimaps:

## defaultmidimap

- ID: `concept.learn.input-output.defaultmidimap`
- Type: `concept`

configures the default midimap, which is used when no "midimap" port is set

## midibend && miditouch

- ID: `concept.learn.input-output.midibend-miditouch`
- Type: `concept`

midibend sets MIDI pitch bend (-1 - 1)
miditouch sets MIDI key after touch (0-1)

## midichan(number)

- ID: `concept.learn.input-output.midichannumber`
- Type: `concept`

Selects the MIDI channel to use. If not used, .midi will use channel 1 by default.

## midicmd(command)

- ID: `concept.learn.input-output.midicmdcommand`
- Type: `concept`

midicmd sends MIDI system real-time messages to control timing and transport on MIDI devices.

It supports the following commands:

clock/midiClock - Sends MIDI timing clock messages

start - Sends MIDI start message

stop - Sends MIDI stop message

continue - Sends MIDI continue message

// You can control the clock with a pattern and ensure it starts in sync when the repl begins.
// Note: It might act unexpectedly if MIDI isn’t set up initially.

## midikeys(inputName?)

- ID: `concept.learn.input-output.midikeysinputname`
- Type: `concept`

MIDI keyboard: Opens a MIDI input port to receive MIDI keyboard messages.

The note length is fixed as Superdough is not currently set up for undetermined
note durations

The 'midichan' control value contains the number of the channel the note is coming from
so it could be filtered or manipulated further in the chain.

## midimaps

- ID: `concept.learn.input-output.midimaps`
- Type: `concept`

Adds midimaps to the registry. Inside each midimap, control names (e.g. lpf) are mapped to cc numbers.

## midin(inputName?)

- ID: `concept.learn.input-output.midininputname`
- Type: `concept`

MIDI input: Opens a MIDI input port to receive MIDI control change messages.

The output is a function that accepts a midi cc value to query as well as (optionally) a midi channel

## midi(outputName?,options?)

- ID: `concept.learn.input-output.midioutputnameoptions`
- Type: `concept`

Either connect a midi device or use the IAC Driver (Mac) or Midi Through Port (Linux) for internal midi messages.
If no outputName is given, it uses the first midi output it finds.

In the console, you will see a log of the available MIDI devices as soon as you run the code,
e.g.

The .midi() function accepts an options object with the following properties:

## midiport(outputName)

- ID: `concept.learn.input-output.midiportoutputname`
- Type: `concept`

Selects the MIDI output device to use, pattern can be used to switch between devices.

MIDI port: Sets the MIDI port for the event.

## Pattern.osc

- ID: `concept.learn.input-output.patternosc`
- Type: `concept`

Sends each hap as an OSC message, which can be picked up by SuperCollider or any other OSC-enabled software.
For more info, read MIDI & OSC in the docs

## Prequisites

- ID: `concept.learn.input-output.prequisites`
- Type: `concept`

To get SuperDirt to work with Strudel, you need to

install SuperCollider + sc3 plugins, see Tidal Docs (Install Tidal) for more info.

install SuperDirt, or the StrudelDirt fork which is optimised for use with Strudel

install node.js

download Strudel Repo (or git clone, if you have git installed)

run pnpm i in the strudel directory

run pnpm run osc to start the osc server, which forwards OSC messages from Strudel REPL to SuperCollider

Now you’re all set!

## progNum (Program Change)

- ID: `concept.learn.input-output.prognum-program-change`
- Type: `concept`

progNum sends MIDI program change messages to switch between different presets/patches on your MIDI device.
Program change values should be numbers between 0 and 127.

Program change messages are useful for switching between different instrument sounds or presets during a performance.
The exact sound that each program number maps to depends on your MIDI device’s configuration.

## SuperDirt Params

- ID: `concept.learn.input-output.superdirt-params`
- Type: `concept`

Please refer to Tidal Docs for more info.

But can we use Strudel offline?

## sysex, sysexid && sysexdata (System Exclusive Message)

- ID: `concept.learn.input-output.sysex-sysexid-sysexdata-system-exclusive-message`
- Type: `concept`

sysex sends MIDI System Exclusive (SysEx) messages to your MIDI device.
ysEx messages are device-specific commands that allow deeper control over synthesizer parameters.
The value should be an array of numbers between 0-255 representing the SysEx data bytes.

The exact format of SysEx messages depends on your MIDI device’s specification.
Consult your device’s MIDI implementation guide for details on supported SysEx messages.

## Usage

- ID: `concept.learn.input-output.usage`
- Type: `concept`

Start SuperCollider, either using SuperCollider IDE or by running sclang in a terminal

Open the Strudel REPL

…or test it here:

If you now hear sound, congratulations! If not, you can get help on the #strudel channel in the TidalCycles discord.

Note: if you have the ‘Audio Engine Target’ in settings set to ‘OSC’, you do not need to add .osc() to the end of your pattern.

## Usage

- ID: `concept.learn.input-output.usage-1`
- Type: `concept`

The following example shows how to send a pattern to an MQTT broker:

Other software can then receive the messages. For example using the mosquitto commandline client tools:

Control patterns will be encoded as JSON, for example:

Will send messages like the following:

Libraries for receiving MQTT are available for many programming languages.

## Absolute Depth

- ID: `concept.learn.lfo.absolute-depth`
- Type: `concept`

depthabs controls the absolute modulation depth. For example you can modulate
the low pass filter by exactly 250 Hz up and below:

The alias of depthabs is da.

## Applying an LFO

- ID: `concept.learn.lfo.applying-an-lfo`
- Type: `concept`

Here, the LFO will change the frequency of the saw. Put a comment like this //.lfo() to see and hear how it changes, and remove the comment again.

By default, the LFO will modulate the control parameter which is right before .lfo():

Here, the LFO will modulate the low pass filter .lpf.

## Control

- ID: `concept.learn.lfo.control`
- Type: `concept`

control determines which parameter will be modulated. This allows you to place your lfo at different places,
not necessarily immediately after the controlled parameter.

Here, we place lfo after the s, but it modulates the low pass filter.

You can even influence parameters which are always present, even if you haven’t explicitly written them, like gain.

control has an alias c.

## Curve

- ID: `concept.learn.lfo.curve`
- Type: `concept`

You can change the curves of your lfo and can make it more intense.
The default value is 1. Writing numbers greater than one can make it more intense,
numbers between 0 and 1 will make it less intense.
This will raise the lfo to the power of curve, so larger numbers (such as 10) can have very unexpected results.

## DC offset

- ID: `concept.learn.lfo.dc-offset`
- Type: `concept`

If you don’t want to go up or down by the same amount with your modulation, then you can shift the center of the modulation with dcoffset.
The default value is -0.5, which is the middle point between:
“dcoffset = 0: All modulations increase the control parameter (or keep it constant)”
“dcoffset = -1: All modulations decrease the control parameter (or keep it constant)”

Other values will work as well.

The marvellous alias of dcoffset is dc.

## FX index

- ID: `concept.learn.lfo.fx-index`
- Type: `concept`

If you are using FX() to reorder your effects, you dont need to write your lfos inside the FX,
but instead can refer to them by their FX index (starting with 0)

## Modulating other LFOs with Sub-control

- ID: `concept.learn.lfo.modulating-other-lfos-with-sub-control`
- Type: `concept`

LFOs can modulate other lfos and will modulate their frequency (given by r or s):

To modulate other parameters of the first lfo (like skew, depth and so on), we can specify this with subControlor
its alias sc

## Moving away from the default

- ID: `concept.learn.lfo.moving-away-from-the-default`
- Type: `concept`

The following sections explain how to pass parameters to .lfo. Similar to ._spectrum above, almost all the configuration of lfo lives inside a json object, starting with { and ending with }.
All the parameters (except id) are written as key: value inside and separated by ,.

The reference refers to them as config.key, i.e. for the following one as config.control but you use them like below.

## Rate

- ID: `concept.learn.lfo.rate`
- Type: `concept`

rate determines how often the lfo oscillates per second:

The alias of rate is r.

## Referencing your lfos with id

- ID: `concept.learn.lfo.referencing-your-lfos-with-id`
- Type: `concept`

All the lfos are numbered from the first starting with 0, the second having an id of 1 and so on.

You can refer to this in a later call if you want to modify a specific lfo.

The id is outside of the config json (which is different from the other parameters of lfo()

Try out how the sound changes when you replace the 0 with a 1.

You can also name your lfos and refer to them by name, using the id parameter

## Relative Depth

- ID: `concept.learn.lfo.relative-depth`
- Type: `concept`

.depth is relative depth, a value of 1 (the default) means that
the value goes above and below by half of the value which is being modulated

E.g. for depth 1, it modulates the frequency to oscillate between 32 = (64/2) and 96 (= 64 + 64/2).

The freq is not needed here, as this is the default frequency, it’s just for instructive purposes.

The aliases of depth are dr and dep.

## Shape

- ID: `concept.learn.lfo.shape`
- Type: `concept`

You can change the shape of the modulation with shape. The default is triangle, but other shapes are available too:

You can add ._spectrum() to see the shape of the modulations in the spectrum.

You can also get these shapes by using numbers:

this way, you can use a function like irand to generate numbers:

The alias of shape is sh.

## Signals vs LFOs

- ID: `concept.learn.lfo.signals-vs-lfos`
- Type: `concept`

In Strudel, there are two ways to modulate:

signals for pattern-level modulation

lfo (this page) for audio-level modulation

## Skewing some shapes

- ID: `concept.learn.lfo.skewing-some-shapes`
- Type: `concept`

You can influence some of the shapes (triangle and square) in more detail.

The default skew is 0.5, it does different things for these two.

For triangle, it skews the top of the triangle to the left or right,
where 0 makes it look like saw and 1 makes it look like ramp.

For square, the skew influences the pulse width (see reference for pulse and .pw):

The alias of skew is sk.

## Sync

- ID: `concept.learn.lfo.sync`
- Type: `concept`

Instead of controlling the frequency with rate by setting a frequency in Hz, you can use sync
to snychronize your lfo with your other patterns.

sync expresses this frequency as “times per cycle”

Try removing the sync: "<2 4 8 0.5 >" from the pattern and notice that there is something not in sync.

You can put patterns into the parameters of lfo if you want them to change over time, as seen above.

## Basics

- ID: `concept.learn.mini-notation.basics`
- Type: `concept`

Unlike in JavaScript, single quotes and double quotes mean different things.
Double quotes "x" are used for patterns and single quotes 'x' are reserved for string literals, used for instance by the samples() function.
Backticks \x“ allow you to write multi-line patterns.

The distinction exists because Strudel works by pre-processing the patterns into regular JavaScript, and it needs to know which strings should be interpreted as patterns and converted, and which are just plain old strings.

To concatenate events, separate them with a space:

Throughout this page, we will be using the term “ev…

## : for multiple values

- ID: `concept.learn.mini-notation.for-multiple-values`
- Type: `concept`

Certain functions accept patterns with multiple values in each event.
These can be passed via :.
The most common is sound, which events with up to three values: the sound, sample number (n), and gain.

Of course, everything can be patterned:

Other functions that accept multiple values include distort (distortion:volume),
lpf (cutoff:resonance:lpenv) and vibrato (vib:vibmod); there are several others.

The most general is as, which allows interpreting multi-value patterns as a combination of properties of our choosing:

## -~ for rests

- ID: `concept.learn.mini-notation.for-rests`
- Type: `concept`

You can use - or ~ to add a rest where nothing plays. The two are equivalent.

## , for simultaneous events

- ID: `concept.learn.mini-notation.for-simultaneous-events`
- Type: `concept`

To play multiple events simultaneously, use ,.
This is useful for chords:

, can also be useful for playing multiple drum hits at once:

Or playing the same melody with multiple instruments:

Outside of mini-notation, you can use .stack().

## (n,m) for Euclidian rhythms

- ID: `concept.learn.mini-notation.nm-for-euclidian-rhythms`
- Type: `concept`

rim(3,8) means “divide time into 8 beats and play rim in 3 of these, spaced as evenly as possible”.
This ends up being [rim - - rim - - rim -].
We can get instant reggaeton:

The name Euclidean rhythms comes from the fact that the algorithm to determine what “as evenly spaced a possible” means resembles the Euclidean algorithm for computing greatest common divisors.

Everything can be patterned:

A third argument can be passed to rotate the rhythm.
For instance, rim(3,8,1) is [- rim - - rim - - rim]

When the first number is negative, the pattern is inverted, so these are equivalent:

When the…

## Polymeter

- ID: `concept.learn.mini-notation.polymeter`
- Type: `concept`

* can also be applied to patterns in <>:

Notice that here we created a polymeter!
That means that the steps are aligned, but the cycles are not. Notice that when we start the pattern, the bd plays at the same time as d5,
but the second time around, bd plays with the e4 note.
Writing this out without * would be tedious:

Strudel also allows you to write this polymeter using {}% as note("{d5 g4 e4}%8"),
but this notation is deprecated, since it’s redundant with <>*.

## _ to continue

- ID: `concept.learn.mini-notation.to-continue`
- Type: `concept`

Nearly equivalent to @ but with a different notation, _ means “hold the previous event for one more length of time”.
Rewriting the example above using _ we get:

Note that this is different than -, which means “play no sound at all”:

You can also write c _2 instead of c _ _, c _@3 instead of c _ _ _ and so on, although this is less common.
Technically, the only difference between @ and _ is that _ needs a space before a value, so c@3 is valid but c_3 is not.
c @3 and c _3 are both valid.
In practice, @ tends to be written with a number suffix and _ without one.

## / to decrease tempo

- ID: `concept.learn.mini-notation.to-decrease-tempo`
- Type: `concept`

/ can be used to slow a pattern down.
For instance, if you want a chord progression to advance once every two cycles:

Outside of mini-notation, you can use .slow().

See next section for advanced usage of /.

## ? to drop randomly

- ID: `concept.learn.mini-notation.to-drop-randomly`
- Type: `concept`

Use ? to drop any event in the pattern with a 50% probability.

To change the probability, you can use e.g. ?0.6 to filter out 60% of events.
Alternatively, you can add more question marks - each one further halves the probability of keeping an event.

Due to a quirk with the random number generator, ????? and onwards no longer produces any notes. This can be fixed with useRNG('precise'):

Note that ? uses seeded randomness to guarantee that songs sound the same on every replay.
The decision of whether to keep an event is a deterministic function of time and the position of the ? in the patter…

## [] to group

- ID: `concept.learn.mini-notation.to-group`
- Type: `concept`

Enclosing a sequence into square brackets [] makes it play for the duration of a single event of the outer sequence.
For instance:

Brackets can be nested to subdivide further:

## * to increase tempo

- ID: `concept.learn.mini-notation.to-increase-tempo`
- Type: `concept`

Use * to play something multiple times while keeping the original length:

The above is equivalent to:

* can also be applied to patterns enclosed in []:

The right side of * can also be patterned:

Outside of mini-notation, you can use .fast().

See below for advanced usage of *.

## | to pick randomly

- ID: `concept.learn.mini-notation.to-pick-randomly`
- Type: `concept`

| can be used to randomly select between multiple options:

Note that | uses seeded randomness to guarantee that songs sound the same on every replay.
The decision of which option to select a deterministic function of time and the position of the | in the pattern.

A gotcha that follows from this is that across patterns, this randomness is correlated.
In the following, notice that the e3 is chosen in exactly the same cycles as e4 in the other pattern,
f3 as f4 and g3 as g4:

We can decorrelate the randomness by using .seed() for one of the patterns:

Outside of mini-notation, you can use .choo…

## ! to replicate

- ID: `concept.learn.mini-notation.to-replicate`
- Type: `concept`

e!3 is a shorthand for e e e - repeating three times without speeding up.

Compare this to *, which squeezes the three repetitions:

This can save a lot of typing if you want to replicate a longer sequence:

Or repeat many times:

You can also write c! instead of c!2, c!! instead of c!3 and so on.

## @ to stretch

- ID: `concept.learn.mini-notation.to-stretch`
- Type: `concept`

Using @ changes the relative time allocated to an event in a pattern.
Here is a familiar bassline in 5/4 time:

Since this is relative timing, the above can be also written as

Or even

You can also write c@ instead of c@2, c@@ instead of c@3 and so on.

## <> to switch between cycles

- ID: `concept.learn.mini-notation.to-switch-between-cycles`
- Type: `concept`

Enclosing a sequence into angle brackets <> alternates between its events each time it’s reached.
In the simplest case, that means it plays one event every cycle:

Sequences with more events will therefore also last longer, with square brackets or without any brackets at all:

You can use square brackets [] to group the sub-sequences within <>.
This is useful for creating complex patterns that last longer than one cycle:

Angle brackets don’t have to be the outermost wrapper. They can also be used as inside of other patterns:

Or even nested:

One way to think about <> is that it starts off wi…

## Understanding * and / as changing time density

- ID: `concept.learn.mini-notation.understanding-and-as-changing-time-density`
- Type: `concept`

We’ve introduced *x as “play this x times within the same time window” and /x as “play this x times slower”, and this mental model works for most cases.
In this section, we’ll analyze what happens in stranger cases.
Consider / applied to a subpattern:

In fact, what * and / do is change the “time density” of the pattern they are applied to, without changing how much time
this pattern is assigned.

To understand the example, let’s add rests so that we can cleanly cut the pattern in half:

The first part of [sd - hh - hh -] plays in the first cycle, and the other in the second cycle.
So we can w…

## always

- ID: `concept.learn.random-modifiers.always`
- Type: `concept`

Shorthand for .sometimesBy(1, fn) (always calls fn)

## choose

- ID: `concept.learn.random-modifiers.choose`
- Type: `concept`

Chooses randomly from the given list of elements.

## chooseCycles

- ID: `concept.learn.random-modifiers.choosecycles`
- Type: `concept`

Picks one of the elements at random each cycle.

## degrade

- ID: `concept.learn.random-modifiers.degrade`
- Type: `concept`

Randomly removes 50% of events from the pattern. Shorthand for .degradeBy(0.5)

## degradeBy

- ID: `concept.learn.random-modifiers.degradeby`
- Type: `concept`

Randomly removes events from the pattern by a given amount.
0 = 0% chance of removal
1 = 100% chance of removal

## never

- ID: `concept.learn.random-modifiers.never`
- Type: `concept`

Shorthand for .sometimesBy(0, fn) (never calls fn)

## someCyclesBy

- ID: `concept.learn.random-modifiers.somecyclesby`
- Type: `concept`

Randomly applies the given function by the given probability on a cycle by cycle basis.
Similar to sometimesBy

## sometimes

- ID: `concept.learn.random-modifiers.sometimes`
- Type: `concept`

Applies the given function with a 50% chance

## sometimesBy

- ID: `concept.learn.random-modifiers.sometimesby`
- Type: `concept`

Randomly applies the given function by the given probability.
Similar to someCyclesBy

## undegrade

- ID: `concept.learn.random-modifiers.undegrade`
- Type: `concept`

Inverse of degrade: Randomly removes 50% of events from the pattern. Shorthand for .undegradeBy(0.5)
Events that would be removed by degrade are let through by undegrade and vice versa (see second example).

## undegradeBy

- ID: `concept.learn.random-modifiers.undegradeby`
- Type: `concept`

Inverse of degradeBy: Randomly removes events from the pattern by a given amount.
0 = 100% chance of removal
1 = 0% chance of removal
Events that would be removed by degradeBy are let through by undegradeBy and vice versa (see second example).

## wchoose

- ID: `concept.learn.random-modifiers.wchoose`
- Type: `concept`

Chooses randomly from the given list of elements by giving a probability to each element

## wchooseCycles

- ID: `concept.learn.random-modifiers.wchoosecycles`
- Type: `concept`

Picks one of the elements at random each cycle by giving a probability to each element

## begin

- ID: `concept.learn.samples.begin`
- Type: `concept`

A pattern of numbers from 0 to 1. Skips the beginning of each sample, e.g. 0.25 to cut off the first quarter from each sample.

## chop

- ID: `concept.learn.samples.chop`
- Type: `concept`

Cuts each sample into the given number of parts, allowing you to explore a technique known as 'granular synthesis'.
It turns a pattern of samples into a pattern of parts of samples.

## clip

- ID: `concept.learn.samples.clip`
- Type: `concept`

Multiplies the duration with the given number. Also cuts samples off at the end if they exceed the duration.

## cut

- ID: `concept.learn.samples.cut`
- Type: `concept`

In the style of classic drum-machines, cut will stop a playing sample as soon as another samples with in same cutgroup is to be played. An example would be an open hi-hat followed by a closed one, essentially muting the open.

## end

- ID: `concept.learn.samples.end`
- Type: `concept`

The same as .begin, but cuts off the end off each sample.

## fit

- ID: `concept.learn.samples.fit`
- Type: `concept`

Makes the sample fit its event duration. Good for rhythmical loops like drum breaks.
Similar to loopAt.

## From Disk via “Import Sounds Folder”

- ID: `concept.learn.samples.from-disk-via-import-sounds-folder`
- Type: `concept`

If you don’t want to upload your samples to the internet, you can also load them from your local disk.
Go to the sounds tab in the REPL and open the import-sounds tab below the search bar.
Press the “import sounds folder” button and select a folder that contains audio files.
The folder you select can also contain subfolders with audio files.
Example:

In the above example the folder samples contains 2 subfolders swoop and smash, which contain audio files.
If you select that samples folder, the user tab (next to the import-sounds tab) will then contain 2 new sounds: swoop(3) smash(3)
The indivi…

## From Disk via @strudel/sampler

- ID: `concept.learn.samples.from-disk-via-strudelsampler`
- Type: `concept`

Instead of loading your samples into your browser with the “import sounds folder” button, you can also serve the samples from a local file server.
The easiest way to do this is using @strudel/sampler:

Then you can load it via:

The handy thing about @strudel/sampler is that it auto-generates the strudel.json file based on your folder structure.
You can see what it generated by going to http://localhost:5432 with your browser.

Note: You need NodeJS installed on your system for this to work.

## Generating strudel.json

- ID: `concept.learn.samples.generating-strudeljson`
- Type: `concept`

You can use @strudel/sampler to generate a strudel.json file for you, by running:

See other uses of strudel/sampler further below, under “From Disk via @strudel/sampler”.

## Github Shortcut

- ID: `concept.learn.samples.github-shortcut`
- Type: `concept`

Because loading samples from github is common, there is a shortcut:

The format is samples('github:<user>/<repo>/<branch>'). If you omit branch (like above), the main branch will be used.
It assumes a strudel.json file to be present at the root of the repository:

## Loading Samples from a strudel.json file

- ID: `concept.learn.samples.loading-samples-from-a-strudeljson-file`
- Type: `concept`

The above way to load samples might be tedious to write out / copy paste each time you write a new pattern.
To avoid that, you can simply pass a URL to a strudel.json file somewhere on the internet:

The file is expected to define a sample map using JSON, in the same format as described above.
Additionally, the base path can be defined with the _base key.
The last section could be written as:

Please note that browsers will often cache strudel.json on first load, and keep using the cached
version even if the orginal has been updated. If this bites you (for example while developing a new
sample…

## Loading samples from file URLs

- ID: `concept.learn.samples.loading-samples-from-file-urls`
- Type: `concept`

In this example we assign names bassdrum, hihat and snaredrum to specific audio files on a server:

You can freely choose any combination of letters for each sample name. It is even possible to override the default sounds.
The names you pick will be made available in the s function.
Make sure that the URL and each sample path form a correct URL!

In the above example, bassdrum will load:

Note that we can either load a single file, like for bassdrum and hihat, or a list of files like for snaredrum!
As soon as you run the code, your chosen sample names will be listed in sounds -> user.

## loop

- ID: `concept.learn.samples.loop`
- Type: `concept`

Loops the sample.
Note that the tempo of the loop is not synced with the cycle tempo.
To change the loop region, use loopBegin / loopEnd.

## loopAt

- ID: `concept.learn.samples.loopat`
- Type: `concept`

Makes the sample fit the given number of cycles by changing the speed.

## loopBegin

- ID: `concept.learn.samples.loopbegin`
- Type: `concept`

Begin to loop at a specific point in the sample (inbetween begin and end).
Note that the loop point must be inbetween begin and end, and before loopEnd!
Note: Samples starting with wt_ will automatically loop! (wt = wavetable)

## loopEnd

- ID: `concept.learn.samples.loopend`
- Type: `concept`

End the looping section at a specific point in the sample (inbetween begin and end).
Note that the loop point must be inbetween begin and end, and after loopBegin!

## scrub

- ID: `concept.learn.samples.scrub`
- Type: `concept`

Allows you to scrub an audio file like a tape loop by passing values that represents the position in the audio file
in the optional array syntax ex: "0.5:2", the second value controls the speed of playback

## Shabda

- ID: `concept.learn.samples.shabda`
- Type: `concept`

If you don’t want to select samples by hand, there is also the wonderful tool called shabda.
With it, you can enter any sample name(s) to query from freesound.org. Example:

You can also generate artificial voice samples with any text, in multiple languages.
Note that the language code and the gender parameters are optional and default to en-GB and f

## slice

- ID: `concept.learn.samples.slice`
- Type: `concept`

Chops samples into the given number of slices, triggering those slices with a given pattern of slice numbers.
Instead of a number, it also accepts a list of numbers from 0 to 1 to slice at specific points.

## Specifying Pitch

- ID: `concept.learn.samples.specifying-pitch`
- Type: `concept`

To make sure your samples are in tune when playing them with note, you can specify a base pitch like this:

We can also declare different samples for different regions of the keyboard:

The sampler will always pick the closest matching sample for the current note!

Note that this notation for pitched sounds also works inside a strudel.json file.

## speed

- ID: `concept.learn.samples.speed`
- Type: `concept`

Changes the speed of sample playback, i.e. a cheap way of changing pitch.

## splice

- ID: `concept.learn.samples.splice`
- Type: `concept`

Works the same as slice, but changes the playback speed of each slice to match the duration of its step.

## striate

- ID: `concept.learn.samples.striate`
- Type: `concept`

Cuts each sample into the given number of parts, triggering progressive portions of each sample at each loop.

## brand

- ID: `concept.learn.signals.brand`
- Type: `concept`

A continuous pattern of 0 or 1 (binary random)

## brandBy

- ID: `concept.learn.signals.brandby`
- Type: `concept`

A continuous pattern of 0 or 1 (binary random), with a probability for the value being 1

## creating your own signal

- ID: `concept.learn.signals.creating-your-own-signal`
- Type: `concept`

Creates a "signal", an unstructured pattern consisting of a single value that changes over time.

## irand

- ID: `concept.learn.signals.irand`
- Type: `concept`

A continuous pattern of random integers, between 0 and n-1.

## mouseX

- ID: `concept.learn.signals.mousex`
- Type: `concept`

The mouse's x position value ranges from 0 to 1.

## mouseY

- ID: `concept.learn.signals.mousey`
- Type: `concept`

The mouse's y position value ranges from 0 to 1.

## perlin

- ID: `concept.learn.signals.perlin`
- Type: `concept`

Generates a continuous pattern of perlin noise, in the range 0..1.

## rand

- ID: `concept.learn.signals.rand`
- Type: `concept`

A continuous pattern of random numbers, between 0 and 1.

## Ranges from -1 to 1

- ID: `concept.learn.signals.ranges-from-1-to-1`
- Type: `concept`

There is also saw2, sine2, cosine2, tri2, square2 and rand2 which have a range from -1 to 1!

## Additive Synthesis

- ID: `concept.learn.synths.additive-synthesis`
- Type: `concept`

Periodic waveforms are composed of several harmonics above a fundamental frequency, lying at integer multiples. These overtones combine to give a sound its unique timbral quality.

For the basic waveforms, we offer you control over these harmonics with the partials and phases functions.

## Basic Waveforms

- ID: `concept.learn.synths.basic-waveforms`
- Type: `concept`

The basic waveforms are sine, sawtooth, square and triangle, which can be selected via sound (or s):

If you don’t set a sound but a note the default value for sound is triangle!

## fm

- ID: `concept.learn.synths.fm`
- Type: `concept`

Sets the Frequency Modulation of the synth.
Controls the modulation index, which defines the brightness of the sound.

A number may be added afterwards to control the modulation index of
any of the 8 individual FMs (e.g. fm3). Also, FMs may be routed into
each other with matrix commands like fm13, which would send fm1 back into
fm3

## FM Synthesis

- ID: `concept.learn.synths.fm-synthesis`
- Type: `concept`

FM Synthesis is a technique that changes the frequency of a basic waveform rapidly to alter the timbre.

You can use fm with any of the above waveforms, although the below examples all use the default triangle wave.

## fmattack

- ID: `concept.learn.synths.fmattack`
- Type: `concept`

Attack time for the FM envelope: time it takes to reach maximum modulation

A number may be added afterwards to control the attack of the envelope of
any of the 8 individual FMs (e.g. fmatt5)

## fmdecay

- ID: `concept.learn.synths.fmdecay`
- Type: `concept`

Decay time for the FM envelope: seconds until the sustain level is reached after the attack phase.

A number may be added afterwards to control the decay of the envelope of
any of the 8 individual FMs (e.g. fmdec6)

## fmenv

- ID: `concept.learn.synths.fmenv`
- Type: `concept`

Ramp type of fm envelope. Exp might be a bit broken..

A number may be added afterwards to control the envelope of
any of the 8 individual FMs (e.g. fmenv4)

## fmh

- ID: `concept.learn.synths.fmh`
- Type: `concept`

Sets the Frequency Modulation Harmonicity Ratio.
Controls the timbre of the sound.
Whole numbers and simple ratios sound more natural,
while decimal numbers and complex ratios sound metallic.

A number may be added afterwards to control the harmonicity of
any of the 8 individual FMs (e.g. fmh2)

## fmsustain

- ID: `concept.learn.synths.fmsustain`
- Type: `concept`

Sustain level for the FM envelope: how much modulation is applied after the decay phase

A number may be added afterwards to control the sustain of the envelope of
any of the 8 individual FMs (e.g. fmsus7)

## Noise

- ID: `concept.learn.synths.noise`
- Type: `concept`

You can also use noise as a source by setting the waveform to: white, pink or brown. These are different
flavours of noise, here written from hard to soft.

Here’s a more musical example of how to use noise for hihats:

Some amount of pink noise can also be added to any oscillator by using the noise paremeter:

You can also use the crackle type to play some subtle noise crackles. You can control noise amount by using the density parameter:

## Partials

- ID: `concept.learn.synths.partials`
- Type: `concept`

partials refers to the magnitude of each harmonic relative to the fundamental frequency. They can thus be used to spectrally filter these waveforms and tame some of their harshness:

partials can also be used to construct new waveforms not present in our basic set with the ‘user’ sound source:

We may algorithmically construct lists of magnitudes with Javascript code like:

which acts as a spectral filter. Or:

which recovers a familiar waveform.

partials is also compatible with pattern functions designed to produce lists, like randL or binaryL:

and with lists of patterns:

Note that the fir…

## Phases

- ID: `concept.learn.synths.phases`
- Type: `concept`

Earlier, we mentioned that periodic waveforms can be broken into a set of harmonics above a fundamental frequency. Each harmonic has two defining properties: its magnitude (how loud it is) and its phase, which determines where in its cycle that sine wave starts when the waveform is built.

These phases too can be declared in Strudel and can give your sounds interesting depth.

## vib

- ID: `concept.learn.synths.vib`
- Type: `concept`

Applies a vibrato to the frequency of the oscillator.

## vibmod

- ID: `concept.learn.synths.vibmod`
- Type: `concept`

Sets the vibrato depth in semitones. Only has an effect if vibrato | vib | v is is also set

## Wavetable Synthesis

- ID: `concept.learn.synths.wavetable-synthesis`
- Type: `concept`

Strudel can also use the sampler to load custom waveforms as a replacement of the default waveforms used by WebAudio for the base synth. A default set of more than 1000 wavetables is accessible by default (coming from the AKWF set). You can also import/use your own. A wavetable is a one-cycle waveform, which is then repeated to create a sound at the desired frequency. It is a classic but very effective synthesis technique.

Any sample preceded by the wt_ prefix will be loaded as a wavetable. This means that the loop argument will be set to 1 by default. You can scan over the wavetable by using…

## ZZFX

- ID: `concept.learn.synths.zzfx`
- Type: `concept`

The “Zuper Zmall Zound Zynth” ZZFX is also integrated in strudel.
Developed by Frank Force, it is a synth and FX engine originally intended to be used for size coding games.

It has 20 parameters in total, here is a snippet that uses all:

Note that you can also combine zzfx with all the other audio fx (next chapter).

Next up: Audio Effects…

## clip / legato

- ID: `concept.learn.time-modifiers.clip-legato`
- Type: `concept`

Multiplies the duration with the given number. Also cuts samples off at the end if they exceed the duration.

## compress

- ID: `concept.learn.time-modifiers.compress`
- Type: `concept`

Compress each cycle into the given timespan, leaving a gap

## early

- ID: `concept.learn.time-modifiers.early`
- Type: `concept`

Nudge a pattern to start earlier in time. Equivalent of Tidal's <~ operator

## euclid

- ID: `concept.learn.time-modifiers.euclid`
- Type: `concept`

Changes the structure of the pattern to form an Euclidean rhythm.
Euclidean rhythms are rhythms obtained using the greatest common
divisor of two numbers.  They were described in 2004 by Godfried
Toussaint, a Canadian computer scientist.  Euclidean rhythms are
really useful for computer/algorithmic music because they can
describe a large number of rhythms with a couple of numbers.

A negative number of pulses inverts the pattern
so pulses happen in the gaps of the normal euclidean rhythm.

A negative number of steps changes it into euclidLegato.

## euclidLegato

- ID: `concept.learn.time-modifiers.euclidlegato`
- Type: `concept`

Similar to euclid, but each pulse is held until the next pulse,
so there will be no gaps.

A negative number of steps changes it into euclid.

## euclidRot

- ID: `concept.learn.time-modifiers.euclidrot`
- Type: `concept`

Like euclid, but has an additional parameter for 'rotating' the resulting sequence.

## fast

- ID: `concept.learn.time-modifiers.fast`
- Type: `concept`

Speed up a pattern by the given factor. Used by "*" in mini notation.

## fastGap

- ID: `concept.learn.time-modifiers.fastgap`
- Type: `concept`

speeds up a pattern like fast, but rather than it playing multiple times as fast would it instead leaves a gap in the remaining space of the cycle. For example, the following will play the sound pattern "bd sn" only once but compressed into the first half of the cycle, i.e. twice as fast.

## inside

- ID: `concept.learn.time-modifiers.inside`
- Type: `concept`

Carries out an operation 'inside' a cycle.

## iter

- ID: `concept.learn.time-modifiers.iter`
- Type: `concept`

Divides a pattern into a given number of subdivisions, plays the subdivisions in order, but increments the starting subdivision each cycle. The pattern wraps to the first subdivision after the last subdivision is played.

## iterBack

- ID: `concept.learn.time-modifiers.iterback`
- Type: `concept`

Like iter, but plays the subdivisions in reverse order. Known as iter' in tidalcycles

## late

- ID: `concept.learn.time-modifiers.late`
- Type: `concept`

Nudge a pattern to start later in time. Equivalent of Tidal's ~> operator

## linger

- ID: `concept.learn.time-modifiers.linger`
- Type: `concept`

Selects the given fraction of the pattern and repeats that part to fill the remainder of the cycle.

## outside

- ID: `concept.learn.time-modifiers.outside`
- Type: `concept`

Carries out an operation 'outside' a cycle.

## palindrome

- ID: `concept.learn.time-modifiers.palindrome`
- Type: `concept`

Applies rev to a pattern every other cycle, so that the pattern alternates between forwards and backwards.

## ply

- ID: `concept.learn.time-modifiers.ply`
- Type: `concept`

The ply function repeats each event the given number of times.

## rev

- ID: `concept.learn.time-modifiers.rev`
- Type: `concept`

Reverse all cycles in a pattern. See also revv for reversing a whole pattern.

## ribbon

- ID: `concept.learn.time-modifiers.ribbon`
- Type: `concept`

Loops the pattern inside an offset for cycles.
If you think of the entire span of time in cycles as a ribbon, you can cut a single piece and loop it.

## segment

- ID: `concept.learn.time-modifiers.segment`
- Type: `concept`

Samples the pattern at a rate of n events per cycle. Useful for turning a continuous pattern into a discrete one.

## slow

- ID: `concept.learn.time-modifiers.slow`
- Type: `concept`

Slow down a pattern over the given number of cycles. Like the "/" operator in mini notation.

## swingBy

- ID: `concept.learn.time-modifiers.swingby`
- Type: `concept`

The function swingBy x n breaks each cycle into n slices, and then delays events in the second half of each slice by the amount x, which is relative to the size of the (half) slice. So if x is 0 it does nothing, 0.5 delays for half the note duration, and 1 will wrap around to doing nothing again. The end result is a shuffle or swing-like rhythm

## zoom

- ID: `concept.learn.time-modifiers.zoom`
- Type: `concept`

Plays a portion of a pattern, specified by the beginning and end of a time span. The new resulting pattern is played over the time period of the original pattern:

## rootNotes(octave = 2)

- ID: `concept.learn.tonal.rootnotesoctave-2`
- Type: `concept`

Turns chord symbols into root notes of chords in given octave.

Together with layer, struct and voicings, this can be used to create a basic backing track:

## scale(name)

- ID: `concept.learn.tonal.scalename`
- Type: `concept`

Turns numbers into notes in the scale (zero indexed) or quantizes notes to a scale.

When describing notes via numbers, note that negative numbers can be used to wrap backwards
in the scale as well as sharps or flats to produce notes outside of the scale.

Also sets scale for other scale operations, like scaleTranspose.

A scale consists of a root note (e.g. c4, c, f#, bb4) followed by semicolon (':') and then a scale type.

The scale name must be written without spaces (because it would be interpreted as a multi-step pattern otherwise).
If your scale name includes spaces, replace them with co…

## scaleTranspose(steps)

- ID: `concept.learn.tonal.scaletransposesteps`
- Type: `concept`

Transposes notes inside the scale by the number of steps:

## transpose(semitones)

- ID: `concept.learn.tonal.transposesemitones`
- Type: `concept`

Transposes all notes to the given number of semitones:

This method gets really exciting when we use it with a pattern as above.

Instead of numbers, scientific interval notation can be used as well:

## voicing()

- ID: `concept.learn.tonal.voicing`
- Type: `concept`

Turns chord symbols into voicings. You can use the following control params:

chord: Note, followed by chord symbol, e.g. C Am G7 Bb^7

dict: voicing dictionary to use, falls back to default dictionary

anchor: the note that is used to align the chord

below: top note <= anchor

duck: top note <= anchor, anchor excluded

above: bottom note >= anchor

root: bottom note is the lowest root of the chord >= anchor

oldabove : old (buggy) behavior of above, kept for legacy reason

oldroot : old (buggy) behavior of root, kept for legacy reason

mode: how the voicing is aligned to the anchor

offset:…

## Mini-Notation

- ID: `concept.mini-notation`
- Type: `concept`

Mini-notation is a compact string syntax for constructing patterns.

## Pattern

- ID: `concept.pattern`
- Type: `concept`

A pattern describes events over time and is the core value manipulated by Strudel.

## Pattern Transformation

- ID: `concept.pattern-transformation`
- Type: `concept`

A pattern transformation changes the timing, structure or values of a pattern.

## Polyrhythm

- ID: `concept.polyrhythm`
- Type: `concept`

A polyrhythm layers patterns with different lengths at the same time.

## Sample

- ID: `concept.sample`
- Type: `concept`

A sample is a recorded sound triggered by a pattern event.

## Signal

- ID: `concept.signal`
- Type: `concept`

A signal is a continuous pattern of values over time.

## Adding a new Docs Page

- ID: `concept.technical-manual.docs.adding-a-new-docs-page`
- Type: `concept`

add a .mdx file in a path under website/src/pages/, e.g. website/src/pages/learn/code.mdx will be available under https://strudel.cc/learn/code/ (or locally under http://localhost:4321/learn/code/)

make sure to copy the top part of another existing docs page. Adjust the title accordingly

To add a link to the sidebar, add a new entry to SIDEBAR to config.ts

## In-Source Documentation

- ID: `concept.technical-manual.docs.in-source-documentation`
- Type: `concept`

You can add the in-source documentation for a function by using the JsDoc component. Import:

Usage:

name: function name, as named with @name in jsdoc

h: level of heading. 0 will hide the heading. Hiding it allows using a manual heading which results in a nav link being generated in the right sidebar.

hideDescription: if set, the description will be hidden

## Using the Mini REPL

- ID: `concept.technical-manual.docs.using-the-mini-repl`
- Type: `concept`

To add a Mini REPL, make sure to import:

add a mini repl with

client:idle is required to tell astro that the repl should be interactive, see Client Directive

tune: be any valid pattern code

punchcard: if added, a punchcard / pianoroll visualization is renderd

drawTime: time window for drawing, defaults to [0, 4]

canvasHeight: height of the canvas, defaults to 100px

See mini-notation.mdx for usage examples

## Writing jsdoc

- ID: `concept.technical-manual.docs.writing-jsdoc`
- Type: `concept`

Documentation is written with jsdoc comments. Example:

Before each build, these comments will be rendered into doc.json using jsdoc-json as a template

To regenerate the doc.json file manually, run npm run jsdoc-json

The file is used by the JsDoc component to find the documentation by name

Also, it is used for the examples.test.mjs snapshot test

How does Strudel do its Testing?

## Essential Packages

- ID: `concept.technical-manual.packages.essential-packages`
- Type: `concept`

These package are the most essential. You might want to use all of those if you’re using strudel in your project:

core: tidal pattern engine with core primitives

mini: mini notation parser + core bindings

transpiler: user code transpiler. syntax sugar + highlighting

## Language Extensions

- ID: `concept.technical-manual.packages.language-extensions`
- Type: `concept`

These packages extend the pattern language by specific functions

tonal: tonal functions for scales and chords

xen: microtonal / xenharmonic functions

## No Longer Maintained

- ID: `concept.technical-manual.packages.no-longer-maintained`
- Type: `concept`

react: react hooks and components for strudel

eval: old code transpiler

tone: bindings for Tone.js instruments and effects

webdirt: webdirt bindings, replaced by webaudio package

any @strudel.cycles/* packages have been renamed to @strudel/* since version 0.10.0.

## Outputs

- ID: `concept.technical-manual.packages.outputs`
- Type: `concept`

These packages provide bindings for different ways to output strudel patterns:

webaudio: the default webaudio output

osc: bindings to communicate via OSC

midi: webmidi bindings

csound: csound bindings

soundfonts: Soundfont support

serial: webserial bindings

## Overview

- ID: `concept.technical-manual.packages.overview`
- Type: `concept`

See the latest published packages on npm.
Here is an overview of all the packages:

## Tools

- ID: `concept.technical-manual.packages.tools`
- Type: `concept`

pnpm for package management, workspaces and publishing

lerna for bumping versions

see CONTRIBUTING.md for more info

## Umbrella Packages

- ID: `concept.technical-manual.packages.umbrella-packages`
- Type: `concept`

These packages give you a batteries-included point of getting started, and most likely the thing you’d want to use in your project:

repl: The Strudel REPL as a web component.

web: Strudel library for the browser, without UI.

To find out more about these two, read Using Strudel in Your Project

## Control Parameters

- ID: `concept.technical-manual.repl.control-parameters`
- Type: `concept`

To be able to manipulate multiple aspects of sound in parallel, so called control parameters are used to shape the value of each event. Example:

Here, the control parameter functions note, cutoff and s are used, where each controls a different property in the value object. Each control parameter function accepts a primitive value, a list of values to be sequenced into a Pattern, or a Pattern. In the example, note gets a Pattern from a mini-notation expression (double quoted), while cutoff and s are given a Number and a (single quoted) String respectively.

Strudel comes with a large default s…

## Footnotes

- ID: `concept.technical-manual.repl.footnote-label`
- Type: `concept`

REPL stands for read, evaluate, print/play, loop. It is friendly jargon for an interactive programming interface from computing heritage, usually for a commandline interface but also applied to live coding editors. ↩

## Highlighting Locations

- ID: `concept.technical-manual.repl.highlighting-locations`
- Type: `concept`

As seen in the examples above, both the mini-notation parser adds the source code locations using withLoc.
This location is calculated inside the m function, as the sum of 2 locations:

the location where the mini notation string begins, as obtained from the JS parser

the location of the substring inside the mini notation, as obtained from the mini notation parser

The sum of both is passed to withLoc to tell each element its location, which can be later used for highlighting when it’s active.

## Mini-notation

- ID: `concept.technical-manual.repl.mini-notation`
- Type: `concept`

While the transpilation allows JavaScript to express Patterns in a less verbose way, it is still preferable to use the mini-notation as a more compact way to express rhythm. Strudel aims to provide the same mini-notation features and syntax as used in Tidal.

The mini-notation parser is implemented using peggy, which allows generating performant parsers for Domain Specific Languages (DSLs) using a concise grammar notation. The generated parser turns the mini-notation string into an AST which is used to call the respective Strudel functions with the given structure. For example, "c3 [e3 g3]*2"…

## Mini Notation

- ID: `concept.technical-manual.repl.mini-notation-1`
- Type: `concept`

Another important part of the user code is the mini notation, which allows to express rhythms in a short manner.

the mini notation is implemented as a PEG grammar, living in the mini package

it is based on krill by Mdashdotdashn

the peg grammar is used to generate a parser with peggyjs

the generated parser takes a mini notation string and outputs an AST

the AST can then be used to construct a pattern using the regular Strudel API

Here’s an example AST for c3 [e3 g3]

which translates to seq(c3, seq(e3, g3))

## Output

- ID: `concept.technical-manual.repl.output`
- Type: `concept`

The last step is to trigger each event in the chosen output.
This is where the given time and value of each event is used to generate audio or any other form of time based output. The default output of the Strudel REPL is the WebAudio output. To understand what an output does, we first have to understand what control parameters are.

## Outputs

- ID: `concept.technical-manual.repl.outputs`
- Type: `concept`

Now that we know how the value of an hap is manipulated using control parameters, we can look at how outputs can use that value to generate anything. The scheduler above was calling the onSchedule function which is used to implement the output. A very simple version of the web audio output could look like this:

The above example will create an OscillatorNode for each hap, where the frequency is controlled by the note param. In essence, this is how the WebAudio API output of Strudel works, only with many more parameters to control synths, samples and effects.

I want to help, how do I contribu…

## Scheduling Events

- ID: `concept.technical-manual.repl.scheduling-events`
- Type: `concept`

After an instance of Pattern is obtained from the user code,
it is used by the scheduler to get queried for events. Once started, the scheduler runs at a fixed interval to query the active pattern for events within the current interval’s time span. A simplified implementation looks like this:

Note that the above code is simplified for illustrative purposes. The actual implementation has to work around imprecise callbacks of setInterval. More about the implementation details can be read in this blog post.

The fact that Pattern.queryArc is a pure function that maps a time span to a set of even…

## Transpilation & Evaluation

- ID: `concept.technical-manual.repl.transpilation-evaluation`
- Type: `concept`

In the JavaScript world, using transpilation is a common practise to be able to use language features that are not supported by the base language. Tools like babel will transpile code that contains unsupported language features into a version of the code without those features.

In the same tradition, Strudel can add a transpilation step to simplify the user code in the context of live coding. For example, the Strudel REPL lets the user create mini-notation patterns using just double quoted strings, while single quoted strings remain what they are:

is transpiled to:

Here, the string is wrapp…

## User Code

- ID: `concept.technical-manual.repl.user-code`
- Type: `concept`

To create a Pattern from the user code, two steps are needed:

Transpile the JS input code to make it functional

Evaluate the transpiled code

## Playing sounds

- ID: `concept.technical-manual.sounds.playing-sounds`
- Type: `concept`

Now here is what happens when a sound is played:
When the webaudio output plays a Hap, it will lookup and call the onTrigger function for the given s.
The returned node can then be connected to the rest of the standard effects chain
Having the stop function separate allows playing sounds via midi too, where you don’t know how long the noteon will last

## Registering a sound

- ID: `concept.technical-manual.sounds.registering-a-sound`
- Type: `concept`

All sounds are registered in the sound map, using the the registerSound function:

When registerSound is called, it registers { onTrigger, data } under the given name in a nanostore map.

## Time Modifier

- ID: `concept.time-modifier`
- Type: `concept`

A time modifier changes when or how often pattern events occur.

## modulation with signals

- ID: `concept.workshop.first-effects.modulation-with-signals`
- Type: `concept`

Instead of changing values stepwise, we can also control them with signals:

The basic waveforms for signals are sine, saw, square, tri 🌊

Try also random signals rand and perlin!

The gain is visualized as transparency in the pianoroll.

setting a range

By default, waves oscillate between 0 to 1. We can change that with range:

What happens if you flip the range values?

We can change the modulation speed with slow / fast:

The whole modulation will now take 8 cycles to repeat.

## Recap

- ID: `concept.workshop.first-effects.recap`
- Type: `concept`

Let us now take a look at some of Tidal’s typical pattern effects.

## Some basic effects

- ID: `concept.workshop.first-effects.some-basic-effects`
- Type: `concept`

low-pass filter

lpf = low pass filter

Change lpf to 200. Notice how it gets muffled. Think of it as standing in front of the club with the door closed 🚪.

Now let’s open the door… change it to 5000. Notice how it gets brighter ✨🪩

pattern the filter

Try adding more values

Notice how the pattern in lpf does not change the overall rhythm

We will learn how to automate with waves later…

vowel

gain

Rhythm is all about dynamics!

Remove .gain(...) and notice how flat it sounds.

Bring it back by undoing (ctrl+z)

Let’s combine all of the above into a little tune:

shape the sound with an ads…

## changing the sound

- ID: `concept.workshop.first-notes.changing-the-sound`
- Type: `concept`

Just like with unpitched sounds, we can change the sound of our notes with sound:

Try out different sounds:

gm_electric_guitar_muted

gm_acoustic_bass

gm_voice_oohs

gm_blown_bottle

sawtooth

square

triangle

how about bd, sd or hh?

remove .sound('...') completely

switch between sounds

stack multiple sounds

The note and sound patterns are combined!

We will see more ways to combine patterns later..

## Longer Sequences

- ID: `concept.workshop.first-notes.longer-sequences`
- Type: `concept`

Divide sequences with / to slow them down

The /4 plays the sequence in brackets over 4 cycles (=8s).

So each of the 4 notes is 2s long.

Try adding more notes inside the brackets and notice how it gets faster.

Play one per cycle with < ... >

In the last section, we learned that < ... > (angle brackets) can be used to play only one thing per cycle,
which is useful for longer melodies too:

Try adding more notes inside the brackets and notice how the tempo stays the same.

The angle brackets are actually just a shortcut:

<a b c> = [a b c]/3

<a b c d> = [a b c d]/4

…

Play one sequence per…

## numbers and notes

- ID: `concept.workshop.first-notes.numbers-and-notes`
- Type: `concept`

play notes with numbers

Try out different numbers!

Try decimal numbers, like 55.5

play notes with letters

Try out different letters (a - g).

Can you find melodies that are actual words? Hint: ☕ 😉 ⚪

add flats or sharps to play the black keys

play notes with letters in different octaves

Try out different octaves (1-8)

If you are not comfortable with the note letter system, it should be easier to use numbers instead.
Most of the examples below will use numbers for that reason.
We will also look at ways to make it easier to play the right notes later.

## Playing multiple patterns

- ID: `concept.workshop.first-notes.playing-multiple-patterns`
- Type: `concept`

If you want to play multiple patterns at the same time, make sure to write $: before each:

Try changing $ to _$ to mute a part!

This is starting to sound like actual music! We have sounds, we have notes, now the last piece of the puzzle is missing: effects

## Recap

- ID: `concept.workshop.first-notes.recap`
- Type: `concept`

Let’s recap what we’ve learned in this chapter:

New functions:

## Repeat & Elongate

- ID: `concept.workshop.first-notes.repeat-elongate`
- Type: `concept`

Elongate with @

Not using @ is like using @1. In the above example, c is 3 units long and eb is 1 unit long.

Try changing that number!

Elongate within sub-sequences

This groove is called a shuffle.
Each beat has two notes, where the first is twice as long as the second.
This is also sometimes called triplet swing. You’ll often find it in blues and jazz.

Replicate

Try switching between !, * and @

What’s the difference?

## Scales

- ID: `concept.workshop.first-notes.scales`
- Type: `concept`

Finding the right notes can be difficult.. Scales are here to help:

Try out different numbers. Any number should sound good!

Try out different scales:

C:major

A2:minor

D:dorian

G:mixolydian

A2:minor:pentatonic

F:major:pentatonic

automate scales

Just like anything, we can automate the scale with a pattern:

If you have no idea what these scale mean, don’t worry.
These are just labels for different sets of notes that go well together.

Take your time and you’ll find scales you like!

## Code Fields

- ID: `concept.workshop.first-sounds.code-fields`
- Type: `concept`

The workshop is full of interactive code fields. Let’s learn how to use those. Here is one:

⬆️ click into the text field above ⬆️

press ctrl+enter to play

change casio to metal

press ctrl+enter to update

press ctrl+. to stop

Congratulations, you are now live coding!

## Drum Sounds

- ID: `concept.workshop.first-sounds.drum-sounds`
- Type: `concept`

By default, Strudel comes with a wide selection of drum sounds:

These letter combinations stand for different parts of a drum set:

original image by Pbroks13

bd = bass drum

sd = snare drum

rim = rimshot

hh = hihat

oh = open hihat

lt = low tom

mt = middle tom

ht = high tom

rd = ride cymbal

cr = crash cymbal

Try out different drum sounds!

To change the sound character of our drums, we can use bank to change the drum machine:

In this example RolandTR909 is the name of the drum machine that we’re using.
It is a famous drum machine for house and techno beats.

Try changing RolandTR90…

## Recap

- ID: `concept.workshop.first-sounds.recap`
- Type: `concept`

Now we’ve learned the basics of the so called Mini-Notation, the rhythm language of Tidal.
This is what we’ve learned so far:

The Mini-Notation is usually used inside some function. These are the functions we’ve seen so far:

## Sequences

- ID: `concept.workshop.first-sounds.sequences`
- Type: `concept`

In the last example, we already saw that you can play multiple sounds in a sequence by separating them with a space:

Notice how the currently playing sound is highlighted in the code and also visualized below.

Try adding more sounds to the sequence!

The longer the sequence, the faster it runs

The content of a sequence will be squished into what’s called a cycle. A cycle is 2s long by default.

One per cycle with < .. >

Here is the same sequence, but this time sourrounded with < .. > (angle brackets):

This will play only one sound per cycle. With these brackets, the tempo doesn’t change w…

## Sounds

- ID: `concept.workshop.first-sounds.sounds`
- Type: `concept`

We have just played a sound with sound like this:

casio is one of many standard sounds.

Try out a few other sounds:

You might hear a little pause while the sound is loading

Change Sample Number with :

One Sound can contain multiple samples (audio files).

You can select the sample by appending : followed by a number to the name:

Try different sound / sample number combinations.

Not adding a number is like doing :0

Now you know how to use different sounds.
For now we’ll stick to this little selection of sounds, but we’ll find out how to load your own sounds later.

## Contribute to Strudel

- ID: `concept.workshop.getting-started.contribute-to-strudel`
- Type: `concept`

You can contribute to it clicking ‘Edit this page’ in the top right, or by visiting the Strudel Codeberg page.

## Getting Started

- ID: `concept.workshop.getting-started.getting-started`
- Type: `concept`

The best way to start learning Strudel is the workshop.
If you’re ready to dive in, let’s start with your first sounds

## Show me some demos!

- ID: `concept.workshop.getting-started.show-me-some-demos`
- Type: `concept`

Here are some examples of how strudel can sound:

These examples cannot fully encompass the variety of things you can do, so check out the showcase for some videos of how people use Strudel.

## Strudel REPL and MiniREPL

- ID: `concept.workshop.getting-started.strudel-repl-and-minirepl`
- Type: `concept`

The main place to actually make music with Strudel is the Strudel REPL (what is a REPL?), but in these pages you will also encounter interactive “MiniREPLs” where you can listen to and edit Strudel patterns.
Try clicking the play icon below:

Then edit the text so it reads s("bd sd cp hh") and click the refresh icon.
Congratulations, you have now live coded your first Strudel pattern!

## What can you do with Strudel?

- ID: `concept.workshop.getting-started.what-can-you-do-with-strudel`
- Type: `concept`

Live code music: make music with code in real time.

Algorithmic composition: compose music using tidal’s unique approach to pattern manipulation.

Teaching: focussing on a low barrier of entry, Strudel is a good fit for teaching music and code at the same time.

Integrate into your existing music setup: either via MIDI or OSC, you can use Strudel as a really flexible sequencer.

## What is Strudel?

- ID: `concept.workshop.getting-started.what-is-strudel`
- Type: `concept`

With Strudel, you can expressively write dynamic music pieces.

Strudel is a version of Tidal Cycles written in JavaScript, initiated by Alex McLean and Felix Roos in 2022, quickly growing into a collective free/open source project with major contributors and maintainers including Jade Rowland and Aria.
Tidal Cycles, also known as Tidal, is a language for algorithmic pattern, and though it is most commonly used for making music, it can be used for any kind of pattern making activity, including weaving.

Tidal was first implemented as a library written in the Haskell functional programming lang…

## delay

- ID: `effect.delay`
- Type: `effect`

Delay effect.

## Cat Pattern

- ID: `example.cat-pattern`
- Type: `example`

Concatenate patterns one per cycle.

## Fast Pattern

- ID: `example.fast-pattern`
- Type: `example`

Speed up a pattern.

## Jux Stereo

- ID: `example.jux-stereo`
- Type: `example`

Apply an effect in the right channel.

## Method Euclid

- ID: `example.method-euclid`
- Type: `example`

Create a Euclidean rhythm.

## Method Fast

- ID: `example.method-fast`
- Type: `example`

Speed up a pattern using a method.

## Mini Grouping

- ID: `example.mini-grouping`
- Type: `example`

Subdivide an event slot.

## Mini Multiplication

- ID: `example.mini-multiplication`
- Type: `example`

Repeat a sequence within one cycle.

## Mini Parallel

- ID: `example.mini-parallel`
- Type: `example`

Play a chord.

## Mini Rest

- ID: `example.mini-rest`
- Type: `example`

Insert a rest.

## Mini Sequence

- ID: `example.mini-sequence`
- Type: `example`

Sequence events in mini notation.

## N Scale

- ID: `example.n-scale`
- Type: `example`

Select scale degrees.

## Note Chord

- ID: `example.note-chord`
- Type: `example`

Play a sequence of notes.

## Rev Pattern

- ID: `example.rev-pattern`
- Type: `example`

Reverse each cycle.

## Run Scale

- ID: `example.run-scale`
- Type: `example`

Generate an ascending scale pattern.

## Segment Signal

- ID: `example.segment-signal`
- Type: `example`

Sample a continuous signal.

## Seq Pattern

- ID: `example.seq-pattern`
- Type: `example`

Sequence patterns within one cycle.

## Slow Pattern

- ID: `example.slow-pattern`
- Type: `example`

Slow down a pattern.

## Sound Basic

- ID: `example.sound-basic`
- Type: `example`

Play a bass drum sample.

## Stack Chord

- ID: `example.stack-chord`
- Type: `example`

Layer patterns simultaneously.

## Struct Rhythm

- ID: `example.struct-rhythm`
- Type: `example`

Apply a rhythmic structure.

## aliasBank

- ID: `function.aliasbank`
- Type: `function`

Register an alias for a bank of sounds.

## all

- ID: `function.all`
- Type: `function`

Applies a function to all the running patterns. Note that the patterns are grouped together into a single stack before the function is applied. This is probably what you want, but see each for a version that applies the function to each pattern separately. Note: Patterns must be labeled (e.g. with $: ) to be picked up by all . An unlabeled pattern such as note("c4") is not registered and will produce no audio when all is present. Use $: note("c4") instead. $: sound("bd - cp sd") $: sound("hh*8") all(fast("<2 3 ")) $: sound("bd - cp sd") $: sound("hh*8") all(x = x.pianoroll())

## applyGradualLowpass

- ID: `function.applygraduallowpass`
- Type: `function`

Strudel function `applyGradualLowpass` from the superdough package with documented parameters.

## arrange

- ID: `function.arrange`
- Type: `function`

Allows to arrange multiple patterns together over multiple cycles. Takes a variable number of arrays with two elements specifying the number of cycles and the pattern to use.

## asym

- ID: `function.asym`
- Type: `function`

Asymmetrical diode distortion

## backgroundImage

- ID: `function.backgroundimage`
- Type: `function`

Strudel function `backgroundImage` from the core package with documented parameters.

## base

- ID: `function.base`
- Type: `function`

Creates a pattern of numbers in base b from a number or pattern of numbers limited to d digits long from the right

## berlin

- ID: `function.berlin`
- Type: `function`

Generates a continuous pattern of [berlin noise](conceived by Jame Coyne and Jade Rowland as a joke but turned out to be surprisingly cool and useful, like perlin noise but with sawtooth waves), in the range 0..1.

## binary

- ID: `function.binary`
- Type: `function`

Creates a binary pattern from a number.

## binaryL

- ID: `function.binaryl`
- Type: `function`

Creates a binary list pattern from a number.

## binaryN

- ID: `function.binaryn`
- Type: `function`

Creates a binary pattern from a number, padded to n bits long.

## binaryNL

- ID: `function.binarynl`
- Type: `function`

Creates a binary list pattern from a number, padded to n bits long.

## bite

- ID: `function.bite`
- Type: `function`

Splits a pattern into the given number of slices, and plays them according to a pattern of slice numbers. Similar to slice , but slices up patterns rather than sound samples.

## brand

- ID: `function.brand`
- Type: `function`

A continuous pattern of 0 or 1 (binary random)

## brandBy

- ID: `function.brandby`
- Type: `function`

A continuous pattern of 0 or 1 (binary random), with a probability for the value being 1

## calculateContextLength

- ID: `function.calculatecontextlength`
- Type: `function`

Calculate the context length in number of samples based on a list of checkpoints and the samplerate per second.

## cat

- ID: `function.cat`
- Type: `function`

Concatenate patterns, one per cycle.

## chebyshev

- ID: `function.chebyshev`
- Type: `function`

Distortion via Chebyshev polynomials

## choose

- ID: `function.choose`
- Type: `function`

Chooses randomly from the given list of elements.

## chooseCycles

- ID: `function.choosecycles`
- Type: `function`

Picks one of the elements at random each cycle.

## chooseIn

- ID: `function.choosein`
- Type: `function`

As with {choose}, but the structure comes from the chosen values, rather than the pattern you're using to choose with.

## chooseInWith

- ID: `function.chooseinwith`
- Type: `function`

As with {chooseWith}, but the structure comes from the chosen values, rather than the pattern you're using to choose with.

## chooseWith

- ID: `function.choosewith`
- Type: `function`

Choose from the list of values (or patterns of values) using the given pattern of numbers, which should be in the range of 0..1

## Chyx

- ID: `function.chyx`
- Type: `function`

BYTE BEATS

## cleanupUi

- ID: `function.cleanupui`
- Type: `function`

Strudel function `cleanupUi` from the core package.

## close

- ID: `function.close`
- Type: `function`

The same as open , but goes from 1 to 0 over one cycle, and then stays on 0 forever.

## code2hash

- ID: `function.code2hash`
- Type: `function`

converts unicode text into a URL hash

## cosine

- ID: `function.cosine`
- Type: `function`

A cosine signal between 0 and 1.

## cosine2

- ID: `function.cosine2`
- Type: `function`

A cosine signal between -1 and 1 (like cosine , but bipolar).

## createClock

- ID: `function.createclock`
- Type: `function`

Creates a Web Audio Clock

## createParam

- ID: `function.createparam`
- Type: `function`

Strudel function `createParam` from the core package with documented parameters.

## createParams

- ID: `function.createparams`
- Type: `function`

Strudel function `createParams` from the core package with documented parameters.

## cubic

- ID: `function.cubic`
- Type: `function`

Cubic polynomial distortion

## cyclesPer

- ID: `function.cyclesper`
- Type: `function`

A pattern measuring the duration of events, in cycles per event. cyclesPer doesn't have structure itself, but takes structure, and therefore event durations, from the pattern that it is combined with. For example cyclesPer.struct("1 1 [1 1] 1") would give the same as "0.25 0.25 [0.125 0.125] 0.25" . See also its reciprocal, per , also known as perCycle .

## cycleToSeconds

- ID: `function.cycletoseconds`
- Type: `function`

converts the cycle into seconds

## diode

- ID: `function.diode`
- Type: `function`

Diode-emulating distortion

## drawLine

- ID: `function.drawline`
- Type: `function`

Intended for a debugging, drawLine renders the pattern as a string, where each character represents the same time span. Should only be used with single characters as values, otherwise the character slots will be messed up. Character legend: "|" cycle separator "-" hold previous value "." silence

## each

- ID: `function.each`
- Type: `function`

Applies a function to each of the running patterns separately. This is intended for future use with upcoming 'stepwise' features. See all for a version that applies the function to all the patterns stacked together into a single pattern. Note: Patterns must be labeled (e.g. with $: ) to be picked up by each . An unlabeled pattern such as note("c4") is not registered and will produce no audio when each is present. Use $: note("c4") instead. $: sound("bd - cp sd") $: sound("hh*8") each(fast("<2 3 "))

## errorLogger

- ID: `function.errorlogger`
- Type: `function`

Logs an error to the system and/or Strudel REPL console.

## _euclidRot

- ID: `function.euclidrot`
- Type: `function`

Strudel function `_euclidRot` from the pattern package.

## ExportCheckpoint

- ID: `function.exportcheckpoint`
- Type: `function`

Strudel function `ExportCheckpoint` from the webaudio package.

## fast

- ID: `function.fast`
- Type: `function`

Speed up a pattern.

## fit

- ID: `function.fit`
- Type: `function`

Makes the sample fit its event duration. Good for rhythmical loops like drum breaks. Similar to loopAt .

## focus

- ID: `function.focus`
- Type: `function`

Similar to compress , but doesn't leave gaps, and the 'focus' can be bigger than a cycle

## fold

- ID: `function.fold`
- Type: `function`

Wavefolding distortion

## fromBipolar

- ID: `function.frombipolar`
- Type: `function`

Strudel function `fromBipolar` from the pattern package.

## func

- ID: `function.func`
- Type: `function`

Strudel function `func` from the core package with documented parameters.

## gap

- ID: `function.gap`
- Type: `function`

Does absolutely nothing, but with a given metrical 'steps'

## generateGraph

- ID: `function.generategraph`
- Type: `function`

Creates a canvas element showing a graph of the given data.

## generateReverb

- ID: `function.generatereverb`
- Type: `function`

Generates a reverb impulse response.

## getAllChannelData

- ID: `function.getallchanneldata`
- Type: `function`

Strudel function `getAllChannelData` from the superdough package with documented parameters.

## getClockTime

- ID: `function.getclocktime`
- Type: `function`

Get the current clock time in seconds (onSchedule time)

## getControlName

- ID: `function.getcontrolname`
- Type: `function`

Strudel function `getControlName` from the core package with documented parameters.

## getCps

- ID: `function.getcps`
- Type: `function`

Get the current cycles per second

## getCurrentKeyboardState

- ID: `function.getcurrentkeyboardstate`
- Type: `function`

returns the all the keys currently being pressed or released

## getDuration

- ID: `function.getduration`
- Type: `function`

Returns the duration, in seconds, of the given sample. Has optional param n (for instance, the 2 in s("casio:2") ) Note: must be called with await, otherwise you'll get a pending Promise object.

## getExportCheckpoints

- ID: `function.getexportcheckpoints`
- Type: `function`

Queries the pattern from begin to end and returns a list of checkpoints that signify the places in the pattern where the cps changes. If maxCheckpointDuration is specified, additional checkpoints will be inserted if the time difference between two checkpoints is longer than the specified value. The returned list of checkpoints will always have at least 2 checkpoints, signifying the start and end of the query.

## getFrequency

- ID: `function.getfrequency`
- Type: `function`

Given a hap, returns the frequency of the note or freq, if defined Given a note, returns the frequency of that note getFreq('c3') Given a midi note number, returns the frequency of that midi note getFreq('c3')

## getIsStarted

- ID: `function.getisstarted`
- Type: `function`

Has the scheduler started? In the repl, this returns true only after the full pattern code has successfully executed without errors, including any prebake files, or if the scheduler was already running from a previous pattern update.

## getPattern

- ID: `function.getpattern`
- Type: `function`

Get the currently running pattern

## getPerformanceTimeSeconds

- ID: `function.getperformancetimeseconds`
- Type: `function`

The total time that strudel has been running

## getScheduleFunc

- ID: `function.getschedulefunc`
- Type: `function`

Gets the function that applies a function for a given time and cps

## getTime

- ID: `function.gettime`
- Type: `function`

Get the current cycle time as a number

## Hap

- ID: `function.hap`
- Type: `function`

Create a hap. Create a hap. Haps and patterns are considered immutable, but you can create a new pattern with modified haps with functions like {@link Pattern#withHaps} and {@link Pattern#withValue}.

## hard

- ID: `function.hard`
- Type: `function`

Hard-clipping distortion

## hash2code

- ID: `function.hash2code`
- Type: `function`

converts the URL hash into unicode text

## hsl

- ID: `function.hsl`
- Type: `function`

Sets the pattern's color to the given hsl

## hsla

- ID: `function.hsla`
- Type: `function`

Sets the pattern's color to the given hsla

## hurry

- ID: `function.hurry`
- Type: `function`

Both speeds up the pattern (like 'fast') and the sample playback (like 'speed').

## irand

- ID: `function.irand`
- Type: `function`

A continuous pattern of random integers, between 0 and n-1.

## isaw

- ID: `function.isaw`
- Type: `function`

A sawtooth signal between 1 and 0 (like saw , but flipped).

## isaw2

- ID: `function.isaw2`
- Type: `function`

A sawtooth signal between 1 and -1 (like saw2 , but flipped).

## isControlName

- ID: `function.iscontrolname`
- Type: `function`

checks if a given control is registered

## isPattern

- ID: `function.ispattern`
- Type: `function`

checks if the given thing is an pattern

## isquare

- ID: `function.isquare`
- Type: `function`

A square signal between 1 and 0 (like square but flipped).

## isquare2

- ID: `function.isquare2`
- Type: `function`

A square signal between 1 and -1 (like isquare , but bipolar).

## itri

- ID: `function.itri`
- Type: `function`

An inverted triangle signal between 1 and 0 (like tri , but flipped).

## itri2

- ID: `function.itri2`
- Type: `function`

An inverted triangle signal between -1 and 1 (like itri , but bipolar).

## jux

- ID: `function.jux`
- Type: `function`

Apply a function only in the right channel.

## juxBy

- ID: `function.juxby`
- Type: `function`

Jux with adjustable stereo width. 0 = mono, 1 = full stereo.

## juxFlip

- ID: `function.juxflip`
- Type: `function`

Like jux, but flips the ears each cycle.

## juxFlipBy

- ID: `function.juxflipby`
- Type: `function`

Like juxBy, except it flips the ears each cycle.

## S

- ID: `function.kabelsalat-s`
- Type: `function`

Kabelsalat helper for wrapping Strudel expressions, documented in @strudel/core@1.3.0 Pattern.K JSDoc.

## _keyDown

- ID: `function.keydown`
- Type: `function`

Strudel function `_keyDown` from the pattern package with documented parameters.

## logger

- ID: `function.logger`
- Type: `function`

Strudel function `logger` from the pattern package with documented parameters.

## mapArgs

- ID: `function.mapargs`
- Type: `function`

map over the arguments of a function

## midi2note

- ID: `function.midi2note`
- Type: `function`

Strudel function `midi2note` from the pattern package with documented parameters.

## morph

- ID: `function.morph`
- Type: `function`

Takes two binary rhythms represented as lists of 1s and 0s, and a number between 0 and 1 that morphs between them. The two lists should contain the same number of true values.

## mousex

- ID: `function.mousex`
- Type: `function`

The mouse's x position value ranges from 0 to 1.

## mousey

- ID: `function.mousey`
- Type: `function`

The mouse's y position value ranges from 0 to 1.

## n

- ID: `function.n`
- Type: `function`

Select an index into a scale, chord or sample map.

## note

- ID: `function.note`
- Type: `function`

Create a pattern of notes.

## nothing

- ID: `function.nothing`
- Type: `function`

Strudel function `nothing` from the pattern package.

## numeralArgs

- ID: `function.numeralargs`
- Type: `function`

converts the arguments of a function into numbers

## objectMap

- ID: `function.objectmap`
- Type: `function`

maps over the entries of an object

## OLAProcessor

- ID: `function.olaprocessor`
- Type: `function`

Strudel function `OLAProcessor` from the superdough package.

## open

- ID: `function.open`
- Type: `function`

A signal that goes from 0 to 1 over one cycle, and then stays at 1 forever. Mainly useful in combination with other functions that reset the cycle. See also close .

## parray

- ID: `function.parray`
- Type: `function`

Turns a list of patterns into a single pattern which outputs list-values

## parseNumeral

- ID: `function.parsenumeral`
- Type: `function`

parses a number. supports midi notes as strings

## per

- ID: `function.per`
- Type: `function`

A pattern measuring the 'shortness' of events, or in other words, the duration of pattern events, in events per cycle. per doesn't have structure itself, but takes structure, and therefore event durations, from the pattern that it is combined with. For example per.struct("1 1 [1 1] 1") would give the same as "4 4 [8 8] 4" . See also its reciprocal, cyclesPer .

## perlin

- ID: `function.perlin`
- Type: `function`

Generates a continuous pattern of perlin noise , in the range 0..1.

## perx

- ID: `function.perx`
- Type: `function`

Like per but measures the shortness of events according to an exponential curve. In particular, where the event duration halves, the returned value increases by one. perx.struct("1 1 [1 [1 1]] 1") would therefore be the same as "3 3 [4 [5 5]] 3" .

## pianoroll

- ID: `function.pianoroll`
- Type: `function`

Visualises a pattern as a scrolling 'pianoroll', displayed in the background of the editor. To show a pianoroll for all running patterns, use all(pianoroll) . To have a pianoroll appear below a pattern instead, prefix with _ , e.g.: sound("bd sd")._pianoroll() .

## pickAndRename

- ID: `function.pickandrename`
- Type: `function`

Selects entries from source and renames them via map

## pickmodOut

- ID: `function.pickmodout`
- Type: `function`

The same as pickOut , but if you pick a number greater than the size of the list, it wraps around, rather than sticking at the maximum value.

## pickOut

- ID: `function.pickout`
- Type: `function`

Similar to pick , but it applies an outerJoin instead of an innerJoin.

## pitchwheel

- ID: `function.pitchwheel`
- Type: `function`

Renders a pitch circle to visualize frequencies within one octave

## polymeter

- ID: `function.polymeter`
- Type: `function`

Experimental Aligns the steps of the patterns, creating polymeters. The patterns are repeated until they all fit the cycle. For example, in the below the first pattern is repeated twice, and the second is repeated three times, to fit the lowest common multiple of six steps.

## press

- ID: `function.press`
- Type: `function`

Syncopates a rhythm, by shifting each event halfway into its timespan.

## pressBy

- ID: `function.pressby`
- Type: `function`

Like press, but allows you to specify the amount by which each event is shifted. pressBy(0.5) is the same as press, while pressBy(1/3) shifts each event by a third of its timespan.

## pure

- ID: `function.pure`
- Type: `function`

Strudel function `pure` from the pattern package with documented parameters.

## rand

- ID: `function.rand`
- Type: `function`

A continuous pattern of random numbers, between 0 and 1.

## rand2

- ID: `function.rand2`
- Type: `function`

A continuous pattern of random numbers, between -1 and 1

## randL

- ID: `function.randl`
- Type: `function`

Creates a list of random numbers of the given length

## randomSample

- ID: `function.randomsample`
- Type: `function`

Strudel function `randomSample` from the superdough package.

## ref

- ID: `function.ref`
- Type: `function`

exposes a custom value at query time. basically allows mutating state without evaluation

## register

- ID: `function.register`
- Type: `function`

Registers a new pattern method. The method is added to the Pattern class + the standalone function is returned from register.

## registerControl

- ID: `function.registercontrol`
- Type: `function`

Strudel function `registerControl` from the core package with documented parameters.

## registerMultiControl

- ID: `function.registermulticontrol`
- Type: `function`

Strudel function `registerMultiControl` from the core package with documented parameters.

## reify

- ID: `function.reify`
- Type: `function`

Turns something into a pattern via pure(), unless it's already a pattern. If a string parser is set via {@link setStringParser}, that is used to reify strings.

## renderPatternAudioInChunks

- ID: `function.renderpatternaudioinchunks`
- Type: `function`

Renders a whole pattern to an OfflineAudioContext in small chunks. Rendering in chunks provides better rendering performance by keeping the overall audio graph smaller. Not suppoerted on Firefox

## renderPatternAudioWhole

- ID: `function.renderpatternaudiowhole`
- Type: `function`

Renders a whole pattern to an OfflineAudioContext in one go.

## repl

- ID: `function.repl`
- Type: `function`

Creates a new Repl

## replicate

- ID: `function.replicate`
- Type: `function`

Experimental replicate is similar to extend , except that replicate will "replicate" the thing being extended. This will only differ from extend when the input pattern differs from cycle to cycle.

## rev

- ID: `function.rev`
- Type: `function`

Reverse each cycle of a pattern.

## run

- ID: `function.run`
- Type: `function`

Create a pattern of numbers from 0 to n-1.

## samples

- ID: `function.samples`
- Type: `function`

Loads a collection of samples to use with s

## saw

- ID: `function.saw`
- Type: `function`

A sawtooth signal between 0 and 1.

## saw2

- ID: `function.saw2`
- Type: `function`

A sawtooth signal between -1 and 1 (like saw , but bipolar).

## scheduleHapsChunk

- ID: `function.schedulehapschunk`
- Type: `function`

Schedule all haps between 2 checkpoints

## scramble

- ID: `function.scramble`
- Type: `function`

Slices a pattern into the given number of parts, then plays those parts at random. Similar to shuffle , but parts might be played more than once, or not at all, per cycle.

## scut

- ID: `function.scut`
- Type: `function`

Similar to 'cut', but notes that begin at the same time don't cut eachother off.

## secondsPer

- ID: `function.secondsper`
- Type: `function`

A pattern measuring the duration of events, in seconds per event. secondsPer doesn't have structure itself, but takes structue, and therefore event durations, from the pattern that it is combined with. For example secondsPer.struct("1 1 [1 1] 1") with cps = 1 would give the same as "0.25 0.25 [0.125 0.125] 0.25" .

## segment

- ID: `function.segment`
- Type: `function`

Sample a continuous pattern at a rate.

## seq

- ID: `function.seq`
- Type: `function`

Concatenate patterns within one cycle.

## seqPLoop

- ID: `function.seqploop`
- Type: `function`

Similarly to arrange , allows you to arrange multiple patterns together over multiple cycles. Unlike arrange , you specify a start and stop time for each pattern rather than duration, which means that patterns can overlap.

## sequenceP

- ID: `function.sequencep`
- Type: `function`

Takes a list of patterns, and returns a pattern of lists.

## setClockTime

- ID: `function.setclocktime`
- Type: `function`

define how the clock time should be computed

## setcpm

- ID: `function.setcpm`
- Type: `function`

Changes the global tempo to the given cycles per minute

## setCpsFunc

- ID: `function.setcpsfunc`
- Type: `function`

define how Cycles per seconds are computed

## setDefaultJoin

- ID: `function.setdefaultjoin`
- Type: `function`

Sets the default method of combining events from two patterns (aka alignment ) in Strudel. The default method is 'in', meaning that patterns to the left will (typically) dictate the event timings when combined with patterns to the right. By changing alignment to 'out', the opposite will happen. With 'mix', they will combine their event timings. Note that we say the default method, because alignments can also be set explicitly with calls like 'add.mix', 'set.squeeze', etc.

## setGainCurve

- ID: `function.setgaincurve`
- Type: `function`

Apply a function to all gains provided in patterns. Can be used to rescale gain to be quadratic, exponential, etc. rather than linear

## setIsStarted

- ID: `function.setisstarted`
- Type: `function`

start/stop the scheduler

## setMaxPolyphony

- ID: `function.setmaxpolyphony`
- Type: `function`

Set the max polyphony. If notes are ringing out via release then they will start to die out in first-in-first-out order once the max polyphony has been hit

## setPattern

- ID: `function.setpattern`
- Type: `function`

Set the currently running pattern

## setScheduleFunc

- ID: `function.setschedulefunc`
- Type: `function`

Set the function that applies a function for a given time and cps

## setTime

- ID: `function.settime`
- Type: `function`

define how the cycle time should be computed

## shuffle

- ID: `function.shuffle`
- Type: `function`

Slices a pattern into the given number of parts, then plays those parts in random order. Each part will be played exactly once per cycle.

## signal

- ID: `function.signal`
- Type: `function`

Creates a "signal", an unstructured pattern consisting of a single value that changes over time.

## silence

- ID: `function.silence`
- Type: `function`

A silent pattern.

## sine

- ID: `function.sine`
- Type: `function`

A sine signal between 0 and 1.

## sine2

- ID: `function.sine2`
- Type: `function`

A sine signal between -1 and 1 (like sine , but bipolar).

## sinefold

- ID: `function.sinefold`
- Type: `function`

Wavefolding distortion composed with sinusoid

## slow

- ID: `function.slow`
- Type: `function`

Slow down a pattern.

## slowcatPrime

- ID: `function.slowcatprime`
- Type: `function`

Concatenation: combines a list of patterns, switching between them successively, one per cycle. Unlike slowcat, this version will skip cycles.

## smooth

- ID: `function.smooth`
- Type: `function`

Turns a pattern of numbers into a continuous signal. Each number in the pattern specifies the value at its onset, and over the duration of the hap, it will linearly transition to the value of the next hap. Alternatively, the end value of a hap can be specified explicitly using array notation, in which case there will be a hard jump from the end value of the hap, and the begin value of the next hap. Similar to other signals like saw or perlin , this signal should be sampled at regular intervals to actually get the desired result.

## soft

- ID: `function.soft`
- Type: `function`

Soft-clipping distortion

## sound

- ID: `function.sound`
- Type: `function`

Play a named sound or synthesizer.

## soundAlias

- ID: `function.soundalias`
- Type: `function`

Register an alias for a sound.

## spiral

- ID: `function.spiral`
- Type: `function`

Displays a spiral visual.

## splice

- ID: `function.splice`
- Type: `function`

Works the same as slice, but changes the playback speed of each slice to match the duration of its step.

## square

- ID: `function.square`
- Type: `function`

A square signal between 0 and 1.

## square2

- ID: `function.square2`
- Type: `function`

A square signal between -1 and 1 (like square , but bipolar).

## squeeze

- ID: `function.squeeze`
- Type: `function`

Pick from the list of values (or patterns of values) via the index using the given pattern of integers. The selected pattern will be compressed to fit the duration of the selecting event

## stack

- ID: `function.stack`
- Type: `function`

Play patterns simultaneously.

## steady

- ID: `function.steady`
- Type: `function`

A signal consisting of a constant value. Similar to {@link pure}, except that function creates a pattern with one event per cycle, whereas 'steady' patterns don't have a discrete structure.

## stepalt

- ID: `function.stepalt`
- Type: `function`

Experimental Concatenates patterns stepwise, according to an inferred 'steps per cycle'. Similar to stepcat , but if an argument is a list, the whole pattern will alternate between the elements in the list.

## stepcat

- ID: `function.stepcat`
- Type: `function`

'Concatenates' patterns like fastcat , but proportional to a number of steps per cycle. The steps can either be inferred from the pattern, or provided as a [length, pattern] pair. Has the alias timecat .

## stringifyValues

- ID: `function.stringifyvalues`
- Type: `function`

Takes values -- typically derived from events, i.e. hap s -- and renders them into a readable format

## struct

- ID: `function.struct`
- Type: `function`

Apply a rhythmic structure to a pattern.

## stut

- ID: `function.stut`
- Type: `function`

Deprecated. Like echo, but the last 2 parameters are flipped.

## tables

- ID: `function.tables`
- Type: `function`

Loads a collection of wavetables to use with s

## time

- ID: `function.time`
- Type: `function`

A signal representing the cycle time.

## toBipolar

- ID: `function.tobipolar`
- Type: `function`

Strudel function `toBipolar` from the pattern package.

## tri

- ID: `function.tri`
- Type: `function`

A triangle signal between 0 and 1.

## tri2

- ID: `function.tri2`
- Type: `function`

A triangle signal between -1 and 1 (like tri , but bipolar).

## unionWithObj

- ID: `function.unionwithobj`
- Type: `function`

combine two objects into one

## uniq

- ID: `function.uniq`
- Type: `function`

Remove duplicates from list

## uniqsort

- ID: `function.uniqsort`
- Type: `function`

Remove duplicate primitives from list, sorting in the process. Mutates argument! Use {@link uniqsortr} for objects instead.

## uniqsortr

- ID: `function.uniqsortr`
- Type: `function`

Remove duplicate objects from list, sorting in the process. Mutates argument! Use {@link uniqsort} for primitives instead.

## useRNG

- ID: `function.userng`
- Type: `function`

Sets which random number generator to use. Historically Strudel would use useRNG('legacy') , which remains the default. To use a new more statistically precise RNG, try useRNG('precise') .

## wchoose

- ID: `function.wchoose`
- Type: `function`

Chooses randomly from the given list of elements by giving a probability to each element

## wchooseCycles

- ID: `function.wchoosecycles`
- Type: `function`

Picks one of the elements at random each cycle by giving a probability to each element

## withSeed

- ID: `function.withseed`
- Type: `function`

Modify a pattern by applying a function to the randomSeed control if present

## withVal

- ID: `function.withval`
- Type: `function`

Strudel function `withVal` from the core package with documented parameters.

## xfade

- ID: `function.xfade`
- Type: `function`

Cross-fades between left and right from 0 to 1: 0 = (full left, no right) .5 = (both equal) 1 = (no left, full right)

## zip

- ID: `function.zip`
- Type: `function`

Experimental 'zips' together the steps of the provided patterns. This can create a long repetition, taking place over a single, dense cycle. Using pace to set the number of steps per cycle is therefore usually recommended.

## add

- ID: `method.add`
- Type: `method`

Assumes a pattern of numbers. Adds the given number to each item in the pattern.

## addVoicings

- ID: `method.addvoicings`
- Type: `method`

Adds a new custom voicing dictionary.

## adsr

- ID: `method.adsr`
- Type: `method`

ADSR envelope: Combination of Attack, Decay, Sustain, and Release.

## almostAlways

- ID: `method.almostalways`
- Type: `method`

Shorthand for .sometimesBy(0.9, fn)

## almostNever

- ID: `method.almostnever`
- Type: `method`

Shorthand for .sometimesBy(0.1, fn)

## always

- ID: `method.always`
- Type: `method`

Shorthand for .sometimesBy(1, fn) (always calls fn)

## anchor

- ID: `method.anchor`
- Type: `method`

The top note to align the voicing to. Defaults to c5

## and

- ID: `method.and`
- Type: `method`

performs a && b

## appBoth

- ID: `method.appboth`
- Type: `method`

Strudel pattern method `appBoth` from the pattern package with documented parameters.

## appLeft

- ID: `method.appleft`
- Type: `method`

Strudel pattern method `appLeft` from the pattern package with documented parameters.

## apply

- ID: `method.apply`
- Type: `method`

Applies the given function to the pattern. Like layer, but with a single function:

## applyHannWindow

- ID: `method.applyhannwindow`
- Type: `method`

Apply Hann window in-place

## appRight

- ID: `method.appright`
- Type: `method`

Strudel pattern method `appRight` from the pattern package with documented parameters.

## appWhole

- ID: `method.appwhole`
- Type: `method`

Strudel pattern method `appWhole` from the pattern package with documented parameters.

## arp

- ID: `method.arp`
- Type: `method`

Selects indices in in stacked notes.

## arpWith

- ID: `method.arpwith`
- Type: `method`

Selects indices in in stacked notes.

## as

- ID: `method.as`
- Type: `method`

Sets properties in a batch.

## asNumber

- ID: `method.asnumber`
- Type: `method`

Creates a new pattern with all values parsed as numerals.

## attack

- ID: `method.attack`
- Type: `method`

Amplitude envelope attack time: Specifies how long it takes for the sound to reach its peak value, relative to the onset.

## band

- ID: `method.band`
- Type: `method`

Performs a bitwise and on each number and the given factor

## bank

- ID: `method.bank`
- Type: `method`

Select the sound bank to use. To be used together with s . The bank name (+ "_") will be prepended to the value of s .

## beat

- ID: `method.beat`
- Type: `method`

Changes the structure of a pattern by dividing the cycle into equal segments (total number of beats) and allowing to specify at which segment (beat) the pattern is played.

## begin

- ID: `method.begin`
- Type: `method`

A pattern of numbers from 0 to 1. Skips the beginning of each sample, e.g. 0.25 to cut off the first quarter from each sample.

## blshift

- ID: `method.blshift`
- Type: `method`

Performs a bitwise left shift on each number by the given factor

## bmod

- ID: `method.bmod`
- Type: `method`

Modulates with the output from a given bus . Can be called in sequence like pat.bmod(...).bmod(...) to set up multiple modulators Send to an audio bus with otherPat.bus(..) . There are two ways to declare which control will be modulated: Explicitly put control in the config (e.g. bmod({ id: 2, c: "lpf" }) ) If the control parameter is absent, the control immediately before the bmod call will be used (e.g. s("saw").lpf(500).bmod({ id: 2 }) to modulate lpf ) Modulators can be referred to by id so that they can be updated later e.g. inside a sometimes . See example below.

## bor

- ID: `method.bor`
- Type: `method`

Performs a bitwise or on each number and the given factor

## bpattack

- ID: `method.bpattack`
- Type: `method`

Sets the attack duration for the bandpass filter envelope.

## bpdc

- ID: `method.bpdc`
- Type: `method`

DC offset of the LFO for the bandpass filter

## bpdecay

- ID: `method.bpdecay`
- Type: `method`

Sets the decay duration for the bandpass filter envelope.

## bpdepth

- ID: `method.bpdepth`
- Type: `method`

Depth of the LFO for the bandpass filter

## bpdepthfrequency

- ID: `method.bpdepthfrequency`
- Type: `method`

Depth of the LFO for the bandpass filter, in HZ

## bpenv

- ID: `method.bpenv`
- Type: `method`

Sets the bandpass filter envelope modulation depth.

## bpf

- ID: `method.bpf`
- Type: `method`

Sets the center frequency of the b and- p ass f ilter. When using mininotation, you can also optionally supply the 'bpq' parameter separated by ':'.

## bpq

- ID: `method.bpq`
- Type: `method`

Sets the b and- p ass q -factor (resonance).

## bprate

- ID: `method.bprate`
- Type: `method`

Rate of the LFO for the bandpass filter

## bprelease

- ID: `method.bprelease`
- Type: `method`

Sets the release time for the bandpass filter envelope.

## bpshape

- ID: `method.bpshape`
- Type: `method`

Shape of the LFO for the bandpass filter

## bpskew

- ID: `method.bpskew`
- Type: `method`

Skew of the LFO for the bandpass filter

## bpsustain

- ID: `method.bpsustain`
- Type: `method`

Sets the sustain amplitude for the bandpass filter envelope.

## bpsync

- ID: `method.bpsync`
- Type: `method`

Cycle-synced rate of the LFO for the bandpass filter

## brak

- ID: `method.brak`
- Type: `method`

Returns a new pattern where every other cycle is played once, twice as fast, and offset in time by one quarter of a cycle. Creates a kind of breakbeat feel.

## brshift

- ID: `method.brshift`
- Type: `method`

Performs a bitwise right shift on each number by the given factor

## bus

- ID: `method.bus`
- Type: `method`

A bus is a send which can be used for mixing patterns. It combines with.. s("bus") to play that bus through another pattern (for, say, applying non-linear effects like distortion to multiple signals) otherPat.bmod(..) (to modulate another pattern with the bus)

## busgain

- ID: `method.busgain`
- Type: `method`

Postgain multiplier prior to sending the signal to the audio bus.

## bxor

- ID: `method.bxor`
- Type: `method`

Performs a bitwise xor on each number and the given factor

## byteBeatExpression

- ID: `method.bytebeatexpression`
- Type: `method`

Create byte beats with custom expressions

## byteBeatStartTime

- ID: `method.bytebeatstarttime`
- Type: `method`

Create byte beats with custom expressions

## ccn

- ID: `method.ccn`
- Type: `method`

MIDI control number: Sends a MIDI control change message.

## ccv

- ID: `method.ccv`
- Type: `method`

MIDI control value: Sends a MIDI control change message.

## ceil

- ID: `method.ceil`
- Type: `method`

Assumes a numerical pattern. Returns a new pattern with all values set to their mathematical ceiling. E.g. 3.2 replaced with 4 , and -4.2 replaced with -4 .

## channel

- ID: `method.channel`
- Type: `method`

Choose the channel the pattern is sent to

## channels

- ID: `method.channels`
- Type: `method`

Allows you to set the output channels on the interface

## choose

- ID: `method.choose`
- Type: `method`

Strudel pattern method `choose` from the pattern package with documented parameters.

## choose2

- ID: `method.choose2`
- Type: `method`

As with choose, but the pattern that this method is called on should be in the range -1 .. 1

## chop

- ID: `method.chop`
- Type: `method`

Chop each sample into slices.

## chord

- ID: `method.chord`
- Type: `method`

The chord to voice

## chorus

- ID: `method.chorus`
- Type: `method`

mix control for the chorus effect

## chunk

- ID: `method.chunk`
- Type: `method`

Divides a pattern into a given number of parts, then cycles through those parts in turn, applying the given function to each part in turn (one part per cycle).

## chunkBack

- ID: `method.chunkback`
- Type: `method`

Like chunk , but cycles through the parts in reverse order. Known as chunk' in tidalcycles

## chunkBackInto

- ID: `method.chunkbackinto`
- Type: `method`

Like chunkInto , but moves backwards through the chunks.

## chunkInto

- ID: `method.chunkinto`
- Type: `method`

Like chunk , but the function is applied to a looped subcycle of the source pattern.

## clip

- ID: `method.clip`
- Type: `method`

Multiplies the duration with the given number. Also cuts samples off at the end if they exceed the duration.

## coarse

- ID: `method.coarse`
- Type: `method`

Fake-resampling for lowering the sample rate. Caution: This effect seems to only work in chromium based browsers

## color

- ID: `method.color`
- Type: `method`

Sets the color of the hap in visualizations like pianoroll or highlighting.

## compress

- ID: `method.compress`
- Type: `method`

Compress each cycle into the given timespan, leaving a gap

## compressor

- ID: `method.compressor`
- Type: `method`

Dynamics Compressor. The params are compressor("threshold:ratio:knee:attack:release") More info here

## computeMagnitudes

- ID: `method.computemagnitudes`
- Type: `method`

Compute squared magnitudes for peak finding

## contract

- ID: `method.contract`
- Type: `method`

Experimental Contracts the step size of the pattern by the given factor. See also expand .

## control

- ID: `method.control`
- Type: `method`

MIDI control: Sends a MIDI control change message.

## cpm

- ID: `method.cpm`
- Type: `method`

Strudel pattern method `cpm` from the pattern package.

## crush

- ID: `method.crush`
- Type: `method`

Bit crusher effect.

## cut

- ID: `method.cut`
- Type: `method`

In the style of classic drum-machines, cut will stop a playing sample as soon as another samples with in same cutgroup is to be played. An example would be an open hi-hat followed by a closed one, essentially muting the open.

## decay

- ID: `method.decay`
- Type: `method`

Amplitude envelope decay time: the time it takes after the attack time to reach the sustain level. Note that the decay is only audible if the sustain value is lower than 1.

## defragmentHaps

- ID: `method.defragmenthaps`
- Type: `method`

Strudel pattern method `defragmentHaps` from the pattern package.

## degrade

- ID: `method.degrade`
- Type: `method`

Randomly removes 50% of events from the pattern. Shorthand for .degradeBy(0.5)

## degradeBy

- ID: `method.degradeby`
- Type: `method`

Randomly removes events from the pattern by a given amount. 0 = 0% chance of removal 1 = 100% chance of removal

## degradeByWith

- ID: `method.degradebywith`
- Type: `method`

degradeByWith is like degradeBy , but with control over the signal used to degrade the pattern. It removes events from a pattern given a signal of numbers and a cutoff value for interpreting that pattern as true or false. degradeBy(x) is essentially degradeByWith(rand, x)

## delay

- ID: `method.delay`
- Type: `method`

Sets the level of the delay signal. When using mininotation, you can also optionally add the 'delaytime' and 'delayfeedback' parameter, separated by ':'.

## delayfeedback

- ID: `method.delayfeedback`
- Type: `method`

Sets the level of the signal that is fed back into the delay. Caution: Values >= 1 will result in a signal that gets louder and louder! Don't do it

## delaysync

- ID: `method.delaysync`
- Type: `method`

Sets the time of the delay effect in cycles.

## delaytime

- ID: `method.delaytime`
- Type: `method`

Sets the time of the delay effect in seconds.

## detune

- ID: `method.detune`
- Type: `method`

Set detune for stacked voices of supported oscillators.

## dictionary

- ID: `method.dictionary`
- Type: `method`

Which dictionary to use for the voicings. This falls back to the default dictionary if not provided

## discreteOnly

- ID: `method.discreteonly`
- Type: `method`

Strudel pattern method `discreteOnly` from the pattern package.

## distort

- ID: `method.distort`
- Type: `method`

Wave shaping distortion. CAUTION: it can get loud. Second option in optional array syntax (ex: ".9:.5") applies a postgain to the output. Third option sets the waveshaping type. Most useful values are usually between 0 and 10 (depending on source gain). If you are feeling adventurous, you can turn it up to 11 and beyond ;)

## distorttype

- ID: `method.distorttype`
- Type: `method`

Type of waveshaping distortion to apply.

## distortvol

- ID: `method.distortvol`
- Type: `method`

Postgain for waveshaping distortion.

## div

- ID: `method.div`
- Type: `method`

Divides each number by the given factor.

## djf

- ID: `method.djf`
- Type: `method`

DJ filter, below 0.5 is low pass filter, above is high pass filter.

## drive

- ID: `method.drive`
- Type: `method`

Filter overdrive for supported filter types

## drop

- ID: `method.drop`
- Type: `method`

Experimental Drops the given number of steps from a pattern. A positive number will drop steps from the start of a pattern, and a negative number from the end.

## dry

- ID: `method.dry`
- Type: `method`

Set dryness of reverb. See room and size for more information about reverb.

## duckattack

- ID: `method.duckattack`
- Type: `method`

The time required for the ducked signal(s) to return to their normal volume. Can vary across orbits with the ':' mininotation, e.g. duckonset("0:0.003") . Note: this requires first applying the effect to multiple orbits with e.g. duckorbit("2:3") .

## duckdepth

- ID: `method.duckdepth`
- Type: `method`

The amount of ducking applied to target orbit Can vary across orbits with the ':' mininotation, e.g. duckdepth("0.3:0.1") . Note: this requires first applying the effect to multiple orbits with e.g. duckorbit("2:3") .

## duckonset

- ID: `method.duckonset`
- Type: `method`

The time required for the ducked signal(s) to reach their lowest volume. Can be used to prevent clicking or for creative rhythmic effects. Can vary across orbits with the ':' mininotation, e.g. duckonset("0:0.003") . Note: this requires first applying the effect to multiple orbits with e.g. duckorbit("2:3") .

## duckorbit

- ID: `method.duckorbit`
- Type: `method`

Modulate the amplitude of an orbit to create a "sidechain" like effect. Can be applied to multiple orbits with the ':' mininotation, e.g. duckorbit("2:3")

## duration

- ID: `method.duration`
- Type: `method`

Sets the duration of the event in cycles. Similar to clip / legato, it also cuts samples off at the end if they exceed the duration.

## early

- ID: `method.early`
- Type: `method`

Nudge a pattern to start earlier.

## echo

- ID: `method.echo`
- Type: `method`

Superimpose and offset multiple times, gradually decreasing the velocity

## echoWith

- ID: `method.echowith`
- Type: `method`

Superimpose and offset multiple times, applying the given function each time.

## end

- ID: `method.end`
- Type: `method`

The same as .begin, but cuts off the end off each sample.

## env

- ID: `method.env`
- Type: `method`

Configures an envelope. Can be called in sequence like pat.env(...).env(...) to set up multiple envelopes There are two ways to declare which control will be modulated: Explicitly put control in the config (e.g. env({ c: "lpf" }) ) If the control parameter is absent, the control immediately before the env call will be used (e.g. s("saw").lpf(500).env({ a: 1 }) to modulate lpf ) Modulators can be referred to by id so that they can be updated later e.g. inside a sometimes . See example below.

## eq

- ID: `method.eq`
- Type: `method`

performs a == b

## eqt

- ID: `method.eqt`
- Type: `method`

performs a === b (strictly equal)

## euclid

- ID: `method.euclid`
- Type: `method`

Apply a Euclidean rhythm to a pattern.

## euclidish

- ID: `method.euclidish`
- Type: `method`

A 'euclid' variant with an additional parameter that morphs the resulting rhythm from 0 (no morphing) to 1 (completely 'even'). For example sound("bd").euclidish(3,8,0) would be the same as sound("bd").euclid(3,8) , and sound("bd").euclidish(3,8,1) would be the same as sound("bd bd bd") . sound("bd").euclidish(3,8,0.5) would have a groove somewhere between. Inspired by the work of Malcom Braff.

## euclidLegato

- ID: `method.euclidlegato`
- Type: `method`

Similar to euclid , but each pulse is held until the next pulse, so there will be no gaps. A negative number of steps changes it into euclid .

## euclidLegatoRot

- ID: `method.euclidlegatorot`
- Type: `method`

Similar to euclid , but each pulse is held until the next pulse, so there will be no gaps, and has an additional parameter for 'rotating' the resulting sequence. A negative number of steps changes it into euclidRot .

## euclidRot

- ID: `method.euclidrot`
- Type: `method`

Like euclid , but has an additional parameter for 'rotating' the resulting sequence.

## every

- ID: `method.every`
- Type: `method`

An alias for firstOf

## expand

- ID: `method.expand`
- Type: `method`

Experimental Expands the step size of the pattern by the given factor.

## extend

- ID: `method.extend`
- Type: `method`

Experimental extend is similar to fast in that it increases its density, but it also increases the step count accordingly. So stepcat("a b".extend(2), "c d") would be the same as "a b a b c d" , whereas stepcat("a b".fast(2), "c d") would be the same as "[a b] [a b] c d" .

## fadeTime

- ID: `method.fadetime`
- Type: `method`

Strudel pattern method `fadeTime` from the core package with documented parameters.

## fanchor

- ID: `method.fanchor`
- Type: `method`

controls the center of the filter envelope. 0 is unipolar positive, .5 is bipolar, 1 is unipolar negative

## fast

- ID: `method.fast`
- Type: `method`

Speed up a pattern.

## fastChunk

- ID: `method.fastchunk`
- Type: `method`

Like chunk , but the cycles of the source pattern aren't repeated for each set of chunks.

## fastGap

- ID: `method.fastgap`
- Type: `method`

speeds up a pattern like fast, but rather than it playing multiple times as fast would it instead leaves a gap in the remaining space of the cycle. For example, the following will play the sound pattern "bd sn" only once but compressed into the first half of the cycle, i.e. twice as fast.

## filter

- ID: `method.filter`
- Type: `method`

Filters haps using the given function

## filterHaps

- ID: `method.filterhaps`
- Type: `method`

Returns a new Pattern, which only returns {@link Hap}s that meet the given test.

## filterValues

- ID: `method.filtervalues`
- Type: `method`

As with {@link Pattern#filterHaps}, but the function is applied to values inside haps.

## filterWhen

- ID: `method.filterwhen`
- Type: `method`

Filters haps by their begin time

## findPeaks

- ID: `method.findpeaks`
- Type: `method`

Find peaks in spectrum magnitudes

## firstCycle

- ID: `method.firstcycle`
- Type: `method`

Strudel pattern method `firstCycle` from the pattern package with documented parameters.

## firstCycleValues

- ID: `method.firstcyclevalues`
- Type: `method`

Strudel pattern method `firstCycleValues` from the pattern package.

## firstOf

- ID: `method.firstof`
- Type: `method`

Applies the given function every n cycles, starting from the first cycle.

## floor

- ID: `method.floor`
- Type: `method`

Assumes a numerical pattern. Returns a new pattern with all values set to their mathematical floor. E.g. 3.7 replaced with to 3 , and -4.2 replaced with -5 .

## fm

- ID: `method.fm`
- Type: `method`

Sets the Frequency Modulation of the synth. Controls the modulation index, which defines the brightness of the sound. A number may be added afterwards to control the modulation index of any of the 8 individual FMs (e.g. fm3 ). Also, FMs may be routed into each other with matrix commands like fm13 , which would send fm1 back into fm3

## fmattack

- ID: `method.fmattack`
- Type: `method`

Attack time for the FM envelope: time it takes to reach maximum modulation A number may be added afterwards to control the attack of the envelope of any of the 8 individual FMs (e.g. fmatt5 )

## fmdecay

- ID: `method.fmdecay`
- Type: `method`

Decay time for the FM envelope: seconds until the sustain level is reached after the attack phase. A number may be added afterwards to control the decay of the envelope of any of the 8 individual FMs (e.g. fmdec6 )

## fmenv

- ID: `method.fmenv`
- Type: `method`

Ramp type of fm envelope. Exp might be a bit broken.. A number may be added afterwards to control the envelope of any of the 8 individual FMs (e.g. fmenv4 )

## fmh

- ID: `method.fmh`
- Type: `method`

Sets the Frequency Modulation Harmonicity Ratio. Controls the timbre of the sound. Whole numbers and simple ratios sound more natural, while decimal numbers and complex ratios sound metallic. A number may be added afterwards to control the harmonicity of any of the 8 individual FMs (e.g. fmh2 )

## fmrelease

- ID: `method.fmrelease`
- Type: `method`

Release time for the FM envelope: how much modulation is applied after the note is released A number may be added afterwards to control the release of the envelope of any of the 8 individual FMs (e.g. fmrel8 )

## fmsustain

- ID: `method.fmsustain`
- Type: `method`

Sustain level for the FM envelope: how much modulation is applied after the decay phase A number may be added afterwards to control the sustain of the envelope of any of the 8 individual FMs (e.g. fmsus7 )

## fmwave

- ID: `method.fmwave`
- Type: `method`

Waveform of the fm modulator A number may be added afterwards to control the waveform any of the 8 individual FMs (e.g. fmwave6 )

## freq

- ID: `method.freq`
- Type: `method`

Set frequency of sound.

## fscope

- ID: `method.fscope`
- Type: `method`

Renders an oscilloscope for the frequency domain of the audio signal.

## ftype

- ID: `method.ftype`
- Type: `method`

Sets the filter type. The ladder filter is more aggressive. More types might be added in the future.

## FX

- ID: `method.fx`
- Type: `method`

Establishes an FX chain. Can be called by chaining .FX(fx1).FX(fx2).. calls and/or in a single .FX(fx1, fx2, ..) call. The fx1, .. are patterns which establish the controls of the given effect. See examples.

## gain

- ID: `method.gain`
- Type: `method`

Controls the gain by an exponential amount.

## grow

- ID: `method.grow`
- Type: `method`

Experimental Progressively grows the pattern by 'n' steps until the full pattern is played, or if a second value is given (using mininotation list syntax with : ), that number of times. A positive number will progressively grow steps from the start of a pattern, and a negative number from the end.

## gt

- ID: `method.gt`
- Type: `method`

performs a > b

## gte

- ID: `method.gte`
- Type: `method`

performs a >= b

## handleOutputBuffersToRetrieve

- ID: `method.handleoutputbufferstoretrieve`
- Type: `method`

Add contents of output buffers just processed to output buffers

## hpattack

- ID: `method.hpattack`
- Type: `method`

Sets the attack duration for the highpass filter envelope.

## hpdc

- ID: `method.hpdc`
- Type: `method`

DC offset of the LFO for the highpass filter

## hpdecay

- ID: `method.hpdecay`
- Type: `method`

Sets the decay duration for the highpass filter envelope.

## hpdepth

- ID: `method.hpdepth`
- Type: `method`

Depth of the LFO for the highpass filter

## hpdepthfrequency

- ID: `method.hpdepthfrequency`
- Type: `method`

Depth of the LFO for the hipass filter, in hz

## hpenv

- ID: `method.hpenv`
- Type: `method`

Sets the highpass filter envelope modulation depth.

## hpf

- ID: `method.hpf`
- Type: `method`

Applies the cutoff frequency of the h igh- p ass f ilter. When using mininotation, you can also optionally add the 'hpq' parameter, separated by ':'.

## hpq

- ID: `method.hpq`
- Type: `method`

Controls the h igh- p ass q -value.

## hprate

- ID: `method.hprate`
- Type: `method`

Rate of the LFO for the highpass filter

## hprelease

- ID: `method.hprelease`
- Type: `method`

Sets the release time for the highpass filter envelope.

## hpshape

- ID: `method.hpshape`
- Type: `method`

Shape of the LFO for the highpass filter

## hpskew

- ID: `method.hpskew`
- Type: `method`

Skew of the LFO for the highpass filter

## hpsustain

- ID: `method.hpsustain`
- Type: `method`

Sets the sustain amplitude for the highpass filter envelope.

## hpsync

- ID: `method.hpsync`
- Type: `method`

Cycle-synced rate of the LFO for the highpass filter

## hush

- ID: `method.hush`
- Type: `method`

Silences a pattern.

## i

- ID: `method.i`
- Type: `method`

Selects the given degree. Currently used in xen and tune :

## inhabit

- ID: `method.inhabit`
- Type: `method`

Picks patterns (or plain values) either from a list (by index) or a lookup table (by name). Similar to pick , but cycles are squeezed into the target ('inhabited') pattern.

## inhabitmod

- ID: `method.inhabitmod`
- Type: `method`

The same as inhabit , but if you pick a number greater than the size of the list, it wraps around, rather than sticking at the maximum value. For example, if you pick the fifth pattern of a list of three, you'll get the second one.

## inside

- ID: `method.inside`
- Type: `method`

Carries out an operation 'inside' a cycle.

## into

- ID: `method.into`
- Type: `method`

Breaks a pattern into pieces according to the structure of a given pattern. True values in the given pattern cause the corresponding subcycle of the source pattern to be looped, and for an (optional) given function to be applied. False values result in the corresponding part of the source pattern to be played unchanged.

## invert

- ID: `method.invert`
- Type: `method`

Swaps 1s and 0s in a binary pattern.

## irbegin

- ID: `method.irbegin`
- Type: `method`

Sets the beginning of the IR response sample

## iresponse

- ID: `method.iresponse`
- Type: `method`

Sets the sample to use as an impulse response for the reverb.

## irspeed

- ID: `method.irspeed`
- Type: `method`

Sets speed of the sample for the impulse response.

## isobite

- ID: `method.isobite`
- Type: `method`

Similar to struct , but every hap in the structure pattern plays the next cycle of the main pattern. With a different number of cycles in the main pattern and haps in the structure pattern, this creates an isorhythm. Note: This function works on the assumption that the structure pattern repeats every cycle. If the structure pattern only repeats after multiple cycles, it may skip or repeat certain parts of the melody.

## iter

- ID: `method.iter`
- Type: `method`

Increment the starting subdivision each cycle.

## iterBack

- ID: `method.iterback`
- Type: `method`

Like iter , but plays the subdivisions in reverse order. Known as iter' in tidalcycles

## jux

- ID: `method.jux`
- Type: `method`

Apply a function only in the right channel.

## K

- ID: `method.k`
- Type: `method`

Produces a Kabelsalat modular sound engine. This can be used as either an effect (by including audioin() at the beginning of your kabel expression) or as a sound source (via any expression which doesn't start with audioin() ). Some helpers you have available to you: Strudel mini notation works fine in K(..) via "" or `` More complex Strudel expressions (like "0 1 2".fast(4) or irand(24)) can be written by wrapping them in S(..) inside your Kabel code We expose Strudel's note frequency under sFreq and Strudel's gate information under sGate You can use more complex multi-line expressions (like let x = a; let y = b; x.lpf(y); ) by wrapping them inside a function in K (see example).

## keep

- ID: `method.keep`
- Type: `method`

When called on a pattern a , with a input pattern b ( a.keep(b) ), combines a and b such that anything defined in a , and anything defined in b that is not defined in a will be in the resulting pattern The structure is maintained from a , because the default pattern alignment is in , see the section on Pattern Alignment in the technical manual in the docs This is the inverse of set See examples below

## keyDown

- ID: `method.keydown`
- Type: `method`

returns true when a key or array of keys is held Key name reference

## label

- ID: `method.label`
- Type: `method`

Sets the displayed text for an event on the pianoroll

## lastOf

- ID: `method.lastof`
- Type: `method`

Applies the given function every n cycles, starting from the last cycle.

## late

- ID: `method.late`
- Type: `method`

Nudge a pattern to start later.

## layer

- ID: `method.layer`
- Type: `method`

Layers the result of the given function(s). Like superimpose , but without the original pattern:

## lfo

- ID: `method.lfo`
- Type: `method`

Configures an LFO. Can be called in sequence like pat.lfo(...).lfo(...) to set up multiple LFOs. There are two ways to declare which control will be modulated: Explicitly put control in the config (e.g. lfo({ c: "lpf" }) ) If the control parameter is absent, the control immediately before the lfo call will be used (e.g. s("saw").lpf(500).lfo() to modulate lpf ) Modulators can be referred to by id so that they can be updated later e.g. inside a sometimes . See example below.

## linger

- ID: `method.linger`
- Type: `method`

Selects the given fraction of the pattern and repeats that part to fill the remainder of the cycle.

## log

- ID: `method.log`
- Type: `method`

Writes the content of the current event to the console (visible in the side menu).

## logValues

- ID: `method.logvalues`
- Type: `method`

A simplified version of log which writes all "values" (various configurable parameters) within the event to the console (visible in the side menu).

## loop

- ID: `method.loop`
- Type: `method`

Loops the sample. Note that the tempo of the loop is not synced with the cycle tempo. To change the loop region, use loopBegin / loopEnd.

## loopAt

- ID: `method.loopat`
- Type: `method`

Makes the sample fit the given number of cycles by changing the speed.

## loopAtCps

- ID: `method.loopatcps`
- Type: `method`

Makes the sample fit the given number of cycles and cps value, by changing the speed. deprecated: use loopAt or fit instead, together with setCps / setCpm.

## loopBegin

- ID: `method.loopbegin`
- Type: `method`

Begin to loop at a specific point in the sample (inbetween begin and end ). Note that the loop point must be inbetween begin and end , and before loopEnd ! Note: Samples starting with wt_ will automatically loop! (wt = wavetable)

## loopEnd

- ID: `method.loopend`
- Type: `method`

End the looping section at a specific point in the sample (inbetween begin and end ). Note that the loop point must be inbetween begin and end , and after loopBegin !

## lpattack

- ID: `method.lpattack`
- Type: `method`

Sets the attack duration for the lowpass filter envelope.

## lpdc

- ID: `method.lpdc`
- Type: `method`

DC offset of the LFO for the lowpass filter

## lpdecay

- ID: `method.lpdecay`
- Type: `method`

Sets the decay duration for the lowpass filter envelope.

## lpdepth

- ID: `method.lpdepth`
- Type: `method`

Depth of the LFO for the lowpass filter

## lpdepthfrequency

- ID: `method.lpdepthfrequency`
- Type: `method`

Depth of the LFO for the lowpass filter, in HZ

## lpenv

- ID: `method.lpenv`
- Type: `method`

Sets the lowpass filter envelope modulation depth.

## lpf

- ID: `method.lpf`
- Type: `method`

Applies the cutoff frequency of the l ow- p ass f ilter. When using mininotation, you can also optionally add the 'lpq' parameter, separated by ':'.

## lpq

- ID: `method.lpq`
- Type: `method`

Controls the l ow- p ass q -value.

## lprate

- ID: `method.lprate`
- Type: `method`

Rate of the LFO for the lowpass filter

## lprelease

- ID: `method.lprelease`
- Type: `method`

Sets the release time for the lowpass filter envelope.

## lpshape

- ID: `method.lpshape`
- Type: `method`

Shape of the LFO for the lowpass filter

## lpskew

- ID: `method.lpskew`
- Type: `method`

Skew of the LFO for the lowpass filter

## lpsustain

- ID: `method.lpsustain`
- Type: `method`

Sets the sustain amplitude for the lowpass filter envelope.

## lpsync

- ID: `method.lpsync`
- Type: `method`

Cycle-synced rate of the LFO for the lowpass filter

## lt

- ID: `method.lt`
- Type: `method`

performs a < b

## lte

- ID: `method.lte`
- Type: `method`

performs a <= b

## mask

- ID: `method.mask`
- Type: `method`

Returns silence when mask is 0 or "~"

## midibend

- ID: `method.midibend`
- Type: `method`

MIDI pitch bend: Sends a MIDI pitch bend message.

## midichan

- ID: `method.midichan`
- Type: `method`

MIDI channel: Sets the MIDI channel for the event.

## midicmd

- ID: `method.midicmd`
- Type: `method`

MIDI command: Sends a MIDI command message.

## midiport

- ID: `method.midiport`
- Type: `method`

MIDI port: Sets the MIDI port for the event.

## miditouch

- ID: `method.miditouch`
- Type: `method`

MIDI key after touch: Sends a MIDI key after touch message.

## mod

- ID: `method.mod`
- Type: `method`

Divides each number by the given factor and returns the remainder

## mode

- ID: `method.mode`
- Type: `method`

How the voicing is aligned to the anchor below : top note <= anchor duck : top note <= anchor, anchor excluded above : bottom note >= anchor root : bottom note is the lowest root of the chord >= anchor oldabove : old (buggy) behavior of above, kept for legacy reason oldroot : old (buggy) behavior of root, kept for legacy reason

## mul

- ID: `method.mul`
- Type: `method`

Multiplies each number by the given factor.

## n

- ID: `method.n`
- Type: `method`

Selects the given index: for samples, it picks the sample by index, with wrap around for scales, it picks the scale degree for voicings, it picks the voice index

## ne

- ID: `method.ne`
- Type: `method`

performs a != b

## NeoCyclist

- ID: `method.neocyclist`
- Type: `method`

Strudel pattern method `NeoCyclist` from the core package with documented parameters.

## net

- ID: `method.net`
- Type: `method`

performs a !== b (strictly not equal)

## never

- ID: `method.never`
- Type: `method`

Shorthand for .sometimesBy(0, fn) (never calls fn)

## noise

- ID: `method.noise`
- Type: `method`

Adds pink noise to the mix

## note

- ID: `method.note`
- Type: `method`

Plays the given note name or midi number. A note name consists of a letter (a-g or A-G) optional accidentals (b or #) optional (possibly negative) octave number (0-9). Defaults to 3 Examples of valid note names: c , bb , Bb , f# , c3 , A4 , Eb2 , c#5 You can also use midi numbers instead of note names, where 69 is mapped to A4 440Hz in 12EDO.

## now

- ID: `method.now`
- Type: `method`

Strudel pattern method `now` from the core package.

## nrpnn

- ID: `method.nrpnn`
- Type: `method`

MIDI NRPN non-registered parameter number: Sends a MIDI NRPN non-registered parameter number message.

## nrpv

- ID: `method.nrpv`
- Type: `method`

MIDI NRPN non-registered parameter value: Sends a MIDI NRPN non-registered parameter value message.

## octave

- ID: `method.octave`
- Type: `method`

Strudel pattern method `octave` from the core package with documented parameters.

## octaves

- ID: `method.octaves`
- Type: `method`

How many octaves are voicing steps spread apart, defaults to 1

## off

- ID: `method.off`
- Type: `method`

Superimposes the function result on top of the original pattern, delayed by the given time.

## offset

- ID: `method.offset`
- Type: `method`

Sets how the voicing is offset from the anchored position

## often

- ID: `method.often`
- Type: `method`

Shorthand for .sometimesBy(0.75, fn)

## onSchedule

- ID: `method.onschedule`
- Type: `method`

Attaches a function that is called for each hap onset.

## onsetsOnly

- ID: `method.onsetsonly`
- Type: `method`

Strudel pattern method `onsetsOnly` from the pattern package.

## onTriggerTime

- ID: `method.ontriggertime`
- Type: `method`

make something happen on event time uses browser timeout which is innacurate for audio tasks

## or

- ID: `method.or`
- Type: `method`

performs a || b

## orbit

- ID: `method.orbit`
- Type: `method`

An orbit is a global parameter context for patterns. Patterns with the same orbit will share the same global effects.

## oschost

- ID: `method.oschost`
- Type: `method`

The host to send open sound control messages to. Requires running the OSC bridge.

## oscport

- ID: `method.oscport`
- Type: `method`

The port to send open sound control messages to. Requires running the OSC bridge.

## outside

- ID: `method.outside`
- Type: `method`

Carries out an operation 'outside' a cycle.

## pace

- ID: `method.pace`
- Type: `method`

Experimental Speeds a pattern up or down, to fit to the given number of steps per cycle.

## palindrome

- ID: `method.palindrome`
- Type: `method`

Alternate a pattern between forward and reversed forms.

## pan

- ID: `method.pan`
- Type: `method`

Sets position in stereo.

## panchor

- ID: `method.panchor`
- Type: `method`

Sets the range anchor of the envelope: anchor 0: range = [note, note + penv] anchor 1: range = [note - penv, note] If you don't set an anchor, the value will default to the psustain value.

## panspan

- ID: `method.panspan`
- Type: `method`

Strudel pattern method `panspan` from the core package with documented parameters.

## pansplay

- ID: `method.pansplay`
- Type: `method`

Strudel pattern method `pansplay` from the core package with documented parameters.

## partials

- ID: `method.partials`
- Type: `method`

Scale the magnitude of the harmonics of one of the core synths ('sine', 'tri', 'saw', ..) Can also be used to create a new synth via s('user').partials(...)

## pattack

- ID: `method.pattack`
- Type: `method`

Attack time of pitch envelope.

## Pattern

- ID: `method.pattern`
- Type: `method`

Strudel pattern method `Pattern` from the pattern package with documented parameters.

## pcurve

- ID: `method.pcurve`
- Type: `method`

Curve of envelope. Defaults to linear. exponential is good for kicks

## pdecay

- ID: `method.pdecay`
- Type: `method`

Decay time of pitch envelope.

## penv

- ID: `method.penv`
- Type: `method`

Amount of pitch envelope. Negative values will flip the envelope. If you don't set other pitch envelope controls, pattack:.2 will be the default.

## phaser

- ID: `method.phaser`
- Type: `method`

Phaser audio effect that approximates popular guitar pedals.

## phasercenter

- ID: `method.phasercenter`
- Type: `method`

The center frequency of the phaser in HZ. Defaults to 1000

## phaserdepth

- ID: `method.phaserdepth`
- Type: `method`

The amount the signal is affected by the phaser effect. Defaults to 0.75

## phasersweep

- ID: `method.phasersweep`
- Type: `method`

The frequency sweep range of the lfo for the phaser effect. Defaults to 2000

## phases

- ID: `method.phases`
- Type: `method`

Rotates the harmonics of one of the core synths ('sine', 'tri', 'saw', 'user', ..) by a list of phases

## pick

- ID: `method.pick`
- Type: `method`

Picks patterns (or plain values) either from a list (by index) or a lookup table (by name). Similar to inhabit , but maintains the structure of the original patterns. The lookup can also be a pattern of objects, such as a pattern of controls, in which case each of its events is used as the lookup table.

## pickF

- ID: `method.pickf`
- Type: `method`

pickF lets you use a pattern of numbers to pick which function to apply to another pattern.

## pickmod

- ID: `method.pickmod`
- Type: `method`

The same as pick , but if you pick a number greater than the size of the list, it wraps around, rather than sticking at the maximum value. For example, if you pick the fifth pattern of a list of three, you'll get the second one.

## pickmodF

- ID: `method.pickmodf`
- Type: `method`

The same as pickF , but if you pick a number greater than the size of the functions list, it wraps around, rather than sticking at the maximum value.

## pickmodReset

- ID: `method.pickmodreset`
- Type: `method`

The same as pickReset , but if you pick a number greater than the size of the list, it wraps around, rather than sticking at the maximum value.

## pickmodRestart

- ID: `method.pickmodrestart`
- Type: `method`

The same as pickRestart , but if you pick a number greater than the size of the list, it wraps around, rather than sticking at the maximum value.

## pickReset

- ID: `method.pickreset`
- Type: `method`

Similar to pick , but the choosen pattern is reset when its index is triggered.

## pickRestart

- ID: `method.pickrestart`
- Type: `method`

Similar to pick , but the choosen pattern is restarted when its index is triggered.

## ply

- ID: `method.ply`
- Type: `method`

Repeat each event the given number of times.

## plyForEach

- ID: `method.plyforeach`
- Type: `method`

The plyForEach function repeats each event the given number of times, applying the given function to each event. This version of ply uses the iteration index as an argument to the function, similar to echoWith.

## plyWith

- ID: `method.plywith`
- Type: `method`

The plyWith function repeats each event the given number of times, applying the given function to each event.\n

## postgain

- ID: `method.postgain`
- Type: `method`

Gain applied after all effects have been processed.

## pow

- ID: `method.pow`
- Type: `method`

Raises each number to the power of the given factor

## prelease

- ID: `method.prelease`
- Type: `method`

Release time of pitch envelope

## prepareInputBuffersToSend

- ID: `method.prepareinputbufferstosend`
- Type: `method`

Copy contents of input buffers to buffer actually sent to process

## progNum

- ID: `method.prognum`
- Type: `method`

MIDI program number: Sends a MIDI program change message.

## pw

- ID: `method.pw`
- Type: `method`

Controls the pulsewidth of the pulse oscillator

## pwrate

- ID: `method.pwrate`
- Type: `method`

Controls the lfo rate for the pulsewidth of the pulse oscillator

## pwsweep

- ID: `method.pwsweep`
- Type: `method`

Controls the lfo sweep for the pulsewidth of the pulse oscillator

## queryArc

- ID: `method.queryarc`
- Type: `method`

Strudel pattern method `queryArc` from the pattern package with documented parameters.

## range

- ID: `method.range`
- Type: `method`

Assumes a numerical pattern, containing unipolar values in the range 0 .. 1. Returns a new pattern with values scaled to the given min/max range. Most useful in combination with continuous patterns.

## range2

- ID: `method.range2`
- Type: `method`

Assumes a numerical pattern, containing bipolar values in the range -1 .. 1 Returns a new pattern with values scaled to the given min/max range.

## rangex

- ID: `method.rangex`
- Type: `method`

Assumes a numerical pattern, containing unipolar values in the range 0 .. 1 Returns a new pattern with values scaled to the given min/max range, following an exponential curve.

## rarely

- ID: `method.rarely`
- Type: `method`

Shorthand for .sometimesBy(0.25, fn)

## ratio

- ID: `method.ratio`
- Type: `method`

Allows dividing numbers via list notation using ":". Returns a new pattern with just numbers.

## readInputs

- ID: `method.readinputs`
- Type: `method`

Read next web audio block to input buffers

## reallocateChannelsIfNeeded

- ID: `method.reallocatechannelsifneeded`
- Type: `method`

Handles dynamic reallocation of input/output channels buffer (channel numbers may vary during lifecycle)

## release

- ID: `method.release`
- Type: `method`

Amplitude envelope release time: The time it takes after the offset to go from sustain level to zero.

## removeUndefineds

- ID: `method.removeundefineds`
- Type: `method`

Strudel pattern method `removeUndefineds` from the pattern package.

## repeatCycles

- ID: `method.repeatcycles`
- Type: `method`

Repeats each cycle the given number of times.

## reset

- ID: `method.reset`
- Type: `method`

Resets the pattern to the start of the cycle for each onset of the reset pattern.

## restart

- ID: `method.restart`
- Type: `method`

Restarts the pattern for each onset of the restart pattern. While reset will only reset the current cycle, restart will start from cycle 0.

## rev

- ID: `method.rev`
- Type: `method`

Reverse each cycle of a pattern.

## revv

- ID: `method.revv`
- Type: `method`

Reverse a whole pattern. See also rev for reversing each cycle.

## ribbon

- ID: `method.ribbon`
- Type: `method`

Loops the pattern inside an offset for cycles . If you think of the entire span of time in cycles as a ribbon, you can cut a single piece and loop it.

## room

- ID: `method.room`
- Type: `method`

Sets the level of reverb. When using mininotation, you can also optionally add the 'size' parameter, separated by ':'.

## roomdim

- ID: `method.roomdim`
- Type: `method`

Reverb lowpass frequency at -60dB (in hertz). When this property is changed, the reverb will be recaculated, so only change this sparsely..

## roomfade

- ID: `method.roomfade`
- Type: `method`

Reverb fade time (in seconds). When this property is changed, the reverb will be recaculated, so only change this sparsely..

## roomlp

- ID: `method.roomlp`
- Type: `method`

Reverb lowpass starting frequency (in hertz). When this property is changed, the reverb will be recaculated, so only change this sparsely..

## roomsize

- ID: `method.roomsize`
- Type: `method`

Sets the room size of the reverb, see room . When this property is changed, the reverb will be recaculated, so only change this sparsely..

## rootNotes

- ID: `method.rootnotes`
- Type: `method`

Maps the chords of the incoming pattern to root notes in the given octave.

## round

- ID: `method.round`
- Type: `method`

Assumes a numerical pattern. Returns a new pattern with all values rounded to the nearest integer.

## scale

- ID: `method.scale`
- Type: `method`

Turns numbers into notes in the scale (zero indexed) or quantizes notes to a scale. When describing notes via numbers, note that negative numbers can be used to wrap backwards in the scale as well as sharps or flats to produce notes outside of the scale. Also sets scale for other scale operations, like {@link Pattern#scaleTranspose}. A scale consists of a root note (e.g. c4 , c , f# , bb4 ) followed by semicolon (':') and then a scale type . The scale name must be written without spaces (because it would be interpreted as a multi-step pattern otherwise). If your scale name includes spaces, replace them with colons. The root note defaults to octave 3, if no octave number is given.

## scaleTranspose

- ID: `method.scaletranspose`
- Type: `method`

Transposes notes inside the scale by the number of steps. Expected to be called on a Pattern which already has a {@link Pattern#scale}

## scope

- ID: `method.scope`
- Type: `method`

Renders an oscilloscope for the time domain of the audio signal.

## scrub

- ID: `method.scrub`
- Type: `method`

Allows you to scrub an audio file like a tape loop by passing values that represents the position in the audio file in the optional array syntax ex: "0.5:2", the second value controls the speed of playback

## seed

- ID: `method.seed`
- Type: `method`

Change the seed for random signals. Normally, random signals depend on time, so two patterns at the same time will have the same random values. Specifying a new seed changes the signal output by rand . This also affects other functions that use randomness, like shuffle and sometimes .

## segment

- ID: `method.segment`
- Type: `method`

Sample a continuous pattern at a rate.

## set

- ID: `method.set`
- Type: `method`

When called on a pattern a , with a input pattern b ( a.set(b) ), combines a and b such that anything defined in b and anything defined in a that is not defined in b will be in the resulting pattern. The structure is maintained from a , because the default pattern alignment is in , see the section on Pattern Alignment in the technical manual in the docs This is the inverse of keep See examples below

## setContext

- ID: `method.setcontext`
- Type: `method`

Strudel pattern method `setContext` from the pattern package with documented parameters.

## shape

- ID: `method.shape`
- Type: `method`

(Deprecated) Wave shaping distortion. WARNING: can suddenly get unpredictably loud. Please use distort instead, which has a more predictable response curve second option in optional array syntax (ex: ".9:.5") applies a postgain to the output

## shiftInputBuffers

- ID: `method.shiftinputbuffers`
- Type: `method`

Shift left content of input buffers to receive new web audio block

## shiftOutputBuffers

- ID: `method.shiftoutputbuffers`
- Type: `method`

Shift left content of output buffers to receive new web audio block

## shiftPeaks

- ID: `method.shiftpeaks`
- Type: `method`

Shift peaks and regions of influence by pitchFactor into new specturm

## showFirstCycle

- ID: `method.showfirstcycle`
- Type: `method`

Strudel pattern method `showFirstCycle` from the pattern package.

## shrink

- ID: `method.shrink`
- Type: `method`

Experimental Progressively shrinks the pattern by 'n' steps until there's nothing left, or if a second value is given (using mininotation list syntax with : ), that number of times. A positive number will progressively drop steps from the start of a pattern, and a negative number from the end.

## slice

- ID: `method.slice`
- Type: `method`

Chops samples into the given number of slices, triggering those slices with a given pattern of slice numbers. Instead of a number, it also accepts a list of numbers from 0 to 1 to slice at specific points.

## slow

- ID: `method.slow`
- Type: `method`

Slow down a pattern.

## someCycles

- ID: `method.somecycles`
- Type: `method`

Shorthand for .someCyclesBy(0.5, fn)

## someCyclesBy

- ID: `method.somecyclesby`
- Type: `method`

Randomly applies the given function by the given probability on a cycle by cycle basis. Similar to sometimesBy

## sometimes

- ID: `method.sometimes`
- Type: `method`

Applies the given function with a 50% chance

## sometimesBy

- ID: `method.sometimesby`
- Type: `method`

Randomly applies the given function by the given probability. Similar to someCyclesBy

## sortHapsByPart

- ID: `method.sorthapsbypart`
- Type: `method`

Strudel pattern method `sortHapsByPart` from the pattern package.

## source

- ID: `method.source`
- Type: `method`

Define a custom webaudio node to use as a sound source.

## spectrum

- ID: `method.spectrum`
- Type: `method`

Renders a spectrum analyzer for the incoming audio signal.

## speed

- ID: `method.speed`
- Type: `method`

Changes the speed of sample playback, i.e. a cheap way of changing pitch.

## splitQueries

- ID: `method.splitqueries`
- Type: `method`

Strudel pattern method `splitQueries` from the pattern package.

## spread

- ID: `method.spread`
- Type: `method`

Set the stereo pan spread for supported oscillators

## stack

- ID: `method.stack`
- Type: `method`

The given items are played at the same time at the same length.

## stackCenter

- ID: `method.stackcenter`
- Type: `method`

The input patterns are aligned to the right, with silence padded to the shorter pattern(s) in the initial steps if there's a stepcount disparity. See also stackLeft and stackRight

## stackLeft

- ID: `method.stackleft`
- Type: `method`

The input patterns are aligned to the left, with silence padded to the shorter pattern(s) in the final steps if there's a stepcount disparity. See also stackRight and stackCenter/stackCentre

## stackRepeat

- ID: `method.stackrepeat`
- Type: `method`

Shorthand for pm(patterns).pace(m) where m is the max step count in the input patterns

## stackRight

- ID: `method.stackright`
- Type: `method`

The input patterns are aligned to the right, with silence padded to the shorter pattern(s) in the initial steps if there's a stepcount disparity. See also stackLeft and stackCenter/stackCentre

## stepearly

- ID: `method.stepearly`
- Type: `method`

Strudel pattern method `stepearly` from the pattern package.

## steplate

- ID: `method.steplate`
- Type: `method`

Strudel pattern method `steplate` from the pattern package.

## stretch

- ID: `method.stretch`
- Type: `method`

Changes the pitch of the sample without changing its speed. The frequencies are multiplied by (factor + 1) for positive numbers and by max(factor / 4 + 1, 0) for negative numbers. So tuning up by octaves can be done with 1, 3, 7, ... and tuning down by octaves with -2, -3, -3.5...

## striate

- ID: `method.striate`
- Type: `method`

Striate each sample into interleaved slices.

## stripContext

- ID: `method.stripcontext`
- Type: `method`

Strudel pattern method `stripContext` from the pattern package.

## struct

- ID: `method.struct`
- Type: `method`

Apply a rhythmic structure to a pattern.

## sub

- ID: `method.sub`
- Type: `method`

Like add, but the given numbers are subtracted.

## superimpose

- ID: `method.superimpose`
- Type: `method`

Superimposes the result of the given function(s) on top of the original pattern:

## sustain

- ID: `method.sustain`
- Type: `method`

Amplitude envelope sustain level: The level which is reached after attack / decay, being sustained until the offset.

## swing

- ID: `method.swing`
- Type: `method`

Shorthand for swingBy with 1/3:

## swingBy

- ID: `method.swingby`
- Type: `method`

The function swingBy x n breaks each cycle into n slices, and then delays events in the second half of each slice by the amount x , which is relative to the size of the (half) slice. So if x is 0 it does nothing, 0.5 delays for half the note duration, and 1 will wrap around to doing nothing again. The end result is a shuffle or swing-like rhythm

## sysex

- ID: `method.sysex`
- Type: `method`

MIDI sysex: Sends a MIDI sysex message.

## sysexdata

- ID: `method.sysexdata`
- Type: `method`

MIDI sysex data: Sends a MIDI sysex message.

## sysexid

- ID: `method.sysexid`
- Type: `method`

MIDI sysex ID: Sends a MIDI sysex identifier message.

## tag

- ID: `method.tag`
- Type: `method`

Tags each Hap with an identifier. Good for filtering. The function populates Hap.context.tags (Array).

## take

- ID: `method.take`
- Type: `method`

Experimental Takes the given number of steps from a pattern (dropping the rest). A positive number will take steps from the start of a pattern, and a negative number from the end.

## tour

- ID: `method.tour`
- Type: `method`

Experimental Inserts a pattern into a list of patterns. On the first repetition it will be inserted at the end of the list, then moved backwards through the list on successive repetitions. The patterns are added together stepwise, with all repetitions taking place over a single cycle. Using pace to set the number of steps per cycle is therefore usually recommended.

## transient

- ID: `method.transient`
- Type: `method`

Transient shaper. Gives independent control over the emphasis on transients and sustains

## transpose

- ID: `method.transpose`
- Type: `method`

Change the pitch of each value by the given amount. Expects numbers or note strings as values. The amount can be given as a number of semitones or as a string in interval short notation. If you don't care about enharmonic correctness, just use numbers. Otherwise, pass the interval of the form: ST where S is the degree number and T the type of interval with M = major m = minor P = perfect A = augmented d = diminished Examples intervals: 1P = unison 3M = major third 3m = minor third 4P = perfect fourth 4A = augmented fourth 5P = perfect fifth 5d = diminished fifth

## tremolo

- ID: `method.tremolo`
- Type: `method`

Modulate the amplitude of a sound with a continuous waveform

## tremolodepth

- ID: `method.tremolodepth`
- Type: `method`

Depth of amplitude modulation

## tremolophase

- ID: `method.tremolophase`
- Type: `method`

Alter the phase of the modulation waveform

## tremoloshape

- ID: `method.tremoloshape`
- Type: `method`

Shape of amplitude modulation

## tremoloskew

- ID: `method.tremoloskew`
- Type: `method`

Alter the shape of the modulation waveform

## tremolosync

- ID: `method.tremolosync`
- Type: `method`

Modulate the amplitude of a sound with a continuous waveform

## undegrade

- ID: `method.undegrade`
- Type: `method`

Inverse of degrade : Randomly removes 50% of events from the pattern. Shorthand for .undegradeBy(0.5) Events that would be removed by degrade are let through by undegrade and vice versa (see second example).

## undegradeBy

- ID: `method.undegradeby`
- Type: `method`

Inverse of degradeBy : Randomly removes events from the pattern by a given amount. 0 = 100% chance of removal 1 = 0% chance of removal Events that would be removed by degradeBy are let through by undegradeBy and vice versa (see second example).

## unison

- ID: `method.unison`
- Type: `method`

Set number of stacked voices for supported oscillators.

## velocity

- ID: `method.velocity`
- Type: `method`

Sets the velocity from 0 to 1. Is multiplied together with gain.

## vib

- ID: `method.vib`
- Type: `method`

Applies a vibrato to the frequency of the oscillator.

## vibmod

- ID: `method.vibmod`
- Type: `method`

Sets the vibrato depth in semitones. Only has an effect if vibrato | vib | v is is also set

## voicing

- ID: `method.voicing`
- Type: `method`

Turns chord symbols into voicings. You can use the following control params: chord : Note, followed by chord symbol, e.g. C Am G7 Bb^7 dict : voicing dictionary to use, falls back to default dictionary anchor : the note that is used to align the chord mode : how the voicing is aligned to the anchor below : top note <= anchor duck : top note <= anchor, anchor excluded above : bottom note >= anchor root : bottom note is the lowest root of the chord >= anchor oldabove : old (buggy) behavior of above, kept for legacy reason oldroot : old (buggy) behavior of root, kept for legacy reason offset : whole number that shifts the voicing up or down to the next voicing n : if set, the voicing is played like a scale. Overshooting numbers will be octaved All of the above controls are optional, except chord . If you pass a pattern of strings to voicing, they will be interpreted as chords.

## voicings

- ID: `method.voicings`
- Type: `method`

DEPRECATED: still works, but it is recommended you use .voicing instead (without s). Turns chord symbols into voicings, using the smoothest voice leading possible. Uses chord-voicings package .

## vowel

- ID: `method.vowel`
- Type: `method`

Formant filter to make things sound like vowels.

## warp

- ID: `method.warp`
- Type: `method`

Amount of warp (alteration of the waveform) to apply to the wavetable oscillator

## warpattack

- ID: `method.warpattack`
- Type: `method`

Attack time of the wavetable oscillator's warp envelope

## warpdc

- ID: `method.warpdc`
- Type: `method`

DC offset of the LFO for the wavetable oscillator's warp

## warpdecay

- ID: `method.warpdecay`
- Type: `method`

Decay time of the wavetable oscillator's warp envelope

## warpdepth

- ID: `method.warpdepth`
- Type: `method`

Depth of the LFO for the wavetable oscillator's warp

## warpenv

- ID: `method.warpenv`
- Type: `method`

Amount of envelope applied wavetable oscillator's position envelope

## warpmode

- ID: `method.warpmode`
- Type: `method`

Type of warp (alteration of the waveform) to apply to the wavetable oscillator. The current options are: none, asym, bendp, bendm, bendmp, sync, quant, fold, pwm, orbit, spin, chaos, primes, binary, brownian, reciprocal, wormhole, logistic, sigmoid, fractal, flip

## warprate

- ID: `method.warprate`
- Type: `method`

Rate of the LFO for the wavetable oscillator's warp

## warprelease

- ID: `method.warprelease`
- Type: `method`

Release time of the wavetable oscillator's warp envelope

## warpshape

- ID: `method.warpshape`
- Type: `method`

Shape of the LFO for the wavetable oscillator's warp

## warpskew

- ID: `method.warpskew`
- Type: `method`

Skew of the LFO for the wavetable oscillator's warp

## warpsustain

- ID: `method.warpsustain`
- Type: `method`

Sustain time of the wavetable oscillator's warp envelope

## warpsync

- ID: `method.warpsync`
- Type: `method`

cycle synced rate of the LFO for the wavetable warp position

## when

- ID: `method.when`
- Type: `method`

Applies the given function whenever the given pattern is in a true state.

## whenKey

- ID: `method.whenkey`
- Type: `method`

Do something on a keypress, or array of keypresses Key name reference

## withContext

- ID: `method.withcontext`
- Type: `method`

Strudel pattern method `withContext` from the pattern package with documented parameters.

## withHap

- ID: `method.withhap`
- Type: `method`

Strudel pattern method `withHap` from the pattern package with documented parameters.

## withHaps

- ID: `method.withhaps`
- Type: `method`

Strudel pattern method `withHaps` from the pattern package with documented parameters.

## withHapSpan

- ID: `method.withhapspan`
- Type: `method`

Strudel pattern method `withHapSpan` from the pattern package with documented parameters.

## withHapTime

- ID: `method.withhaptime`
- Type: `method`

Strudel pattern method `withHapTime` from the pattern package with documented parameters.

## within

- ID: `method.within`
- Type: `method`

Use within to apply a function to only a part of a pattern.

## withLoc

- ID: `method.withloc`
- Type: `method`

Strudel pattern method `withLoc` from the pattern package with documented parameters.

## withQuerySpan

- ID: `method.withqueryspan`
- Type: `method`

Strudel pattern method `withQuerySpan` from the pattern package with documented parameters.

## withQueryTime

- ID: `method.withquerytime`
- Type: `method`

Strudel pattern method `withQueryTime` from the pattern package with documented parameters.

## withValue

- ID: `method.withvalue`
- Type: `method`

Returns a new pattern, with the function applied to the value of each {@link Hap}. It has the alias fmap .

## wordfall

- ID: `method.wordfall`
- Type: `method`

Displays a vertical pianoroll with event labels. Supports all the same options as pianoroll.

## worklet

- ID: `method.worklet`
- Type: `method`

Strudel pattern method `worklet` from the pattern package with documented parameters.

## writeOutputs

- ID: `method.writeoutputs`
- Type: `method`

Write next web audio block from output buffers

## wt

- ID: `method.wt`
- Type: `method`

Position in the wavetable of the wavetable oscillator

## wtattack

- ID: `method.wtattack`
- Type: `method`

Attack time of the wavetable oscillator's position envelope

## wtdc

- ID: `method.wtdc`
- Type: `method`

DC offset of the LFO for the wavetable oscillator's position

## wtdecay

- ID: `method.wtdecay`
- Type: `method`

Decay time of the wavetable oscillator's position envelope

## wtdepth

- ID: `method.wtdepth`
- Type: `method`

Depth of the LFO for the wavetable oscillator's position

## wtenv

- ID: `method.wtenv`
- Type: `method`

Amount of envelope applied wavetable oscillator's position envelope

## wtphaserand

- ID: `method.wtphaserand`
- Type: `method`

Amount of randomness of the initial phase of the wavetable oscillator.

## wtrate

- ID: `method.wtrate`
- Type: `method`

Rate of the LFO for the wavetable oscillator's position

## wtrelease

- ID: `method.wtrelease`
- Type: `method`

Release time of the wavetable oscillator's position envelope

## wtshape

- ID: `method.wtshape`
- Type: `method`

Shape of the LFO for the wavetable oscillator's position

## wtskew

- ID: `method.wtskew`
- Type: `method`

Skew of the LFO for the wavetable oscillator's position

## wtsustain

- ID: `method.wtsustain`
- Type: `method`

Sustain time of the wavetable oscillator's position envelope

## wtsync

- ID: `method.wtsync`
- Type: `method`

cycle synced rate of the LFO for the wavetable oscillator's position

## zoom

- ID: `method.zoom`
- Type: `method`

Plays a portion of a pattern, specified by the beginning and end of a time span. The new resulting pattern is played over the time period of the original pattern:

## Alternate

- ID: `operator.mini.alternate`
- Type: `mini_notation_operator`

Plays one element per cycle.

## Alternation

- ID: `operator.mini.alternation`
- Type: `mini_notation_operator`

Plays one alternative per visit (one per cycle at the top level).

## Degrade

- ID: `operator.mini.degrade`
- Type: `mini_notation_operator`

Seeded random deletion: a? drops with 50% probability, a?0.8 with 80%, and extra ? halve the keep probability.

## Division

- ID: `operator.mini.division`
- Type: `mini_notation_operator`

Slows an event or group across multiple cycles.

## Elongation

- ID: `operator.mini.elongation`
- Type: `mini_notation_operator`

Gives an event additional temporal weight.

## Euclidean rhythm

- ID: `operator.mini.euclidean`
- Type: `mini_notation_operator`

Expands an event into a Euclidean rhythm.

## Feet

- ID: `operator.mini.feet`
- Type: `mini_notation_operator`

Feet shorthand: a . b c equals a [b c]; whitespace around . changes its meaning.

## Grouping

- ID: `operator.mini.grouping`
- Type: `mini_notation_operator`

Subdivides one event slot into nested events.

## Multiplication

- ID: `operator.mini.multiplication`
- Type: `mini_notation_operator`

Speeds up an event or group.

## Parallel

- ID: `operator.mini.parallel`
- Type: `mini_notation_operator`

Plays events simultaneously.

## Polymeter

- ID: `operator.mini.polymeter`
- Type: `mini_notation_operator`

Aligns multiple patterns at a shared step rate.

## Range

- ID: `operator.mini.range`
- Type: `mini_notation_operator`

Creates an inclusive numeric range.

## Replication

- ID: `operator.mini.replication`
- Type: `mini_notation_operator`

Repeats an event without speeding up its slot.

## Rest

- ID: `operator.mini.rest`
- Type: `mini_notation_operator`

Creates silence for an event slot.

## Sequence

- ID: `operator.mini.sequence`
- Type: `mini_notation_operator`

Separates events within one cycle.

## Step marker

- ID: `operator.mini.step-marker`
- Type: `mini_notation_operator`

Marks the first step of a sequence for _steps timing.

## Tail

- ID: `operator.mini.tail`
- Type: `mini_notation_operator`

Multiple values per event, e.g. sound:n:gain or control parameter lists.

## @strudel/codemirror

- ID: `package.codemirror`
- Type: `package`

CodeMirror 6 editor integration with keybindings.

## @strudel/core

- ID: `package.core`
- Type: `package`

Port of Tidal Cycles to JavaScript; core pattern engine with Hap/TimeSpan system.

## @strudel/csound

- ID: `package.csound`
- Type: `package`

Csound bindings.

## @strudel/draw

- ID: `package.draw`
- Type: `package`

Visualization and visual feedback helpers.

## @strudel/edo

- ID: `package.edo`
- Type: `package`

Equal division of the octave (EDO) scale support.

## @strudel/embed

- ID: `package.embed`
- Type: `package`

Embeddable Strudel REPL web component.

## @strudel/hydra

- ID: `package.hydra`
- Type: `package`

Hydra visual synth integration.

## @strudel/midi

- ID: `package.midi`
- Type: `package`

Web MIDI bindings.

## @strudel/mini

- ID: `package.mini`
- Type: `package`

Mini notation parser and pattern generator.

## @strudel/osc

- ID: `package.osc`
- Type: `package`

OSC output bindings.

## @strudel/pattern

- ID: `package.pattern`
- Type: `package`

Pattern representation library for Strudel.

## @strudel/repl

- ID: `package.repl`
- Type: `package`

Complete REPL component with editor, audio and prebaked sounds.

## @strudel/serial

- ID: `package.serial`
- Type: `package`

Web Serial bindings.

## @strudel/soundfonts

- ID: `package.soundfonts`
- Type: `package`

Soundfont support.

## superdough

- ID: `package.superdough`
- Type: `package`

Web Audio synth and sampler used by Strudel for live coding.

## @strudel/tonal

- ID: `package.tonal`
- Type: `package`

Tonal functions for scales and chords.

## @strudel/transpiler

- ID: `package.transpiler`
- Type: `package`

Transpiler for Strudel user code.

## @strudel/web

- ID: `package.web`
- Type: `package`

Opinionated browser bundle without UI.

## @strudel/webaudio

- ID: `package.webaudio`
- Type: `package`

Web Audio helpers and default audio output.

## @strudel/xen

- ID: `package.xen`
- Type: `package`

Xenharmonic and microtonal tuning functions.

## midi

- ID: `protocol.midi`
- Type: `protocol`

MIDI output protocol.

## Arpeggios

- ID: `recipe.recipes.recipes.arpeggios`
- Type: `recipe`

An arpeggio is when the notes of a chord are played in sequence.
We can either write the notes by hand:

…or use scales:

…or chord symbols:

…using off:

## Chopping Breaks

- ID: `recipe.recipes.recipes.chopping-breaks`
- Type: `recipe`

A sample can be looped and chopped like this:

This fits the break into 8 cycles + chops it in 16 pieces.
The chops are not audible yet, because we’re not doing any manipulation.
Let’s add randmized doubling + reversing:

If we want to specify the order of samples, we can replace chop with slice:

If we use splice instead of slice, the speed adjusts to the duration of the event:

Note that we don’t need fit, because splice will do that by itself.

## Filter Envelopes

- ID: `recipe.recipes.recipes.filter-envelopes`
- Type: `recipe`

Using lpenv, we can make the filter move:

The type of envelope depends on the methods you’re setting. Let’s set lpa:

Now the filter is attacking, rather than decaying as before (decay is the default). We can also do both

You can play around with lpa | lpd | lps | lpd to see what the filter envelope will do.

## Layering Sounds

- ID: `recipe.recipes.recipes.layering-sounds`
- Type: `recipe`

We can layer sounds by separating them with ”,”:

We can control the gain of individual sounds like this:

For more control over each voice, we can use layer:

Here, we give the sawtooth a vibrato and the square is moved an octave up.
With layer, you can use any pattern method available on each voice, so sky is the limit..

## Oscillator Detune

- ID: `recipe.recipes.recipes.oscillator-detune`
- Type: `recipe`

We can fatten a sound by adding a detuned version to itself:

Try out different values, or add another voice!

## Phasing

- ID: `recipe.recipes.recipes.phasing`
- Type: `recipe`

This is a phasing:

Phasing happens when the same sequence plays at slightly different tempos.

## Polymeter

- ID: `recipe.recipes.recipes.polymeter`
- Type: `recipe`

This is a polymeter:

A polymeter is when 2 different bar lengths play at the same tempo.

## Polyrhythms

- ID: `recipe.recipes.recipes.polyrhythms`
- Type: `recipe`

Here is a simple example of a polyrhythm:

A polyrhythm is when 2 different tempos happen at the same time.

## Running through samples

- ID: `recipe.recipes.recipes.running-through-samples`
- Type: `recipe`

Using run with n, we can rush through a sample bank:

This works great with sample banks that contain similar sounds, like in this case different recordings of a tabla.
Often times, you’ll hear the beginning of the phrase not where the pattern begins.
In this case, I hear the beginning at the third sample, which can be accounted for with early.

Let’s add some randomness:

## Sound Duration

- ID: `recipe.recipes.recipes.sound-duration`
- Type: `recipe`

There are a number of ways to change the sound duration. Using clip:

The value of clip is relative to the duration of each event.
We can also create overlaps using release:

This will smoothly fade out each sound for the given number of seconds.
We could also make the notes shorter by using a decay envelope:

When using samples, we also have .end to cut relative to the sample length:

Compare that to clip:

or decay:

## Tape Warble

- ID: `recipe.recipes.recipes.tape-warble`
- Type: `recipe`

We can emulate a pitch warbling effect like this:

## Wavetable Synthesis

- ID: `recipe.recipes.recipes.wavetable-synthesis`
- Type: `recipe`

You can loop a sample with loop / loopEnd:

This allows us to play the first 5% of the bass drum as a synth!
To simplify loading wavetables, any sample that starts with wt_ will be looped automatically:

Running through different wavetables can also give interesting variations:

…adding a filter envelope + reverb:

## kick

- ID: `sample.kick`
- Type: `sample`

Kick drum sample.

## major

- ID: `scale.major`
- Type: `scale`

Major scale.

## sawtooth

- ID: `synth.sawtooth`
- Type: `synthesizer`

Sawtooth oscillator.

## Accumulation Modifiers

- ID: `tutorial.learn.accumulation`
- Type: `tutorial`

superimpose

Superimposes the result of the given function(s) on top of the original pattern:

Syntax

Arguments

Returns

Examples

layer

Layers the result of the given function(s). Like superimpose, but without the original pattern:

Syntax

Arguments

Returns

Examples

off

Superimposes the function result on top of the original pattern, delayed by the given time.

Syntax

Arguments

Returns

Examples

echo

Superimpose and offset multiple times, gradually decreasing the velocity

Syntax

Arguments

Returns

Examples

echoWith

Superimpose and offset multiple times, applying the given fun…

## Strings

- ID: `tutorial.learn.code`
- Type: `tutorial`

Let’s take a step back and understand how the syntax in Strudel works.

Take a look at this simple example:

We have a word note which is followed by some brackets () with some words/letters/numbers inside, surrounded by quotes "c a f e"

Then we have a dot . followed by another similar piece of code s("piano").

We can also see these texts are highlighted using colours: word note is purple, the brackets () are grey, and the content inside the "" are green. (The colors could be different if you’ve changed the default theme)

What happens if we try to ‘break’ this pattern in different ways?

Ok…

## Conditional Modifiers

- ID: `tutorial.learn.conditional-modifiers`
- Type: `tutorial`

lastOf

Applies the given function every n cycles, starting from the last cycle.

Syntax

Arguments

Returns

Examples

firstOf

Applies the given function every n cycles, starting from the first cycle.

Syntax

Arguments

Returns

Examples

when

Applies the given function whenever the given pattern is in a true state.

Syntax

Arguments

Returns

Examples

chunk

Divides a pattern into a given number of parts, then cycles through those parts in turn, applying the given function to each part in turn (one part per cycle).

Syntax

Arguments

Returns

Examples

chunkBack

Like chunk, but cycles…

## Global Effects

- ID: `tutorial.learn.effects`
- Type: `tutorial`

Whether you’re using a synth or a sample, you can apply any of the following built-in audio effects.
As you might suspect, the effects can be chained together, and they accept a pattern string as their argument.

The signal chain in Strudel is as follows:

This has a start time and a duration, which is usually
controlled by the note length and ADSR parameters

If we exceed the max polyphony, old sounds begin to die off

Muted sounds (one whose s value is -, ~, or _) are skipped

An sound-generating event is triggered by a pattern

This is where detune-based effects (like detune, penv, etc. occ…

## Creating Patterns

- ID: `tutorial.learn.factories`
- Type: `tutorial`

The following functions will return a pattern.
These are the equivalents used by the Mini Notation:

cat

seq

Like cat, but the items are crammed into one cycle.

Syntax

Examples

stack

The given items are played at the same time at the same length.

Syntax

Arguments

Returns

Examples

stepcat

'Concatenates' patterns like fastcat, but proportional to a number of steps per cycle.
The steps can either be inferred from the pattern, or provided as a [length, pattern] pair.
Has the alias timecat.

Syntax

Arguments

Returns

Examples

arrange

Allows to arrange multiple patterns together over…

## Frequently Asked Questions

- ID: `tutorial.learn.faq`
- Type: `tutorial`

This page contains frequently asked questions, with answers. Usually, the topic is explained in more detail in a section which is linked in the answer.

Is Strudel/Tidal free?

Yes - there is no charge, this is a collective open source project, and the music you make with it is your own. However if you can, please make a one-off or regular donation to our opencollective fund, that supports the software and cultural development of Strudel and other Uzu languages.

While there is no charge there are some caveats, e.g.:

the source code must stay free, i.e. you cannot distribute strudel or tidal…

## MQTT

- ID: `tutorial.learn.input-output`
- Type: `tutorial`

Normally, Strudel is used to pattern sound, using its own ‘web audio’-based synthesiser called SuperDough.

It is also possible to pattern other things with Strudel, such as software and hardware synthesisers with MIDI, other software using Open Sound Control/OSC (including the SuperDirt synthesiser commonly used with Strudel’s sibling TidalCycles), or the MQTT ‘internet of things’ protocol.

Strudel supports MIDI without any additional software (thanks to webmidi), just by adding methods to your pattern:

midin(inputName?)

MIDI input: Opens a MIDI input port to receive MIDI control change me…

## Low frequency oscillators (LFO)

- ID: `tutorial.learn.lfo`
- Type: `tutorial`

A low frequency oscillator (or short LFO) is a common way on synthesizers to continuously modulate various signals.

This documentation is an interactive version of glossing’s tutorial https://www.youtube.com/watch?v=11frBA9L638

Signals vs LFOs

In Strudel, there are two ways to modulate:

signals for pattern-level modulation

lfo (this page) for audio-level modulation

Applying an LFO

Here, the LFO will change the frequency of the saw. Put a comment like this //.lfo() to see and hear how it changes, and remove the comment again.

By default, the LFO will modulate the control parameter which…

## Mini-notation

- ID: `tutorial.learn.mini-notation`
- Type: `tutorial`

Just like Tidal Cycles, Strudel uses a so called “mini-notation”, which is a custom language that is designed for writing rhythmic patterns using small amounts of text.

This page is a reference explaining the entirety of the mini-notation syntax.
If you are just getting started with Strudel, you can learn the basics of the mini-notation in a more practical manner in the workshop.
This page is meant to serve as a detailed reference for deeply understanding mini-notation and its edge cases.

The examples here mostly use patterns with sound or note for simplicity,
but remember that the power of…

## Random Modifiers

- ID: `tutorial.learn.random-modifiers`
- Type: `tutorial`

These methods add random behavior to your Patterns.

choose

Chooses randomly from the given list of elements.

Syntax

Arguments

Returns

Examples

wchoose

Chooses randomly from the given list of elements by giving a probability to each element

Syntax

Arguments

Returns

Examples

chooseCycles

Picks one of the elements at random each cycle.

Syntax

Arguments

Returns

Examples

wchooseCycles

Picks one of the elements at random each cycle by giving a probability to each element

Syntax

Arguments

Returns

Examples

degradeBy

Randomly removes events from the pattern by a given amount.…

## Sampler Effects

- ID: `tutorial.learn.samples`
- Type: `tutorial`

Samples are the most common way to make sound with tidal and strudel.
A sample is a (commonly short) piece of audio that is used as a basis for sound generation, undergoing various transformations.
Music that is based on samples can be thought of as a collage of sound. Read more about Sampling

Strudel allows loading samples in the form of audio files of various formats (wav, mp3, ogg) from any publicly available URL.

By default, strudel comes with a built-in “sample map”, providing a solid base to play with.

Here, we are using the s function to play back different default samples (bd, sd, h…

## Continuous Signals

- ID: `tutorial.learn.signals`
- Type: `tutorial`

Signals are patterns with continuous values, meaning they have theoretically infinite steps.
They can provide streams of numbers that can be sampled at discrete points in time.

saw

A sawtooth signal between 0 and 1.

Syntax

Returns

Examples

sine

A sine signal between 0 and 1.

Syntax

Returns

Examples

cosine

A cosine signal between 0 and 1.

Syntax

Returns

Examples

tri

A triangle signal between 0 and 1.

Syntax

Returns

Examples

square

A square signal between 0 and 1.

Syntax

Returns

Examples

rand

A continuous pattern of random numbers, between 0 and 1.

Syntax

Examples

R…

## Synths

- ID: `tutorial.learn.synths`
- Type: `tutorial`

In addition to the sampling engine, strudel comes with a synthesizer to create sounds on the fly.

Basic Waveforms

The basic waveforms are sine, sawtooth, square and triangle, which can be selected via sound (or s):

If you don’t set a sound but a note the default value for sound is triangle!

Noise

You can also use noise as a source by setting the waveform to: white, pink or brown. These are different
flavours of noise, here written from hard to soft.

Here’s a more musical example of how to use noise for hihats:

Some amount of pink noise can also be added to any oscillator by using the no…

## Time Modifiers

- ID: `tutorial.learn.time-modifiers`
- Type: `tutorial`

The following functions modify a pattern temporal structure in some way.
Some of these have equivalent operators in the Mini Notation:

slow

Slow down a pattern over the given number of cycles. Like the "/" operator in mini notation.

Syntax

Arguments

Returns

Examples

fast

Speed up a pattern by the given factor. Used by "*" in mini notation.

Syntax

Arguments

Returns

Examples

early

Nudge a pattern to start earlier in time. Equivalent of Tidal's <~ operator

Syntax

Arguments

Returns

Examples

late

Nudge a pattern to start later in time. Equivalent of Tidal's ~> operator

Syntax…

## Tonal Functions

- ID: `tutorial.learn.tonal`
- Type: `tutorial`

These functions use tonaljs to provide helpers for musical operations.

voicing()

Turns chord symbols into voicings. You can use the following control params:

chord: Note, followed by chord symbol, e.g. C Am G7 Bb^7

dict: voicing dictionary to use, falls back to default dictionary

anchor: the note that is used to align the chord

below: top note <= anchor

duck: top note <= anchor, anchor excluded

above: bottom note >= anchor

root: bottom note is the lowest root of the chord >= anchor

oldabove : old (buggy) behavior of above, kept for legacy reason

oldroot : old (buggy) behavior of roo…

## Recipes

- ID: `tutorial.recipes.recipes`
- Type: `tutorial`

This page shows possible ways to achieve common (or not so common) musical goals.
There are often many ways to do a thing and there is no right or wrong.
The fun part is that each representation will give you different impulses when improvising.

Arpeggios

An arpeggio is when the notes of a chord are played in sequence.
We can either write the notes by hand:

…or use scales:

…or chord symbols:

…using off:

Chopping Breaks

A sample can be looped and chopped like this:

This fits the break into 8 cycles + chops it in 16 pieces.
The chops are not audible yet, because we’re not doing any manip…

## Pattern Alignment & Combination

- ID: `tutorial.technical-manual.alignment`
- Type: `tutorial`

One core aspect of Strudel, inherited from Tidal, is the flexible way that patterns can be combined, irrespective of their structure. Its declarative approach means a live coder does not have to think about the details of how this is done, only what is to be done.

As a simple example, consider two number patterns "0 [1 2] 3", and "10 20". The first has three contiguous steps of equal lengths, with the second step broken down into two substeps, giving four events in total. There are a very large number of ways in which the structure of these two patterns could be combined, but the default meth…

## Docs

- ID: `tutorial.technical-manual.docs`
- Type: `tutorial`

The docs page is built ontop of astro’s docs site.

Adding a new Docs Page

add a .mdx file in a path under website/src/pages/, e.g. website/src/pages/learn/code.mdx will be available under https://strudel.cc/learn/code/ (or locally under http://localhost:4321/learn/code/)

make sure to copy the top part of another existing docs page. Adjust the title accordingly

To add a link to the sidebar, add a new entry to SIDEBAR to config.ts

Using the Mini REPL

To add a Mini REPL, make sure to import:

add a mini repl with

client:idle is required to tell astro that the repl should be interactive, se…

## Strudel Packages

- ID: `tutorial.technical-manual.packages`
- Type: `tutorial`

The strudel repo is organized as a monorepo, containing multiple npm packages.
The purpose of the multiple packages is to

organize the codebase into more modular, encapsulated pieces

be able to opt out of certain functionalities

keep the dependencies of the core packages small

Overview

See the latest published packages on npm.
Here is an overview of all the packages:

Umbrella Packages

These packages give you a batteries-included point of getting started, and most likely the thing you’d want to use in your project:

repl: The Strudel REPL as a web component.

web: Strudel library for the…

## Patterns

- ID: `tutorial.technical-manual.patterns`
- Type: `tutorial`

Patterns are the essence of Uzu languages such as Strudel and Tidal. Its patterns are abstract entities that represent flows of time as functions, adapting a technique called pure functional reactive programming. Taking a time span as its input, a Pattern can output a set of events that happen within that time span. It depends on the structure of the Pattern how the events are located in time.
From now on, this process of generating events from a time span will be called querying.
Example:

In this example, we create a pattern using the sequence function and query it for the time span from 0 t…

## REPL

- ID: `tutorial.technical-manual.repl`
- Type: `tutorial`

While Strudel can be used as a library in any JavaScript codebase, its main, reference user interface is the Strudel REPL1, which is a browser-based live coding environment. This live code editor is dedicated to manipulating Strudel patterns while they play. The REPL features built-in visual feedback, highlighting which elements in the patterned (mini-notation) sequences are influencing the event that is currently being played. This feedback is designed to support both learning and live use of Strudel.

Besides a UI for playback control and meta information, the main part of the REPL interface…

## Sounds

- ID: `tutorial.technical-manual.sounds`
- Type: `tutorial`

Let’s take a closer look about how sounds are implemented in the webaudio output.

Registering a sound

All sounds are registered in the sound map, using the the registerSound function:

When registerSound is called, it registers { onTrigger, data } under the given name in a nanostore map.

Example

This might be a bit abstract, so here is a minimal example:

You can actually use this code in the REPL and it’ll work.
After evaluating the code, you should see mysaw in listed in the sounds tab.

Playing sounds

Now here is what happens when a sound is played:
When the webaudio output plays a Hap…

## First Effects

- ID: `tutorial.workshop.first-effects`
- Type: `tutorial`

We have sounds, we have notes, now let’s look at effects!

Some basic effects

low-pass filter

lpf = low pass filter

Change lpf to 200. Notice how it gets muffled. Think of it as standing in front of the club with the door closed 🚪.

Now let’s open the door… change it to 5000. Notice how it gets brighter ✨🪩

pattern the filter

Try adding more values

Notice how the pattern in lpf does not change the overall rhythm

We will learn how to automate with waves later…

vowel

gain

Rhythm is all about dynamics!

Remove .gain(...) and notice how flat it sounds.

Bring it back by undoing (ctrl+z)…

## First Notes

- ID: `tutorial.workshop.first-notes`
- Type: `tutorial`

Let’s look at how we can play notes

numbers and notes

play notes with numbers

Try out different numbers!

Try decimal numbers, like 55.5

play notes with letters

Try out different letters (a - g).

Can you find melodies that are actual words? Hint: ☕ 😉 ⚪

add flats or sharps to play the black keys

play notes with letters in different octaves

Try out different octaves (1-8)

If you are not comfortable with the note letter system, it should be easier to use numbers instead.
Most of the examples below will use numbers for that reason.
We will also look at ways to make it easier to play the…

## First Sounds

- ID: `tutorial.workshop.first-sounds`
- Type: `tutorial`

This is the first chapter of the Strudel Workshop, nice to have you on board!

Code Fields

The workshop is full of interactive code fields. Let’s learn how to use those. Here is one:

⬆️ click into the text field above ⬆️

press ctrl+enter to play

change casio to metal

press ctrl+enter to update

press ctrl+. to stop

Congratulations, you are now live coding!

Sounds

We have just played a sound with sound like this:

casio is one of many standard sounds.

Try out a few other sounds:

You might hear a little pause while the sound is loading

Change Sample Number with :

One Sound can contai…

## Welcome

- ID: `tutorial.workshop.getting-started`
- Type: `tutorial`

Welcome to the Strudel documentation pages!
You’ve come to the right place if you want to learn how to make music with code.

These pages will introduce you to Strudel, a web-based live coding environment that implements the Tidal Cycles algorithmic pattern language.

What is Strudel?

With Strudel, you can expressively write dynamic music pieces.

Strudel is a version of Tidal Cycles written in JavaScript, initiated by Alex McLean and Felix Roos in 2022, quickly growing into a collective free/open source project with major contributors and maintainers including Jade Rowland and Aria.
Tidal Cy…
