# Cycle

A cycle is the repeating time window into which pattern events are distributed.

# Mini-Notation

Mini-notation is a compact string syntax for constructing patterns.

# Pattern

A pattern describes events over time and is the core value manipulated by Strudel.

# Pattern Transformation

A pattern transformation changes the timing, structure or values of a pattern.

# Polyrhythm

A polyrhythm layers patterns with different lengths at the same time.

# Sample

A sample is a recorded sound triggered by a pattern event.

# Signal

A signal is a continuous pattern of values over time.

# Time Modifier

A time modifier changes when or how often pattern events occur.

# delay

Delay effect.

# Cat Pattern

Concatenate patterns one per cycle.

# Fast Pattern

Speed up a pattern.

# Jux Stereo

Apply an effect in the right channel.

# Method Euclid

Create a Euclidean rhythm.

# Method Fast

Speed up a pattern using a method.

# Mini Grouping

Subdivide an event slot.

# Mini Multiplication

Repeat a sequence within one cycle.

# Mini Parallel

Play a chord.

# Mini Rest

Insert a rest.

# Mini Sequence

Sequence events in mini notation.

# N Scale

Select scale degrees.

# Note Chord

Play a sequence of notes.

# Rev Pattern

Reverse each cycle.

# Run Scale

Generate an ascending scale pattern.

# Segment Signal

Sample a continuous signal.

# Seq Pattern

Sequence patterns within one cycle.

# Slow Pattern

Slow down a pattern.

# Sound Basic

Play a bass drum sample.

# Stack Chord

Layer patterns simultaneously.

# Struct Rhythm

Apply a rhythmic structure.

# aliasBank

Register an alias for a bank of sounds.

# all

Applies a function to all the running patterns. Note that the patterns are grouped together into a single stack before the function is applied. This is probably what you want, but see each for a version that applies the function to each pattern separately. Note: Patterns must be labeled (e.g. with $: ) to be picked up by all . An unlabeled pattern such as note("c4") is not registered and will produce no audio when all is present. Use $: note("c4") instead. $: sound("bd - cp sd") $: sound("hh*8") all(fast("<2 3 ")) $: sound("bd - cp sd") $: sound("hh*8") all(x = x.pianoroll())

# applyGradualLowpass

Strudel function `applyGradualLowpass` from the superdough package with documented parameters.

# arrange

Allows to arrange multiple patterns together over multiple cycles. Takes a variable number of arrays with two elements specifying the number of cycles and the pattern to use.

# asym

Asymmetrical diode distortion

# backgroundImage

Strudel function `backgroundImage` from the core package with documented parameters.

# base

Creates a pattern of numbers in base b from a number or pattern of numbers limited to d digits long from the right

# berlin

Generates a continuous pattern of [berlin noise](conceived by Jame Coyne and Jade Rowland as a joke but turned out to be surprisingly cool and useful, like perlin noise but with sawtooth waves), in the range 0..1.

# binary

Creates a binary pattern from a number.

# binaryL

Creates a binary list pattern from a number.

# binaryN

Creates a binary pattern from a number, padded to n bits long.

# binaryNL

Creates a binary list pattern from a number, padded to n bits long.

# bite

Splits a pattern into the given number of slices, and plays them according to a pattern of slice numbers. Similar to slice , but slices up patterns rather than sound samples.

# brand

A continuous pattern of 0 or 1 (binary random)

# brandBy

A continuous pattern of 0 or 1 (binary random), with a probability for the value being 1

# calculateContextLength

Calculate the context length in number of samples based on a list of checkpoints and the samplerate per second.

# cat

Concatenate patterns, one per cycle.

# chebyshev

Distortion via Chebyshev polynomials

# choose

Chooses randomly from the given list of elements.

# chooseCycles

Picks one of the elements at random each cycle.

# chooseIn

As with {choose}, but the structure comes from the chosen values, rather than the pattern you're using to choose with.

# chooseInWith

As with {chooseWith}, but the structure comes from the chosen values, rather than the pattern you're using to choose with.

# chooseWith

Choose from the list of values (or patterns of values) using the given pattern of numbers, which should be in the range of 0..1

# Chyx

BYTE BEATS

# cleanupUi

Strudel function `cleanupUi` from the core package.

# close

The same as open , but goes from 1 to 0 over one cycle, and then stays on 0 forever.

# code2hash

converts unicode text into a URL hash

# cosine

A cosine signal between 0 and 1.

# cosine2

A cosine signal between -1 and 1 (like cosine , but bipolar).

# createClock

Creates a Web Audio Clock

# createParam

Strudel function `createParam` from the core package with documented parameters.

# createParams

Strudel function `createParams` from the core package with documented parameters.

# cubic

Cubic polynomial distortion

# cyclesPer

A pattern measuring the duration of events, in cycles per event. cyclesPer doesn't have structure itself, but takes structure, and therefore event durations, from the pattern that it is combined with. For example cyclesPer.struct("1 1 [1 1] 1") would give the same as "0.25 0.25 [0.125 0.125] 0.25" . See also its reciprocal, per , also known as perCycle .

# cycleToSeconds

converts the cycle into seconds

# diode

Diode-emulating distortion

# drawLine

Intended for a debugging, drawLine renders the pattern as a string, where each character represents the same time span. Should only be used with single characters as values, otherwise the character slots will be messed up. Character legend: "|" cycle separator "-" hold previous value "." silence

# each

Applies a function to each of the running patterns separately. This is intended for future use with upcoming 'stepwise' features. See all for a version that applies the function to all the patterns stacked together into a single pattern. Note: Patterns must be labeled (e.g. with $: ) to be picked up by each . An unlabeled pattern such as note("c4") is not registered and will produce no audio when each is present. Use $: note("c4") instead. $: sound("bd - cp sd") $: sound("hh*8") each(fast("<2 3 "))

# errorLogger

Logs an error to the system and/or Strudel REPL console.

# _euclidRot

Strudel function `_euclidRot` from the pattern package.

# ExportCheckpoint

Strudel function `ExportCheckpoint` from the webaudio package.

# fast

Speed up a pattern.

# fit

Makes the sample fit its event duration. Good for rhythmical loops like drum breaks. Similar to loopAt .

# focus

Similar to compress , but doesn't leave gaps, and the 'focus' can be bigger than a cycle

# fold

Wavefolding distortion

# fromBipolar

Strudel function `fromBipolar` from the pattern package.

# func

Strudel function `func` from the core package with documented parameters.

# gap

Does absolutely nothing, but with a given metrical 'steps'

# generateGraph

Creates a canvas element showing a graph of the given data.

# generateReverb

Generates a reverb impulse response.

# getAllChannelData

Strudel function `getAllChannelData` from the superdough package with documented parameters.

# getClockTime

Get the current clock time in seconds (onSchedule time)

# getControlName

Strudel function `getControlName` from the core package with documented parameters.

# getCps

Get the current cycles per second

# getCurrentKeyboardState

returns the all the keys currently being pressed or released

# getDuration

Returns the duration, in seconds, of the given sample. Has optional param n (for instance, the 2 in s("casio:2") ) Note: must be called with await, otherwise you'll get a pending Promise object.

# getExportCheckpoints

Queries the pattern from begin to end and returns a list of checkpoints that signify the places in the pattern where the cps changes. If maxCheckpointDuration is specified, additional checkpoints will be inserted if the time difference between two checkpoints is longer than the specified value. The returned list of checkpoints will always have at least 2 checkpoints, signifying the start and end of the query.

# getFrequency

Given a hap, returns the frequency of the note or freq, if defined Given a note, returns the frequency of that note getFreq('c3') Given a midi note number, returns the frequency of that midi note getFreq('c3')

# getIsStarted

Has the scheduler started? In the repl, this returns true only after the full pattern code has successfully executed without errors, including any prebake files, or if the scheduler was already running from a previous pattern update.

# getPattern

Get the currently running pattern

# getPerformanceTimeSeconds

