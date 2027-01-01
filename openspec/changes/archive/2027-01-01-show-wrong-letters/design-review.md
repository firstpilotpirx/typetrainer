# Design review

The built program in the browser against the agreed mock, 2027-01-01.

| component | state | mock promise | build | verdict | test |
| --- | --- | --- | --- | --- | --- |
| Text to type | wrong letters in a row, dark | each typed letter small and red below its place | 18 px letters below, the text stands still | pass | `typing.spec.ts` (design) |
| Text to type | typed space | a larger sign, set higher | `␣` drawn as large as at 24 px | pass | `typing.spec.ts` (design) |
| Text to type | cursor right after a wrong letter | the line of the cursor is seen | was hidden by the red background; seen after the fix | pass | "the cursor stays in sight right after a wrong letter" |
| Text to type | removed mistake | no letter below | none | pass | "Removed mistake" |
| Text to type | wrong Enter and a space instead of Enter, light | `↵` and `␣` below | both shown | pass | "Enter inside a line" |
| Text to type | page 480 px wide, light | the letters shrink with the text | no overlap with the next line | pass | none, looked at |
| Text to type | practice, dark | as in a test | the same | pass | "Wrong letter in practice", `steps.spec.ts` (design) |
