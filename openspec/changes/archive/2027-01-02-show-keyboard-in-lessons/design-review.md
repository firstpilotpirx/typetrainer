# Design review

The built program in the browser, with an empty journal, against the mock, 2027-01-02. "By its test" marks a state
that only the named test showed, not the look in the browser.

| component | state | mock promise | build | verdict | test |
| --- | --- | --- | --- | --- | --- |
| Typing screen | keyboard off at first | only the switch below the hint | the switch alone; off in a lesson after it was turned on only in a test | pass | "Keyboard turned on in a lesson" |
| Typing screen | keyboard on, before typing | switch, layouts, list of keyboards, keyboard below the text | as in the picture; the list is 34 px high where the mock has 40, and the title row of the lesson stays, so the keyboard stands a little lower | pass | "looks as agreed before typing" |
| Typing screen | while typing | the choices gone, the keyboard and its switch stay | as in the picture; nothing moves at the first letter | pass | "looks as agreed while typing" |
| Typing screen | 390 to 1280 pixels wide | a wide keyboard scrolls in its frame | at 1280 no keyboard of 14 is wider than the page; the narrow widths by its test | pass | `page-width.spec.ts` |
| Key marks | next key | blue | blue; on the keyboard with digits "4" is blue | pass | "Next letter" |
| Key marks | sign with Shift | the key and the Shift of the other hand, blue | "?" marks "/" and the left Shift, on Standard and on Dactyl 3×5 | pass | "Symbol with Shift", "Shift of the other hand" |
| Key marks | right key held, wrong key held, released | green, red, no mark | as promised; losing the window focus clears the rest | pass | "Right key held", "Key released" |
| Key marks | sign without a key | a line below the keyboard | Totem: 'This keyboard has no key for "4".' | pass | Vitest of the typing screen |
| List of keyboards | groups | Standard, Dactyl, Split, Ortholinear | the same four | pass | Vitest of the list |
| List of keyboards | after a choice | the text stays and takes the next key | as promised; another layout in a mix of letters gives a new text | pass | "Typing right after a choice", "Layout picked in a mix of letters" |
| Keyboard | all 14, light and dark | the pictures of the mock | the accepted pictures are the same files as the mock's | pass | `every-keyboard.spec.ts` |
| Keyboard | kept after a restart | no picture | the program started again shows the keyboard with the chosen shape | pass | "Keyboard still on after a restart" |
| Statistics and report | the new keyboard picture, light and dark | only the keyboard differs from the older pictures | by its test | pass | `statistics.spec.ts`, `results.spec.ts`, `keyboard.spec.ts` |
| Typing screen | two switches, light and dark | Keyboard and Enter in one row | as in the picture | pass | `enter-at-line-end.spec.ts` |