The total time that strudel has been running

# getScheduleFunc

Gets the function that applies a function for a given time and cps

# getTime

Get the current cycle time as a number

# Hap

Create a hap. Create a hap. Haps and patterns are considered immutable, but you can create a new pattern with modified haps with functions like {@link Pattern#withHaps} and {@link Pattern#withValue}.

# hard

Hard-clipping distortion

# hash2code

converts the URL hash into unicode text

# hsl

Sets the pattern's color to the given hsl

# hsla

Sets the pattern's color to the given hsla

# hurry

Both speeds up the pattern (like 'fast') and the sample playback (like 'speed').

# irand

A continuous pattern of random integers, between 0 and n-1.

# isaw

A sawtooth signal between 1 and 0 (like saw , but flipped).

# isaw2

A sawtooth signal between 1 and -1 (like saw2 , but flipped).

# isControlName

checks if a given control is registered

# isPattern

checks if the given thing is an pattern

# isquare

A square signal between 1 and 0 (like square but flipped).

# isquare2

A square signal between 1 and -1 (like isquare , but bipolar).

# itri

An inverted triangle signal between 1 and 0 (like tri , but flipped).

# itri2

An inverted triangle signal between -1 and 1 (like itri , but bipolar).

# jux

Apply a function only in the right channel.

# juxBy

Jux with adjustable stereo width. 0 = mono, 1 = full stereo.

# juxFlip

Like jux, but flips the ears each cycle.

# juxFlipBy

Like juxBy, except it flips the ears each cycle.

# _keyDown

Strudel function `_keyDown` from the pattern package with documented parameters.

# logger

Strudel function `logger` from the pattern package with documented parameters.

# mapArgs

map over the arguments of a function

# midi2note

Strudel function `midi2note` from the pattern package with documented parameters.

# morph

Takes two binary rhythms represented as lists of 1s and 0s, and a number between 0 and 1 that morphs between them. The two lists should contain the same number of true values.

# mousex

The mouse's x position value ranges from 0 to 1.

# mousey

The mouse's y position value ranges from 0 to 1.

# n

Select an index into a scale, chord or sample map.

# note

Create a pattern of notes.

# nothing

Strudel function `nothing` from the pattern package.

# numeralArgs

converts the arguments of a function into numbers

# objectMap

maps over the entries of an object

# OLAProcessor

Strudel function `OLAProcessor` from the superdough package.

# open

A signal that goes from 0 to 1 over one cycle, and then stays at 1 forever. Mainly useful in combination with other functions that reset the cycle. See also close .

# parray

Turns a list of patterns into a single pattern which outputs list-values

# parseNumeral

parses a number. supports midi notes as strings

# per

A pattern measuring the 'shortness' of events, or in other words, the duration of pattern events, in events per cycle. per doesn't have structure itself, but takes structure, and therefore event durations, from the pattern that it is combined with. For example per.struct("1 1 [1 1] 1") would give the same as "4 4 [8 8] 4" . See also its reciprocal, cyclesPer .

# perlin

Generates a continuous pattern of perlin noise , in the range 0..1.

# perx

Like per but measures the shortness of events according to an exponential curve. In particular, where the event duration halves, the returned value increases by one. perx.struct("1 1 [1 [1 1]] 1") would therefore be the same as "3 3 [4 [5 5]] 3" .

# pianoroll

Visualises a pattern as a scrolling 'pianoroll', displayed in the background of the editor. To show a pianoroll for all running patterns, use all(pianoroll) . To have a pianoroll appear below a pattern instead, prefix with _ , e.g.: sound("bd sd")._pianoroll() .

# pickAndRename

Selects entries from source and renames them via map

# pickmodOut

The same as pickOut , but if you pick a number greater than the size of the list, it wraps around, rather than sticking at the maximum value.

# pickOut

Similar to pick , but it applies an outerJoin instead of an innerJoin.

# pitchwheel

Renders a pitch circle to visualize frequencies within one octave

# polymeter

Experimental Aligns the steps of the patterns, creating polymeters. The patterns are repeated until they all fit the cycle. For example, in the below the first pattern is repeated twice, and the second is repeated three times, to fit the lowest common multiple of six steps.

# press

Syncopates a rhythm, by shifting each event halfway into its timespan.

# pressBy

Like press, but allows you to specify the amount by which each event is shifted. pressBy(0.5) is the same as press, while pressBy(1/3) shifts each event by a third of its timespan.

# pure

Strudel function `pure` from the pattern package with documented parameters.

# rand

A continuous pattern of random numbers, between 0 and 1.

# rand2

A continuous pattern of random numbers, between -1 and 1

# randL

Creates a list of random numbers of the given length

# randomSample

Strudel function `randomSample` from the superdough package.

# ref

exposes a custom value at query time. basically allows mutating state without evaluation

# register

Registers a new pattern method. The method is added to the Pattern class + the standalone function is returned from register.

# registerControl

Strudel function `registerControl` from the core package with documented parameters.

# registerMultiControl

Strudel function `registerMultiControl` from the core package with documented parameters.

# reify

Turns something into a pattern via pure(), unless it's already a pattern. If a string parser is set via {@link setStringParser}, that is used to reify strings.

# renderPatternAudioInChunks

Renders a whole pattern to an OfflineAudioContext in small chunks. Rendering in chunks provides better rendering performance by keeping the overall audio graph smaller. Not suppoerted on Firefox

# renderPatternAudioWhole

Renders a whole pattern to an OfflineAudioContext in one go.

# repl

Creates a new Repl

# replicate

Experimental replicate is similar to extend , except that replicate will "replicate" the thing being extended. This will only differ from extend when the input pattern differs from cycle to cycle.

# rev

Reverse each cycle of a pattern.

# run

Create a pattern of numbers from 0 to n-1.

# samples

Loads a collection of samples to use with s

# saw

A sawtooth signal between 0 and 1.

# saw2

A sawtooth signal between -1 and 1 (like saw , but bipolar).

# scheduleHapsChunk

Schedule all haps between 2 checkpoints

# scramble

Slices a pattern into the given number of parts, then plays those parts at random. Similar to shuffle , but parts might be played more than once, or not at all, per cycle.

# scut

Similar to 'cut', but notes that begin at the same time don't cut eachother off.

# secondsPer

A pattern measuring the duration of events, in seconds per event. secondsPer doesn't have structure itself, but takes structue, and therefore event durations, from the pattern that it is combined with. For example secondsPer.struct("1 1 [1 1] 1") with cps = 1 would give the same as "0.25 0.25 [0.125 0.125] 0.25" .

# segment

Sample a continuous pattern at a rate.

# seq

Concatenate patterns within one cycle.

# seqPLoop

Similarly to arrange , allows you to arrange multiple patterns together over multiple cycles. Unlike arrange , you specify a start and stop time for each pattern rather than duration, which means that patterns can overlap.

# sequenceP

Takes a list of patterns, and returns a pattern of lists.

# setClockTime

define how the clock time should be computed

# setcpm

Changes the global tempo to the given cycles per minute

# setCpsFunc

define how Cycles per seconds are computed

# setDefaultJoin

Sets the default method of combining events from two patterns (aka alignment ) in Strudel. The default method is 'in', meaning that patterns to the left will (typically) dictate the event timings when combined with patterns to the right. By changing alignment to 'out', the opposite will happen. With 'mix', they will combine their event timings. Note that we say the default method, because alignments can also be set explicitly with calls like 'add.mix', 'set.squeeze', etc.

# setGainCurve

Apply a function to all gains provided in patterns. Can be used to rescale gain to be quadratic, exponential, etc. rather than linear

# setIsStarted

start/stop the scheduler

# setMaxPolyphony

Set the max polyphony. If notes are ringing out via release then they will start to die out in first-in-first-out order once the max polyphony has been hit

# setPattern

Set the currently running pattern

# setScheduleFunc

Set the function that applies a function for a given time and cps

# setTime

define how the cycle time should be computed

# shuffle

Slices a pattern into the given number of parts, then plays those parts in random order. Each part will be played exactly once per cycle.

# signal

Creates a "signal", an unstructured pattern consisting of a single value that changes over time.

# silence

A silent pattern.

# sine

A sine signal between 0 and 1.

# sine2

A sine signal between -1 and 1 (like sine , but bipolar).

# sinefold

Wavefolding distortion composed with sinusoid

# slow

Slow down a pattern.

# slowcatPrime

Concatenation: combines a list of patterns, switching between them successively, one per cycle. Unlike slowcat, this version will skip cycles.

# smooth

Turns a pattern of numbers into a continuous signal. Each number in the pattern specifies the value at its onset, and over the duration of the hap, it will linearly transition to the value of the next hap. Alternatively, the end value of a hap can be specified explicitly using array notation, in which case there will be a hard jump from the end value of the hap, and the begin value of the next hap. Similar to other signals like saw or perlin , this signal should be sampled at regular intervals to actually get the desired result.

# soft

Soft-clipping distortion

# sound

Play a named sound or synthesizer.

# soundAlias

Register an alias for a sound.

# spiral

Displays a spiral visual.

# splice

Works the same as slice, but changes the playback speed of each slice to match the duration of its step.

# square

A square signal between 0 and 1.

# square2

A square signal between -1 and 1 (like square , but bipolar).

# squeeze

Pick from the list of values (or patterns of values) via the index using the given pattern of integers. The selected pattern will be compressed to fit the duration of the selecting event

# stack

Play patterns simultaneously.

# steady

A signal consisting of a constant value. Similar to {@link pure}, except that function creates a pattern with one event per cycle, whereas 'steady' patterns don't have a discrete structure.

# stepalt

Experimental Concatenates patterns stepwise, according to an inferred 'steps per cycle'. Similar to stepcat , but if an argument is a list, the whole pattern will alternate between the elements in the list.

# stepcat

'Concatenates' patterns like fastcat , but proportional to a number of steps per cycle. The steps can either be inferred from the pattern, or provided as a [length, pattern] pair. Has the alias timecat .

# stringifyValues

Takes values -- typically derived from events, i.e. hap s -- and renders them into a readable format

# struct

Apply a rhythmic structure to a pattern.

# stut

Deprecated. Like echo, but the last 2 parameters are flipped.

# tables

Loads a collection of wavetables to use with s

# time

A signal representing the cycle time.

# toBipolar

Strudel function `toBipolar` from the pattern package.

# tri

A triangle signal between 0 and 1.

# tri2

A triangle signal between -1 and 1 (like tri , but bipolar).

# unionWithObj

combine two objects into one

# uniq

Remove duplicates from list

# uniqsort

Remove duplicate primitives from list, sorting in the process. Mutates argument! Use {@link uniqsortr} for objects instead.

# uniqsortr

Remove duplicate objects from list, sorting in the process. Mutates argument! Use {@link uniqsort} for primitives instead.

# useRNG

Sets which random number generator to use. Historically Strudel would use useRNG('legacy') , which remains the default. To use a new more statistically precise RNG, try useRNG('precise') .

# wchoose

Chooses randomly from the given list of elements by giving a probability to each element

# wchooseCycles

Picks one of the elements at random each cycle by giving a probability to each element

# withSeed

Modify a pattern by applying a function to the randomSeed control if present

# withVal

Strudel function `withVal` from the core package with documented parameters.

# xfade

Cross-fades between left and right from 0 to 1: 0 = (full left, no right) .5 = (both equal) 1 = (no left, full right)

# zip

Experimental 'zips' together the steps of the provided patterns. This can create a long repetition, taking place over a single, dense cycle. Using pace to set the number of steps per cycle is therefore usually recommended.

# add

Assumes a pattern of numbers. Adds the given number to each item in the pattern.

# addVoicings

Adds a new custom voicing dictionary.

# adsr

ADSR envelope: Combination of Attack, Decay, Sustain, and Release.

# almostAlways

Shorthand for .sometimesBy(0.9, fn)

# almostNever

Shorthand for .sometimesBy(0.1, fn)

# always

Shorthand for .sometimesBy(1, fn) (always calls fn)

# anchor

The top note to align the voicing to. Defaults to c5

# and

performs a && b

# appBoth

Strudel pattern method `appBoth` from the pattern package with documented parameters.

# appLeft

Strudel pattern method `appLeft` from the pattern package with documented parameters.

# apply

Applies the given function to the pattern. Like layer, but with a single function:

# applyHannWindow

Apply Hann window in-place

# appRight

Strudel pattern method `appRight` from the pattern package with documented parameters.

# appWhole

Strudel pattern method `appWhole` from the pattern package with documented parameters.

# arp

Selects indices in in stacked notes.

# arpWith

Selects indices in in stacked notes.

# as

Sets properties in a batch.

# asNumber

Creates a new pattern with all values parsed as numerals.

# attack

Amplitude envelope attack time: Specifies how long it takes for the sound to reach its peak value, relative to the onset.

# band

Performs a bitwise and on each number and the given factor

# bank

Select the sound bank to use. To be used together with s . The bank name (+ "_") will be prepended to the value of s .

# beat

Changes the structure of a pattern by dividing the cycle into equal segments (total number of beats) and allowing to specify at which segment (beat) the pattern is played.

# begin

A pattern of numbers from 0 to 1. Skips the beginning of each sample, e.g. 0.25 to cut off the first quarter from each sample.

# blshift

Performs a bitwise left shift on each number by the given factor

# bmod

Modulates with the output from a given bus . Can be called in sequence like pat.bmod(...).bmod(...) to set up multiple modulators Send to an audio bus with otherPat.bus(..) . There are two ways to declare which control will be modulated: Explicitly put control in the config (e.g. bmod({ id: 2, c: "lpf" }) ) If the control parameter is absent, the control immediately before the bmod call will be used (e.g. s("saw").lpf(500).bmod({ id: 2 }) to modulate lpf ) Modulators can be referred to by id so that they can be updated later e.g. inside a sometimes . See example below.

# bor

Performs a bitwise or on each number and the given factor

# bpattack

Sets the attack duration for the bandpass filter envelope.

# bpdc

DC offset of the LFO for the bandpass filter

# bpdecay

Sets the decay duration for the bandpass filter envelope.

# bpdepth

Depth of the LFO for the bandpass filter

# bpdepthfrequency

Depth of the LFO for the bandpass filter, in HZ

# bpenv

Sets the bandpass filter envelope modulation depth.

# bpf

Sets the center frequency of the b and- p ass f ilter. When using mininotation, you can also optionally supply the 'bpq' parameter separated by ':'.

# bpq

Sets the b and- p ass q -factor (resonance).

# bprate

Rate of the LFO for the bandpass filter

# bprelease

Sets the release time for the bandpass filter envelope.

# bpshape

Shape of the LFO for the bandpass filter

# bpskew

Skew of the LFO for the bandpass filter

# bpsustain

Sets the sustain amplitude for the bandpass filter envelope.

# bpsync

Cycle-synced rate of the LFO for the bandpass filter

# brak

Returns a new pattern where every other cycle is played once, twice as fast, and offset in time by one quarter of a cycle. Creates a kind of breakbeat feel.

# brshift

Performs a bitwise right shift on each number by the given factor

# bus

A bus is a send which can be used for mixing patterns. It combines with.. s("bus") to play that bus through another pattern (for, say, applying non-linear effects like distortion to multiple signals) otherPat.bmod(..) (to modulate another pattern with the bus)

# busgain

Postgain multiplier prior to sending the signal to the audio bus.

# bxor

Performs a bitwise xor on each number and the given factor

# byteBeatExpression

Create byte beats with custom expressions

# byteBeatStartTime

Create byte beats with custom expressions

# ccn

MIDI control number: Sends a MIDI control change message.

# ccv

MIDI control value: Sends a MIDI control change message.

# ceil

Assumes a numerical pattern. Returns a new pattern with all values set to their mathematical ceiling. E.g. 3.2 replaced with 4 , and -4.2 replaced with -4 .

# channel

Choose the channel the pattern is sent to

# channels

Allows you to set the output channels on the interface

# choose

Strudel pattern method `choose` from the pattern package with documented parameters.

# choose2

As with choose, but the pattern that this method is called on should be in the range -1 .. 1

# chop

Chop each sample into slices.

# chord

The chord to voice

# chorus

mix control for the chorus effect

# chunk

Divides a pattern into a given number of parts, then cycles through those parts in turn, applying the given function to each part in turn (one part per cycle).

# chunkBack

Like chunk , but cycles through the parts in reverse order. Known as chunk' in tidalcycles

# chunkBackInto

Like chunkInto , but moves backwards through the chunks.

# chunkInto

Like chunk , but the function is applied to a looped subcycle of the source pattern.

# clip

Multiplies the duration with the given number. Also cuts samples off at the end if they exceed the duration.

# coarse

Fake-resampling for lowering the sample rate. Caution: This effect seems to only work in chromium based browsers

# color

Sets the color of the hap in visualizations like pianoroll or highlighting.

# compress

Compress each cycle into the given timespan, leaving a gap

# compressor

Dynamics Compressor. The params are compressor("threshold:ratio:knee:attack:release") More info here

# computeMagnitudes

Compute squared magnitudes for peak finding

# contract

Experimental Contracts the step size of the pattern by the given factor. See also expand .

# control

MIDI control: Sends a MIDI control change message.

# cpm

Strudel pattern method `cpm` from the pattern package.

# crush

Bit crusher effect.

# cut

In the style of classic drum-machines, cut will stop a playing sample as soon as another samples with in same cutgroup is to be played. An example would be an open hi-hat followed by a closed one, essentially muting the open.

# decay

Amplitude envelope decay time: the time it takes after the attack time to reach the sustain level. Note that the decay is only audible if the sustain value is lower than 1.

# defragmentHaps

Strudel pattern method `defragmentHaps` from the pattern package.

# degrade

Randomly removes 50% of events from the pattern. Shorthand for .degradeBy(0.5)

# degradeBy

Randomly removes events from the pattern by a given amount. 0 = 0% chance of removal 1 = 100% chance of removal

# degradeByWith

degradeByWith is like degradeBy , but with control over the signal used to degrade the pattern. It removes events from a pattern given a signal of numbers and a cutoff value for interpreting that pattern as true or false. degradeBy(x) is essentially degradeByWith(rand, x)

# delay

Sets the level of the delay signal. When using mininotation, you can also optionally add the 'delaytime' and 'delayfeedback' parameter, separated by ':'.

# delayfeedback

Sets the level of the signal that is fed back into the delay. Caution: Values >= 1 will result in a signal that gets louder and louder! Don't do it

# delaysync

Sets the time of the delay effect in cycles.

# delaytime

Sets the time of the delay effect in seconds.

# detune

Set detune for stacked voices of supported oscillators.

# dictionary

Which dictionary to use for the voicings. This falls back to the default dictionary if not provided

# discreteOnly

Strudel pattern method `discreteOnly` from the pattern package.

# distort

Wave shaping distortion. CAUTION: it can get loud. Second option in optional array syntax (ex: ".9:.5") applies a postgain to the output. Third option sets the waveshaping type. Most useful values are usually between 0 and 10 (depending on source gain). If you are feeling adventurous, you can turn it up to 11 and beyond ;)

