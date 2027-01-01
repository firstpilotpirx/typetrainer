## Why

The trainer gives normal tests on real words and builds practice from weak letters, combinations and words. It has no
way to learn or repeat every letter separately, the way usual typing trainers do, and no lessons for letter
combinations (n-grams) of 2, 3 and 4 letters.

With these added there are several types of training. The user thinks they may need to be separated, perhaps into
lessons, perhaps into courses, and is not sure which. This needs thought and research before the design.

## What Changes

- Research first: how usual typing trainers organize their training (lessons, courses, modes), and which structure
  fits all training types of this trainer, the existing ones included. The user picks the structure from the result.
- Letter lessons: the user can learn or repeat all letters, each one separately.
- N-gram lessons: the user can practice combinations of 2, 3 and 4 letters.
- The training types, old and new, are arranged in the structure the user picked.

Current stage: idea. Target stage: MVP.
Scope: the research on the structure of training types, letter lessons, lessons for n-grams of 2, 3 and 4 letters, and
the place where the user picks a training type.
Acceptance bar: the user approved a structure; the user can start a lesson for any single letter and a lesson for
n-grams of each length (2, 3 and 4), and finds every training type in the approved structure.
Out of scope: how the existing tests and weak-spot practice choose their text; languages other than English.
Interface: web.

## Capabilities

### New Capabilities

- `lessons`: lessons for separate letters and for n-grams of 2, 3 and 4 letters, and how training types are arranged.

## Impact

- The page: the choice of a training type and the lesson screens.
- The program: lesson content and its rules, the API between the program and the page.
- Existing specs that describe how a test or a practice is started, if the new structure changes it.

## Open points

- Structure of training types: modes, lessons, courses or a mix. Proposed: decide with the user after the research;
  start from separate groups for tests, lessons and weak-spot practice.
- Mode or lessons for letters: the user named both. Proposed: lessons.
- Order of letters: Proposed: the home row first, then the other rows, with any letter open at any time for repeating.
- Lesson text: pure drills of the letter or n-gram, real words that contain it, or both. Proposed: drills first, then
  real words.
- Which n-grams get lessons. Proposed: the most frequent English ones of each length.
- When a lesson counts as learned, and whether progress is kept. Proposed: decide in the research.
- Whether lesson key presses count in the general statistics and weak spots. Proposed: decide in the research.
- Size: the research may show that the structure and the lessons are better built as separate changes. Proposed: one
  change until then.

## Release

SemVer: MINOR — new lessons for the user, nothing existing is removed.
Target version: 0.10.0.
