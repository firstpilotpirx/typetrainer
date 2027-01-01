# Design review

The built program in the browser against the agreed mock, 2027-01-02.

| component | state | mock promise | build | verdict | test |
| --- | --- | --- | --- | --- | --- |
| Text to type | letter to type, light and dark | a solid block behind the whole letter | as in the picture | pass | `typing.spec.ts` (design) |
| Text to type | space to type, dark, a narrow page | the block fills the space | the block fills the space | pass | "Next place is a space" |
| Text to type | Enter to type, light and dark | the block has the size of the sign | as in the picture | pass | `enter-at-line-end.spec.ts` (design) |
| Text to type | after a wrong letter | two blocks side by side | as in the picture | pass | "Block after a wrong letter" |
| Text to type | practice by steps, light and dark | the same block | as in the picture | pass | `steps.spec.ts` (design) |