# distorttype

Type of waveshaping distortion to apply.

# distortvol

Postgain for waveshaping distortion.

# div

Divides each number by the given factor.

# djf

DJ filter, below 0.5 is low pass filter, above is high pass filter.

# drive

Filter overdrive for supported filter types

# drop

Experimental Drops the given number of steps from a pattern. A positive number will drop steps from the start of a pattern, and a negative number from the end.

# dry

Set dryness of reverb. See room and size for more information about reverb.

# duckattack

The time required for the ducked signal(s) to return to their normal volume. Can vary across orbits with the ':' mininotation, e.g. duckonset("0:0.003") . Note: this requires first applying the effect to multiple orbits with e.g. duckorbit("2:3") .

# duckdepth

The amount of ducking applied to target orbit Can vary across orbits with the ':' mininotation, e.g. duckdepth("0.3:0.1") . Note: this requires first applying the effect to multiple orbits with e.g. duckorbit("2:3") .

# duckonset

The time required for the ducked signal(s) to reach their lowest volume. Can be used to prevent clicking or for creative rhythmic effects. Can vary across orbits with the ':' mininotation, e.g. duckonset("0:0.003") . Note: this requires first applying the effect to multiple orbits with e.g. duckorbit("2:3") .

# duckorbit

Modulate the amplitude of an orbit to create a "sidechain" like effect. Can be applied to multiple orbits with the ':' mininotation, e.g. duckorbit("2:3")

