# Design review

The built program in the browser, with a made-up journal, against the mock, 2027-01-02.

| component | state | mock promise | build | verdict | test |
| --- | --- | --- | --- | --- | --- |
| Menu | each place, light and dark | Test, Courses, Repeat, Statistics; the open one marked | as in the picture | pass | `lessons.spec.ts` (design) |
| Courses | letters, light and dark | five cards, the next lesson, the parts with their tiles | as in the picture | pass | `lessons.spec.ts` (design) |
| Courses | combinations, light and dark | seven tiles in a row | as in the picture | pass | `lessons.spec.ts` (design) |
| Courses | words | no picture; tiles like those of the other courses | three tiles of one width | pass | "The lessons of words are equally wide" |
| Courses | several picked, light and dark | the picked tiles marked, "Start 3 lessons" | as in the picture; a mix cannot be picked | pass | `lessons.spec.ts` (design) |
| Courses | passed, begun and to repeat | a word and a colour for each state | after a passed lesson "passed", after mistakes in a test "repeat" | pass | `lessons.spec.ts` (design) |
| Courses | 390 and 768 pixels wide | no picture | fewer columns, nothing wider than the page | pass | `page-width.spec.ts` |
| Typing screen | a lesson, light and dark | time passed, the steps, no length | as in the picture | pass | `lessons.spec.ts` (design) |
| Results | a lesson, light and dark | next lesson, again, courses, the lesson's card | as in the picture, and "What you typed" before them | pass | `lessons.spec.ts` (design) |
| Repeat | mistakes of all kinds, light and dark | the kinds, the mistakes, Start | as in the picture | pass | `lessons.spec.ts` (design) |