# duration

Sets the duration of the event in cycles. Similar to clip / legato, it also cuts samples off at the end if they exceed the duration.

# early

Nudge a pattern to start earlier.

# echo

Superimpose and offset multiple times, gradually decreasing the velocity

# echoWith

Superimpose and offset multiple times, applying the given function each time.

# end

The same as .begin, but cuts off the end off each sample.

# env

Configures an envelope. Can be called in sequence like pat.env(...).env(...) to set up multiple envelopes There are two ways to declare which control will be modulated: Explicitly put control in the config (e.g. env({ c: "lpf" }) ) If the control parameter is absent, the control immediately before the env call will be used (e.g. s("saw").lpf(500).env({ a: 1 }) to modulate lpf ) Modulators can be referred to by id so that they can be updated later e.g. inside a sometimes . See example below.

# eq

performs a == b

# eqt

performs a === b (strictly equal)

# euclid

Apply a Euclidean rhythm to a pattern.

# euclidish

A 'euclid' variant with an additional parameter that morphs the resulting rhythm from 0 (no morphing) to 1 (completely 'even'). For example sound("bd").euclidish(3,8,0) would be the same as sound("bd").euclid(3,8) , and sound("bd").euclidish(3,8,1) would be the same as sound("bd bd bd") . sound("bd").euclidish(3,8,0.5) would have a groove somewhere between. Inspired by the work of Malcom Braff.

# euclidLegato

Similar to euclid , but each pulse is held until the next pulse, so there will be no gaps. A negative number of steps changes it into euclid .

# euclidLegatoRot

Similar to euclid , but each pulse is held until the next pulse, so there will be no gaps, and has an additional parameter for 'rotating' the resulting sequence. A negative number of steps changes it into euclidRot .

# euclidRot

Like euclid , but has an additional parameter for 'rotating' the resulting sequence.

# every

An alias for firstOf

# expand

Experimental Expands the step size of the pattern by the given factor.

# extend

Experimental extend is similar to fast in that it increases its density, but it also increases the step count accordingly. So stepcat("a b".extend(2), "c d") would be the same as "a b a b c d" , whereas stepcat("a b".fast(2), "c d") would be the same as "[a b] [a b] c d" .

# fadeTime

Strudel pattern method `fadeTime` from the core package with documented parameters.

# fanchor

controls the center of the filter envelope. 0 is unipolar positive, .5 is bipolar, 1 is unipolar negative

# fast

Speed up a pattern.

# fastChunk

Like chunk , but the cycles of the source pattern aren't repeated for each set of chunks.

# fastGap

speeds up a pattern like fast, but rather than it playing multiple times as fast would it instead leaves a gap in the remaining space of the cycle. For example, the following will play the sound pattern "bd sn" only once but compressed into the first half of the cycle, i.e. twice as fast.

# filter

Filters haps using the given function

# filterHaps

Returns a new Pattern, which only returns {@link Hap}s that meet the given test.

# filterValues

As with {@link Pattern#filterHaps}, but the function is applied to values inside haps.

# filterWhen

Filters haps by their begin time

# findPeaks

Find peaks in spectrum magnitudes

# firstCycle

Strudel pattern method `firstCycle` from the pattern package with documented parameters.

# firstCycleValues

Strudel pattern method `firstCycleValues` from the pattern package.

# firstOf

Applies the given function every n cycles, starting from the first cycle.

# floor

Assumes a numerical pattern. Returns a new pattern with all values set to their mathematical floor. E.g. 3.7 replaced with to 3 , and -4.2 replaced with -5 .

# fm

Sets the Frequency Modulation of the synth. Controls the modulation index, which defines the brightness of the sound. A number may be added afterwards to control the modulation index of any of the 8 individual FMs (e.g. fm3 ). Also, FMs may be routed into each other with matrix commands like fm13 , which would send fm1 back into fm3

# fmattack

Attack time for the FM envelope: time it takes to reach maximum modulation A number may be added afterwards to control the attack of the envelope of any of the 8 individual FMs (e.g. fmatt5 )

# fmdecay

Decay time for the FM envelope: seconds until the sustain level is reached after the attack phase. A number may be added afterwards to control the decay of the envelope of any of the 8 individual FMs (e.g. fmdec6 )

# fmenv

Ramp type of fm envelope. Exp might be a bit broken.. A number may be added afterwards to control the envelope of any of the 8 individual FMs (e.g. fmenv4 )

# fmh

Sets the Frequency Modulation Harmonicity Ratio. Controls the timbre of the sound. Whole numbers and simple ratios sound more natural, while decimal numbers and complex ratios sound metallic. A number may be added afterwards to control the harmonicity of any of the 8 individual FMs (e.g. fmh2 )

# fmrelease

Release time for the FM envelope: how much modulation is applied after the note is released A number may be added afterwards to control the release of the envelope of any of the 8 individual FMs (e.g. fmrel8 )

# fmsustain

Sustain level for the FM envelope: how much modulation is applied after the decay phase A number may be added afterwards to control the sustain of the envelope of any of the 8 individual FMs (e.g. fmsus7 )

# fmwave

Waveform of the fm modulator A number may be added afterwards to control the waveform any of the 8 individual FMs (e.g. fmwave6 )

# freq

Set frequency of sound.

# fscope

Renders an oscilloscope for the frequency domain of the audio signal.

# ftype

Sets the filter type. The ladder filter is more aggressive. More types might be added in the future.

# FX

Establishes an FX chain. Can be called by chaining .FX(fx1).FX(fx2).. calls and/or in a single .FX(fx1, fx2, ..) call. The fx1, .. are patterns which establish the controls of the given effect. See examples.

# gain

Controls the gain by an exponential amount.

# grow

Experimental Progressively grows the pattern by 'n' steps until the full pattern is played, or if a second value is given (using mininotation list syntax with : ), that number of times. A positive number will progressively grow steps from the start of a pattern, and a negative number from the end.

# gt

performs a > b

# gte

performs a >= b

# handleOutputBuffersToRetrieve

Add contents of output buffers just processed to output buffers

# hpattack

Sets the attack duration for the highpass filter envelope.

# hpdc

DC offset of the LFO for the highpass filter

# hpdecay

Sets the decay duration for the highpass filter envelope.

# hpdepth

Depth of the LFO for the highpass filter

# hpdepthfrequency

Depth of the LFO for the hipass filter, in hz

# hpenv

Sets the highpass filter envelope modulation depth.

# hpf

Applies the cutoff frequency of the h igh- p ass f ilter. When using mininotation, you can also optionally add the 'hpq' parameter, separated by ':'.

# hpq

Controls the h igh- p ass q -value.

# hprate

Rate of the LFO for the highpass filter

# hprelease

Sets the release time for the highpass filter envelope.

# hpshape

Shape of the LFO for the highpass filter

# hpskew

Skew of the LFO for the highpass filter

# hpsustain

Sets the sustain amplitude for the highpass filter envelope.

# hpsync

Cycle-synced rate of the LFO for the highpass filter

# hush

Silences a pattern.

# i

Selects the given degree. Currently used in xen and tune :

# inhabit

Picks patterns (or plain values) either from a list (by index) or a lookup table (by name). Similar to pick , but cycles are squeezed into the target ('inhabited') pattern.

# inhabitmod

The same as inhabit , but if you pick a number greater than the size of the list, it wraps around, rather than sticking at the maximum value. For example, if you pick the fifth pattern of a list of three, you'll get the second one.

# inside

Carries out an operation 'inside' a cycle.

# into

Breaks a pattern into pieces according to the structure of a given pattern. True values in the given pattern cause the corresponding subcycle of the source pattern to be looped, and for an (optional) given function to be applied. False values result in the corresponding part of the source pattern to be played unchanged.

# invert

Swaps 1s and 0s in a binary pattern.

# irbegin

Sets the beginning of the IR response sample

# iresponse

Sets the sample to use as an impulse response for the reverb.

# irspeed

Sets speed of the sample for the impulse response.

# isobite

Similar to struct , but every hap in the structure pattern plays the next cycle of the main pattern. With a different number of cycles in the main pattern and haps in the structure pattern, this creates an isorhythm. Note: This function works on the assumption that the structure pattern repeats every cycle. If the structure pattern only repeats after multiple cycles, it may skip or repeat certain parts of the melody.

# iter

Increment the starting subdivision each cycle.

# iterBack

Like iter , but plays the subdivisions in reverse order. Known as iter' in tidalcycles

# jux

Apply a function only in the right channel.

# K

Produces a Kabelsalat modular sound engine. This can be used as either an effect (by including audioin() at the beginning of your kabel expression) or as a sound source (via any expression which doesn't start with audioin() ). Some helpers you have available to you: Strudel mini notation works fine in K(..) via "" or `` More complex Strudel expressions (like "0 1 2".fast(4) or irand(24)) can be written by wrapping them in S(..) inside your Kabel code We expose Strudel's note frequency under sFreq and Strudel's gate information under sGate You can use more complex multi-line expressions (like let x = a; let y = b; x.lpf(y); ) by wrapping them inside a function in K (see example).

# keep

When called on a pattern a , with a input pattern b ( a.keep(b) ), combines a and b such that anything defined in a , and anything defined in b that is not defined in a will be in the resulting pattern The structure is maintained from a , because the default pattern alignment is in , see the section on Pattern Alignment in the technical manual in the docs This is the inverse of set See examples below

# keyDown

returns true when a key or array of keys is held Key name reference

# label

Sets the displayed text for an event on the pianoroll

# lastOf

Applies the given function every n cycles, starting from the last cycle.

# late

Nudge a pattern to start later.

# layer

Layers the result of the given function(s). Like superimpose , but without the original pattern:

# lfo

Configures an LFO. Can be called in sequence like pat.lfo(...).lfo(...) to set up multiple LFOs. There are two ways to declare which control will be modulated: Explicitly put control in the config (e.g. lfo({ c: "lpf" }) ) If the control parameter is absent, the control immediately before the lfo call will be used (e.g. s("saw").lpf(500).lfo() to modulate lpf ) Modulators can be referred to by id so that they can be updated later e.g. inside a sometimes . See example below.

# linger

Selects the given fraction of the pattern and repeats that part to fill the remainder of the cycle.

# log

Writes the content of the current event to the console (visible in the side menu).

# logValues

A simplified version of log which writes all "values" (various configurable parameters) within the event to the console (visible in the side menu).

# loop

Loops the sample. Note that the tempo of the loop is not synced with the cycle tempo. To change the loop region, use loopBegin / loopEnd.

# loopAt

Makes the sample fit the given number of cycles by changing the speed.

# loopAtCps

Makes the sample fit the given number of cycles and cps value, by changing the speed. deprecated: use loopAt or fit instead, together with setCps / setCpm.

# loopBegin

Begin to loop at a specific point in the sample (inbetween begin and end ). Note that the loop point must be inbetween begin and end , and before loopEnd ! Note: Samples starting with wt_ will automatically loop! (wt = wavetable)

# loopEnd

End the looping section at a specific point in the sample (inbetween begin and end ). Note that the loop point must be inbetween begin and end , and after loopBegin !

# lpattack

Sets the attack duration for the lowpass filter envelope.

# lpdc

DC offset of the LFO for the lowpass filter

# lpdecay

Sets the decay duration for the lowpass filter envelope.

# lpdepth

Depth of the LFO for the lowpass filter

# lpdepthfrequency

Depth of the LFO for the lowpass filter, in HZ

# lpenv

Sets the lowpass filter envelope modulation depth.

# lpf

Applies the cutoff frequency of the l ow- p ass f ilter. When using mininotation, you can also optionally add the 'lpq' parameter, separated by ':'.

# lpq

Controls the l ow- p ass q -value.

# lprate

Rate of the LFO for the lowpass filter

# lprelease

Sets the release time for the lowpass filter envelope.

# lpshape

Shape of the LFO for the lowpass filter

# lpskew

Skew of the LFO for the lowpass filter

# lpsustain

Sets the sustain amplitude for the lowpass filter envelope.

# lpsync

Cycle-synced rate of the LFO for the lowpass filter

# lt

performs a < b

# lte

performs a <= b

# mask

Returns silence when mask is 0 or "~"

# midibend

MIDI pitch bend: Sends a MIDI pitch bend message.

# midichan

MIDI channel: Sets the MIDI channel for the event.

# midicmd

MIDI command: Sends a MIDI command message.

# midiport

MIDI port: Sets the MIDI port for the event.

# miditouch

MIDI key after touch: Sends a MIDI key after touch message.

# mod

Divides each number by the given factor and returns the remainder

# mode

How the voicing is aligned to the anchor below : top note <= anchor duck : top note <= anchor, anchor excluded above : bottom note >= anchor root : bottom note is the lowest root of the chord >= anchor oldabove : old (buggy) behavior of above, kept for legacy reason oldroot : old (buggy) behavior of root, kept for legacy reason

# mul

Multiplies each number by the given factor.

# n

Selects the given index: for samples, it picks the sample by index, with wrap around for scales, it picks the scale degree for voicings, it picks the voice index

# ne

performs a != b

# NeoCyclist

Strudel pattern method `NeoCyclist` from the core package with documented parameters.

# net

performs a !== b (strictly not equal)

# never

Shorthand for .sometimesBy(0, fn) (never calls fn)

# noise

Adds pink noise to the mix

# note

Plays the given note name or midi number. A note name consists of a letter (a-g or A-G) optional accidentals (b or #) optional (possibly negative) octave number (0-9). Defaults to 3 Examples of valid note names: c , bb , Bb , f# , c3 , A4 , Eb2 , c#5 You can also use midi numbers instead of note names, where 69 is mapped to A4 440Hz in 12EDO.

# now

Strudel pattern method `now` from the core package.

# nrpnn

MIDI NRPN non-registered parameter number: Sends a MIDI NRPN non-registered parameter number message.

# nrpv

MIDI NRPN non-registered parameter value: Sends a MIDI NRPN non-registered parameter value message.

# octave

Strudel pattern method `octave` from the core package with documented parameters.

# octaves

How many octaves are voicing steps spread apart, defaults to 1

# off

Superimposes the function result on top of the original pattern, delayed by the given time.

# offset

Sets how the voicing is offset from the anchored position

# often

Shorthand for .sometimesBy(0.75, fn)

# onSchedule

Attaches a function that is called for each hap onset.

# onsetsOnly

Strudel pattern method `onsetsOnly` from the pattern package.

# onTriggerTime

make something happen on event time uses browser timeout which is innacurate for audio tasks

# or

performs a || b

# orbit

An orbit is a global parameter context for patterns. Patterns with the same orbit will share the same global effects.

# oschost

The host to send open sound control messages to. Requires running the OSC bridge.

# oscport

The port to send open sound control messages to. Requires running the OSC bridge.

# outside

Carries out an operation 'outside' a cycle.

# pace

Experimental Speeds a pattern up or down, to fit to the given number of steps per cycle.

# palindrome

Alternate a pattern between forward and reversed forms.

# pan

Sets position in stereo.

# panchor

Sets the range anchor of the envelope: anchor 0: range = [note, note + penv] anchor 1: range = [note - penv, note] If you don't set an anchor, the value will default to the psustain value.

# panspan

Strudel pattern method `panspan` from the core package with documented parameters.

# pansplay

Strudel pattern method `pansplay` from the core package with documented parameters.

# partials

Scale the magnitude of the harmonics of one of the core synths ('sine', 'tri', 'saw', ..) Can also be used to create a new synth via s('user').partials(...)

# pattack

Attack time of pitch envelope.

# Pattern

Strudel pattern method `Pattern` from the pattern package with documented parameters.

# pcurve

Curve of envelope. Defaults to linear. exponential is good for kicks

# pdecay

Decay time of pitch envelope.

# penv

Amount of pitch envelope. Negative values will flip the envelope. If you don't set other pitch envelope controls, pattack:.2 will be the default.

# phaser

Phaser audio effect that approximates popular guitar pedals.

# phasercenter

The center frequency of the phaser in HZ. Defaults to 1000

# phaserdepth

The amount the signal is affected by the phaser effect. Defaults to 0.75

# phasersweep

The frequency sweep range of the lfo for the phaser effect. Defaults to 2000

# phases

Rotates the harmonics of one of the core synths ('sine', 'tri', 'saw', 'user', ..) by a list of phases

# pick

Picks patterns (or plain values) either from a list (by index) or a lookup table (by name). Similar to inhabit , but maintains the structure of the original patterns. The lookup can also be a pattern of objects, such as a pattern of controls, in which case each of its events is used as the lookup table.

# pickF

pickF lets you use a pattern of numbers to pick which function to apply to another pattern.

# pickmod

The same as pick , but if you pick a number greater than the size of the list, it wraps around, rather than sticking at the maximum value. For example, if you pick the fifth pattern of a list of three, you'll get the second one.

# pickmodF

The same as pickF , but if you pick a number greater than the size of the functions list, it wraps around, rather than sticking at the maximum value.

# pickmodReset

The same as pickReset , but if you pick a number greater than the size of the list, it wraps around, rather than sticking at the maximum value.

# pickmodRestart

The same as pickRestart , but if you pick a number greater than the size of the list, it wraps around, rather than sticking at the maximum value.

# pickReset

Similar to pick , but the choosen pattern is reset when its index is triggered.

# pickRestart

Similar to pick , but the choosen pattern is restarted when its index is triggered.

# ply

Repeat each event the given number of times.

# plyForEach

The plyForEach function repeats each event the given number of times, applying the given function to each event. This version of ply uses the iteration index as an argument to the function, similar to echoWith.

# plyWith

The plyWith function repeats each event the given number of times, applying the given function to each event.\n

# postgain

Gain applied after all effects have been processed.

# pow

Raises each number to the power of the given factor

# prelease

Release time of pitch envelope

# prepareInputBuffersToSend

Copy contents of input buffers to buffer actually sent to process

# progNum

MIDI program number: Sends a MIDI program change message.

# pw

Controls the pulsewidth of the pulse oscillator

# pwrate

Controls the lfo rate for the pulsewidth of the pulse oscillator

# pwsweep

Controls the lfo sweep for the pulsewidth of the pulse oscillator

# queryArc

Strudel pattern method `queryArc` from the pattern package with documented parameters.

# range

Assumes a numerical pattern, containing unipolar values in the range 0 .. 1. Returns a new pattern with values scaled to the given min/max range. Most useful in combination with continuous patterns.

# range2

Assumes a numerical pattern, containing bipolar values in the range -1 .. 1 Returns a new pattern with values scaled to the given min/max range.

# rangex

Assumes a numerical pattern, containing unipolar values in the range 0 .. 1 Returns a new pattern with values scaled to the given min/max range, following an exponential curve.

# rarely

Shorthand for .sometimesBy(0.25, fn)

# ratio

Allows dividing numbers via list notation using ":". Returns a new pattern with just numbers.

# readInputs

Read next web audio block to input buffers

# reallocateChannelsIfNeeded

Handles dynamic reallocation of input/output channels buffer (channel numbers may vary during lifecycle)

# release

Amplitude envelope release time: The time it takes after the offset to go from sustain level to zero.

# removeUndefineds

Strudel pattern method `removeUndefineds` from the pattern package.

# repeatCycles

Repeats each cycle the given number of times.

# reset

Resets the pattern to the start of the cycle for each onset of the reset pattern.

# restart

Restarts the pattern for each onset of the restart pattern. While reset will only reset the current cycle, restart will start from cycle 0.

# rev

Reverse each cycle of a pattern.

# revv

Reverse a whole pattern. See also rev for reversing each cycle.

# ribbon

Loops the pattern inside an offset for cycles . If you think of the entire span of time in cycles as a ribbon, you can cut a single piece and loop it.

# room

Sets the level of reverb. When using mininotation, you can also optionally add the 'size' parameter, separated by ':'.

# roomdim

Reverb lowpass frequency at -60dB (in hertz). When this property is changed, the reverb will be recaculated, so only change this sparsely..

# roomfade

Reverb fade time (in seconds). When this property is changed, the reverb will be recaculated, so only change this sparsely..

# roomlp

Reverb lowpass starting frequency (in hertz). When this property is changed, the reverb will be recaculated, so only change this sparsely..

# roomsize

Sets the room size of the reverb, see room . When this property is changed, the reverb will be recaculated, so only change this sparsely..

# rootNotes

Maps the chords of the incoming pattern to root notes in the given octave.

# round

Assumes a numerical pattern. Returns a new pattern with all values rounded to the nearest integer.

# scale

Turns numbers into notes in the scale (zero indexed) or quantizes notes to a scale. When describing notes via numbers, note that negative numbers can be used to wrap backwards in the scale as well as sharps or flats to produce notes outside of the scale. Also sets scale for other scale operations, like {@link Pattern#scaleTranspose}. A scale consists of a root note (e.g. c4 , c , f# , bb4 ) followed by semicolon (':') and then a scale type . The scale name must be written without spaces (because it would be interpreted as a multi-step pattern otherwise). If your scale name includes spaces, replace them with colons. The root note defaults to octave 3, if no octave number is given.

# scaleTranspose

Transposes notes inside the scale by the number of steps. Expected to be called on a Pattern which already has a {@link Pattern#scale}

# scope

Renders an oscilloscope for the time domain of the audio signal.

# scrub

Allows you to scrub an audio file like a tape loop by passing values that represents the position in the audio file in the optional array syntax ex: "0.5:2", the second value controls the speed of playback

# seed

Change the seed for random signals. Normally, random signals depend on time, so two patterns at the same time will have the same random values. Specifying a new seed changes the signal output by rand . This also affects other functions that use randomness, like shuffle and sometimes .

# segment

Sample a continuous pattern at a rate.

# set

When called on a pattern a , with a input pattern b ( a.set(b) ), combines a and b such that anything defined in b and anything defined in a that is not defined in b will be in the resulting pattern. The structure is maintained from a , because the default pattern alignment is in , see the section on Pattern Alignment in the technical manual in the docs This is the inverse of keep See examples below

# setContext

Strudel pattern method `setContext` from the pattern package with documented parameters.

# shape

(Deprecated) Wave shaping distortion. WARNING: can suddenly get unpredictably loud. Please use distort instead, which has a more predictable response curve second option in optional array syntax (ex: ".9:.5") applies a postgain to the output

# shiftInputBuffers

Shift left content of input buffers to receive new web audio block

# shiftOutputBuffers

Shift left content of output buffers to receive new web audio block

# shiftPeaks

Shift peaks and regions of influence by pitchFactor into new specturm

# showFirstCycle

Strudel pattern method `showFirstCycle` from the pattern package.

# shrink

Experimental Progressively shrinks the pattern by 'n' steps until there's nothing left, or if a second value is given (using mininotation list syntax with : ), that number of times. A positive number will progressively drop steps from the start of a pattern, and a negative number from the end.

# slice

Chops samples into the given number of slices, triggering those slices with a given pattern of slice numbers. Instead of a number, it also accepts a list of numbers from 0 to 1 to slice at specific points.

# slow

Slow down a pattern.

# someCycles

Shorthand for .someCyclesBy(0.5, fn)

# someCyclesBy

Randomly applies the given function by the given probability on a cycle by cycle basis. Similar to sometimesBy

# sometimes

Applies the given function with a 50% chance

# sometimesBy

Randomly applies the given function by the given probability. Similar to someCyclesBy

# sortHapsByPart

Strudel pattern method `sortHapsByPart` from the pattern package.

# source

Define a custom webaudio node to use as a sound source.

# spectrum

Renders a spectrum analyzer for the incoming audio signal.

# speed

Changes the speed of sample playback, i.e. a cheap way of changing pitch.

# splitQueries

Strudel pattern method `splitQueries` from the pattern package.

# spread

Set the stereo pan spread for supported oscillators

# stack

The given items are played at the same time at the same length.

# stackCenter

The input patterns are aligned to the right, with silence padded to the shorter pattern(s) in the initial steps if there's a stepcount disparity. See also stackLeft and stackRight

# stackLeft

The input patterns are aligned to the left, with silence padded to the shorter pattern(s) in the final steps if there's a stepcount disparity. See also stackRight and stackCenter/stackCentre

# stackRepeat

Shorthand for pm(patterns).pace(m) where m is the max step count in the input patterns

# stackRight

The input patterns are aligned to the right, with silence padded to the shorter pattern(s) in the initial steps if there's a stepcount disparity. See also stackLeft and stackCenter/stackCentre

# stepearly

Strudel pattern method `stepearly` from the pattern package.

# steplate

Strudel pattern method `steplate` from the pattern package.

# stretch

Changes the pitch of the sample without changing its speed. The frequencies are multiplied by (factor + 1) for positive numbers and by max(factor / 4 + 1, 0) for negative numbers. So tuning up by octaves can be done with 1, 3, 7, ... and tuning down by octaves with -2, -3, -3.5...

# striate

Striate each sample into interleaved slices.

# stripContext

Strudel pattern method `stripContext` from the pattern package.

# struct

Apply a rhythmic structure to a pattern.

# sub

Like add, but the given numbers are subtracted.

# superimpose

Superimposes the result of the given function(s) on top of the original pattern:

# sustain

Amplitude envelope sustain level: The level which is reached after attack / decay, being sustained until the offset.

# swing

Shorthand for swingBy with 1/3:

# swingBy

The function swingBy x n breaks each cycle into n slices, and then delays events in the second half of each slice by the amount x , which is relative to the size of the (half) slice. So if x is 0 it does nothing, 0.5 delays for half the note duration, and 1 will wrap around to doing nothing again. The end result is a shuffle or swing-like rhythm

# sysex

MIDI sysex: Sends a MIDI sysex message.

# sysexdata

MIDI sysex data: Sends a MIDI sysex message.

# sysexid

MIDI sysex ID: Sends a MIDI sysex identifier message.

# tag

Tags each Hap with an identifier. Good for filtering. The function populates Hap.context.tags (Array).

# take

Experimental Takes the given number of steps from a pattern (dropping the rest). A positive number will take steps from the start of a pattern, and a negative number from the end.

# tour

Experimental Inserts a pattern into a list of patterns. On the first repetition it will be inserted at the end of the list, then moved backwards through the list on successive repetitions. The patterns are added together stepwise, with all repetitions taking place over a single cycle. Using pace to set the number of steps per cycle is therefore usually recommended.

# transient

Transient shaper. Gives independent control over the emphasis on transients and sustains

# transpose

Change the pitch of each value by the given amount. Expects numbers or note strings as values. The amount can be given as a number of semitones or as a string in interval short notation. If you don't care about enharmonic correctness, just use numbers. Otherwise, pass the interval of the form: ST where S is the degree number and T the type of interval with M = major m = minor P = perfect A = augmented d = diminished Examples intervals: 1P = unison 3M = major third 3m = minor third 4P = perfect fourth 4A = augmented fourth 5P = perfect fifth 5d = diminished fifth

# tremolo

Modulate the amplitude of a sound with a continuous waveform

# tremolodepth

Depth of amplitude modulation

# tremolophase

Alter the phase of the modulation waveform

# tremoloshape

Shape of amplitude modulation

# tremoloskew

Alter the shape of the modulation waveform

# tremolosync

Modulate the amplitude of a sound with a continuous waveform

# undegrade

Inverse of degrade : Randomly removes 50% of events from the pattern. Shorthand for .undegradeBy(0.5) Events that would be removed by degrade are let through by undegrade and vice versa (see second example).

# undegradeBy

Inverse of degradeBy : Randomly removes events from the pattern by a given amount. 0 = 100% chance of removal 1 = 0% chance of removal Events that would be removed by degradeBy are let through by undegradeBy and vice versa (see second example).

# unison

Set number of stacked voices for supported oscillators.

# velocity

Sets the velocity from 0 to 1. Is multiplied together with gain.

# vib

Applies a vibrato to the frequency of the oscillator.

# vibmod

Sets the vibrato depth in semitones. Only has an effect if vibrato | vib | v is is also set

# voicing

Turns chord symbols into voicings. You can use the following control params: chord : Note, followed by chord symbol, e.g. C Am G7 Bb^7 dict : voicing dictionary to use, falls back to default dictionary anchor : the note that is used to align the chord mode : how the voicing is aligned to the anchor below : top note <= anchor duck : top note <= anchor, anchor excluded above : bottom note >= anchor root : bottom note is the lowest root of the chord >= anchor oldabove : old (buggy) behavior of above, kept for legacy reason oldroot : old (buggy) behavior of root, kept for legacy reason offset : whole number that shifts the voicing up or down to the next voicing n : if set, the voicing is played like a scale. Overshooting numbers will be octaved All of the above controls are optional, except chord . If you pass a pattern of strings to voicing, they will be interpreted as chords.

# voicings

DEPRECATED: still works, but it is recommended you use .voicing instead (without s). Turns chord symbols into voicings, using the smoothest voice leading possible. Uses chord-voicings package .

# vowel

Formant filter to make things sound like vowels.

# warp

Amount of warp (alteration of the waveform) to apply to the wavetable oscillator

# warpattack

Attack time of the wavetable oscillator's warp envelope

# warpdc

DC offset of the LFO for the wavetable oscillator's warp

# warpdecay

Decay time of the wavetable oscillator's warp envelope

# warpdepth

Depth of the LFO for the wavetable oscillator's warp

# warpenv

Amount of envelope applied wavetable oscillator's position envelope

# warpmode

Type of warp (alteration of the waveform) to apply to the wavetable oscillator. The current options are: none, asym, bendp, bendm, bendmp, sync, quant, fold, pwm, orbit, spin, chaos, primes, binary, brownian, reciprocal, wormhole, logistic, sigmoid, fractal, flip

# warprate

Rate of the LFO for the wavetable oscillator's warp

# warprelease

Release time of the wavetable oscillator's warp envelope

# warpshape

Shape of the LFO for the wavetable oscillator's warp

# warpskew

Skew of the LFO for the wavetable oscillator's warp

# warpsustain

Sustain time of the wavetable oscillator's warp envelope

# warpsync

cycle synced rate of the LFO for the wavetable warp position

# when

Applies the given function whenever the given pattern is in a true state.

# whenKey

Do something on a keypress, or array of keypresses Key name reference

# withContext

Strudel pattern method `withContext` from the pattern package with documented parameters.

# withHap

Strudel pattern method `withHap` from the pattern package with documented parameters.

# withHaps

Strudel pattern method `withHaps` from the pattern package with documented parameters.

# withHapSpan

Strudel pattern method `withHapSpan` from the pattern package with documented parameters.

# withHapTime

Strudel pattern method `withHapTime` from the pattern package with documented parameters.

# within

Use within to apply a function to only a part of a pattern.

# withLoc

Strudel pattern method `withLoc` from the pattern package with documented parameters.

# withQuerySpan

Strudel pattern method `withQuerySpan` from the pattern package with documented parameters.

# withQueryTime

Strudel pattern method `withQueryTime` from the pattern package with documented parameters.

# withValue

Returns a new pattern, with the function applied to the value of each {@link Hap}. It has the alias fmap .

# wordfall

Displays a vertical pianoroll with event labels. Supports all the same options as pianoroll.

# worklet

Strudel pattern method `worklet` from the pattern package with documented parameters.

# writeOutputs

Write next web audio block from output buffers

# wt

Position in the wavetable of the wavetable oscillator

# wtattack

Attack time of the wavetable oscillator's position envelope

# wtdc

DC offset of the LFO for the wavetable oscillator's position

# wtdecay

Decay time of the wavetable oscillator's position envelope

# wtdepth

Depth of the LFO for the wavetable oscillator's position

# wtenv

Amount of envelope applied wavetable oscillator's position envelope

# wtphaserand

Amount of randomness of the initial phase of the wavetable oscillator.

# wtrate

Rate of the LFO for the wavetable oscillator's position

# wtrelease

Release time of the wavetable oscillator's position envelope

# wtshape

Shape of the LFO for the wavetable oscillator's position

# wtskew

Skew of the LFO for the wavetable oscillator's position

# wtsustain

Sustain time of the wavetable oscillator's position envelope

# wtsync

cycle synced rate of the LFO for the wavetable oscillator's position

# zoom

Plays a portion of a pattern, specified by the beginning and end of a time span. The new resulting pattern is played over the time period of the original pattern:

# Alternate

Plays one element per cycle.

# Division

Slows an event or group across multiple cycles.

# Elongation

Gives an event additional temporal weight.

# Euclidean rhythm

Expands an event into a Euclidean rhythm.

# Grouping

Subdivides one event slot into nested events.

# Multiplication

Speeds up an event or group.

# Parallel

Plays events simultaneously.

# Polymeter

Aligns multiple patterns at a shared step rate.

# Range

Creates an inclusive numeric range.

# Replication

Repeats an event without speeding up its slot.

# Rest

Creates silence for an event slot.

# Sequence

Separates events within one cycle.

# @strudel/codemirror

CodeMirror 6 editor integration with keybindings.

# @strudel/core

Port of Tidal Cycles to JavaScript; core pattern engine with Hap/TimeSpan system.

# @strudel/csound

Csound bindings.

# @strudel/draw

Visualization and visual feedback helpers.

# @strudel/edo

Equal division of the octave (EDO) scale support.

# @strudel/embed

Embeddable Strudel REPL web component.

# @strudel/hydra

Hydra visual synth integration.

# @strudel/midi

Web MIDI bindings.

# @strudel/mini

Mini notation parser and pattern generator.

# @strudel/osc

OSC output bindings.

# @strudel/pattern

Pattern representation library for Strudel.

# @strudel/repl

Complete REPL component with editor, audio and prebaked sounds.

# @strudel/serial

Web Serial bindings.

# @strudel/soundfonts

Soundfont support.

# superdough

Web Audio synth and sampler used by Strudel for live coding.

# @strudel/tonal

Tonal functions for scales and chords.

# @strudel/transpiler

Transpiler for Strudel user code.

# @strudel/web

Opinionated browser bundle without UI.

# @strudel/webaudio

Web Audio helpers and default audio output.

# @strudel/xen

Xenharmonic and microtonal tuning functions.

# midi

MIDI output protocol.

# kick

Kick drum sample.

# major

Major scale.

# sawtooth

Sawtooth oscillator.

